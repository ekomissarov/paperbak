#!/usr/bin/env python3
"""Restore a file from scans of PaperBak v1 sheets (protected and simple profiles).

Put the scans (PNG/TIFF, or PDF if pypdfium2 is installed) in a directory, go
there and run:  python3 paperbak_restore.py

Or pass individual files and a private output folder:
  python3 paperbak_restore.py -o recovered p1.png p3.png
  python3 paperbak_restore.py -o recovered --page 2=unknown.png p1.png

Python 3.10+ in a virtual environment. Install numpy and Pillow >= 9.1.
For PDF, compressed and encrypted archives install pypdfium2, zstandard and
cryptography >= 44 respectively. blake3 is optional. No PaperBak binary is used.
A missing Simple sheet can produce .partial and .partial.json with exit code 1.
Treat partial bytes as unverified. A full recovery returns 0. PDF rendering
uses a separate process, not an OS security sandbox. Use trusted inputs.

Layout of this file, bottom-up:
  1. BLAKE3            hashing and the XOF used as the page mask
  2. GF(256)           Reed-Solomon inside a page, erasure code across pages
  3. Payload           XChaCha20-Poly1305, zstd, file container
  4. Page geometry     find the corner markers, sample cells
  5. Page decoding     header, protected grid, simple grid
  6. Assembly          combine pages, verify hashes, write the file
"""
import argparse
import json
import stat
import subprocess
import tempfile
from pathlib import Path
import ctypes
import ctypes.util
import getpass
import math
import os
import struct
import sys
import unicodedata
import zlib

try:
    import numpy as np
    from PIL import Image
except ImportError as exc:
    sys.exit(f"Install numpy and Pillow in this environment ({exc})")

Image.MAX_IMAGE_PIXELS = 300_000_000            # A4 at 1200 dpi is ~140 Mpx
MAX_DATA = 1 << 30                              # limit for decompressed data
NAME_LIMIT = 255


class Bad(Exception):
    """Input that cannot be decoded; the message is shown to the user."""


# ---------------------------------------------------------------- 1. BLAKE3

IV = np.array([0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
               0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19], np.uint32)
PERM = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
CHUNK_START, CHUNK_END, PARENT, ROOT = 1, 2, 4, 8


def _g(v, a, b, c, d, x, y):
    for word, r1, r2 in ((x, 16, 12), (y, 8, 7)):
        v[a] = v[a] + v[b] + word
        t = v[d] ^ v[a]
        v[d] = (t >> r1) | (t << (32 - r1))
        v[c] = v[c] + v[d]
        t = v[b] ^ v[c]
        v[b] = (t >> r2) | (t << (32 - r2))


def _compress(cv, block, counter, block_len, flags):
    """Run n compressions at once. cv is (8,n), block (16,n); returns (16,n)."""
    n = block.shape[1]
    full = lambda x: np.broadcast_to(np.asarray(x, np.uint32), (n,)).copy()
    counter = np.broadcast_to(np.asarray(counter, np.uint64), (n,))
    v = [cv[i].copy() for i in range(8)] + [full(IV[i]) for i in range(4)]
    v += [full(counter & 0xFFFFFFFF), full(counter >> np.uint64(32)),
          full(block_len), full(flags)]
    m = list(block)
    for _ in range(7):
        for i, (a, b, c, d) in enumerate((
                (0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
                (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14))):
            _g(v, a, b, c, d, m[2 * i], m[2 * i + 1])
        m = [m[i] for i in PERM]
    return np.stack([v[i] ^ v[i + 8] for i in range(8)] +
                    [v[i + 8] ^ cv[i] for i in range(8)])


def _words(data):
    return np.frombuffer(data, "<u4").reshape(-1, 16).T.astype(np.uint32)


def _blake3_python(data, length=32):
    data = bytes(data)
    chunks = max(1, (len(data) + 1023) // 1024)
    iv = IV[:, None]
    cvs = np.empty((8, 0), np.uint32)

    # All chunks except the last one are full, so hash them side by side.
    full = chunks - 1
    if full:
        words = np.frombuffer(data, "<u4", full * 256).reshape(full, 16, 16)
        cvs = np.repeat(iv, full, axis=1)
        for b in range(16):
            flags = (CHUNK_START if b == 0 else 0) | (CHUNK_END if b == 15 else 0)
            cvs = _compress(cvs, words[:, b].T, np.arange(full), 64, flags)[:8]

    # The last chunk may be short; its final block is not compressed yet.
    tail = data[full * 1024:]
    blocks = max(1, (len(tail) + 63) // 64)
    cv = iv
    for b in range(blocks):
        piece = tail[64 * b:64 * b + 64]
        flags = (CHUNK_START if b == 0 else 0) | (CHUNK_END if b == blocks - 1 else 0)
        node = (cv, _words(piece.ljust(64, b"\0")), full, len(piece), flags)
        if b < blocks - 1:
            cv = _compress(*node)[:8]

    # Merge the chaining values pairwise up to the root; an odd one moves up.
    if full:
        cvs = np.concatenate([cvs, _compress(*node)[:8]], axis=1)
        while cvs.shape[1] > 2:
            pairs = cvs.shape[1] // 2
            block = np.concatenate([cvs[:, 0:2 * pairs:2], cvs[:, 1:2 * pairs:2]])
            up = _compress(np.repeat(iv, pairs, axis=1), block, 0, 64, PARENT)[:8]
            cvs = np.concatenate([up, cvs[:, 2 * pairs:]], axis=1)
        node = (iv, cvs.T.reshape(16, 1), 0, 64, PARENT)

    # Extended output: repeat the root compression with counter 0, 1, 2 ...
    n = (length + 63) // 64
    cv, block, _, block_len, flags = node
    out = _compress(np.repeat(cv, n, axis=1), np.repeat(block, n, axis=1),
                    np.arange(n), block_len, flags | ROOT)
    return out.T.astype("<u4").tobytes()[:length]


try:
    from blake3 import blake3 as _native

    def blake3(data, length=32):
        return _native(bytes(data)).digest(length=length)
except ImportError:
    blake3 = _blake3_python


# --------------------------------------------------------------- 2. GF(256)

EXP = np.zeros(512, np.uint8)
LOG = np.zeros(256, np.int32)
_x = 1
for _i in range(255):
    EXP[_i] = EXP[_i + 255] = _x
    LOG[_x] = _i
    _x = (_x << 1) ^ (0x11D if _x & 0x80 else 0)
MUL = np.zeros((256, 256), np.uint8)
MUL[1:, 1:] = EXP[LOG[1:, None] + LOG[None, 1:]]
EXPL, LOGL = EXP.tolist(), LOG.tolist()         # plain lists are faster for scalars


def gf_mul(a, b):
    return EXPL[LOGL[a] + LOGL[b]] if a and b else 0


def gf_inv(a):
    return EXPL[255 - LOGL[a]]


def syndromes(words, parity):
    """words: (count, n) bytes, highest degree first. Returns (count, parity)."""
    roots = EXP[:parity]
    s = np.zeros((len(words), parity), np.uint8)
    for k in range(words.shape[1]):
        s = MUL[s, roots] ^ words[:, k, None]
    return s


def rs_fix_word(word, synd):
    """Correct one word in place. Returns the number of errors, or None."""
    parity, n = len(synd), len(word)
    # Berlekamp-Massey: the error locator polynomial, lowest degree first.
    sigma, prev, errors, shift, last = [1], [1], 0, 1, 1
    for i in range(parity):
        d = synd[i]
        for j in range(1, errors + 1):
            if j < len(sigma):
                d ^= gf_mul(sigma[j], synd[i - j])
        if d == 0:
            shift += 1
            continue
        scale = gf_mul(d, gf_inv(last))
        new = sigma + [0] * max(0, len(prev) + shift - len(sigma))
        for j, c in enumerate(prev):
            new[j + shift] ^= gf_mul(scale, c)
        if 2 * errors <= i:
            prev, errors, last, shift = sigma, i + 1 - errors, d, 1
        else:
            shift += 1
        sigma = new
    if 2 * errors > parity:
        return None
    # Chien search: try every power p (position n-1-p) at once.
    inv_x = (255 - np.arange(n)) % 255
    value = np.zeros(n, np.uint8)
    for j, c in enumerate(sigma):
        if c:
            value ^= EXP[(LOGL[c] + j * inv_x) % 255]
    powers = np.nonzero(value == 0)[0].tolist()
    if len(powers) != errors:
        return None
    # Forney: error magnitudes.
    omega = [0] * parity
    for i in range(parity):
        for j in range(min(i + 1, len(sigma))):
            omega[i] ^= gf_mul(sigma[j], synd[i - j])
    for p in powers:
        xi = (255 - p) % 255
        num = den = 0
        for i, c in enumerate(omega):
            if c:
                num ^= EXPL[(LOGL[c] + i * xi) % 255]
        for i in range(1, len(sigma), 2):
            if sigma[i]:
                den ^= EXPL[(LOGL[sigma[i]] + (i - 1) * xi) % 255]
        if not den:
            return None
        word[n - 1 - p] ^= gf_mul(EXPL[p % 255], gf_mul(num, gf_inv(den)))
    return errors


def rs_decode(words, parity):
    """Correct all words (count, n) in place. Returns total corrections or None."""
    synd = syndromes(words, parity)
    total = 0
    for i in np.nonzero(synd.any(axis=1))[0]:
        fixed = rs_fix_word(words[i], synd[i].tolist())
        if fixed is None:
            return None
        total += fixed
    bad = synd.any(axis=1)
    if bad.any() and syndromes(words[bad], parity).any():
        return None
    return total


def recover_blocks(blocks, D, size):
    """Cross-page recovery. blocks maps index -> bytes; returns the D data blocks."""
    missing = [j for j in range(D) if j not in blocks]
    if missing:
        rows = sorted(i for i in blocks if i >= D)[:len(missing)]
        if len(rows) < len(missing):
            raise Bad(f"missing data page(s) {[j + 1 for j in missing]} of {D} "
                      "and not enough parity sheets")
        # Parity row i = sum over j of data[j] / (i xor j). Remove known blocks,
        # then solve the remaining square system by Gauss-Jordan elimination.
        matrix = [[gf_inv(i ^ j) for j in missing] for i in rows]
        right = [np.frombuffer(blocks[i], np.uint8).copy() for i in rows]
        for k, i in enumerate(rows):
            for j in range(D):
                if j in blocks:
                    right[k] ^= MUL[gf_inv(i ^ j)][np.frombuffer(blocks[j], np.uint8)]
        count = len(missing)
        for col in range(count):
            pivot = next(r for r in range(col, count) if matrix[r][col])
            matrix[col], matrix[pivot] = matrix[pivot], matrix[col]
            right[col], right[pivot] = right[pivot], right[col]
            inv = gf_inv(matrix[col][col])
            matrix[col] = [gf_mul(inv, a) for a in matrix[col]]
            right[col] = MUL[inv][right[col]]
            for r in range(count):
                factor = matrix[r][col]
                if r != col and factor:
                    matrix[r] = [a ^ gf_mul(factor, b) for a, b in zip(matrix[r], matrix[col])]
                    right[r] = right[r] ^ MUL[factor][right[col]]
        blocks = dict(blocks)
        blocks.update({j: right[k].tobytes() for k, j in enumerate(missing)})
    return b"".join(blocks[j] for j in range(D))


# --------------------------------------------------------------- 3. Payload

def hchacha20(key, nonce):
    state = list(struct.unpack("<12I", b"expand 32-byte k" + key))
    state += struct.unpack("<4I", nonce)

    def quarter(a, b, c, d):
        for x, y, z, r in ((a, b, d, 16), (c, d, b, 12), (a, b, d, 8), (c, d, b, 7)):
            state[x] = (state[x] + state[y]) & 0xFFFFFFFF
            t = state[z] ^ state[x]
            state[z] = ((t << r) | (t >> (32 - r))) & 0xFFFFFFFF

    for _ in range(10):
        for q in ((0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
                  (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)):
            quarter(*q)
    return struct.pack("<8I", *(state[:4] + state[12:]))


def decrypt(payload, header, password=None):
    try:
        from cryptography.exceptions import InvalidTag, UnsupportedAlgorithm
        from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
        from cryptography.hazmat.primitives.kdf.argon2 import Argon2id
    except ImportError:
        raise Bad("encrypted archives require cryptography >= 44 with Argon2id support") from None
    if password is None:
        password = getpass.getpass("Password: ")
    salt, nonce = header[152:168], header[168:192]
    memory, passes, lanes = struct.unpack(">IBB", header[192:198])
    secret = unicodedata.normalize("NFC", password).encode("utf-8", "surrogateescape")
    try:
        key = Argon2id(salt=salt, length=32, iterations=passes, lanes=lanes,
                       memory_cost=memory).derive(secret)
    except UnsupportedAlgorithm:
        raise Bad("the installed cryptography backend does not support Argon2id") from None
    aad = header[0:7] + header[9:25] + header[152:198]
    cipher = ChaCha20Poly1305(hchacha20(key, nonce[:16]))
    try:
        return cipher.decrypt(bytes(4) + nonce[16:], payload, aad)
    except InvalidTag:
        raise Bad("wrong password or damaged encrypted data") from None


def unzstd(data):
    """Decompress exactly one zstd frame: window <= 128 MiB, output <= 1 GiB."""
    if data[:4] != b"\x28\xb5\x2f\xfd":
        raise Bad("payload is not a zstd frame")
    limit = MAX_DATA + 42 + NAME_LIMIT          # the file plus its container
    for backend in (_zstd_stdlib, _zstd_package, _zstd_ctypes):
        try:
            out, rest = backend(data, limit)
        except ImportError:
            continue
        except Bad:
            raise
        except Exception as e:
            raise Bad(f"zstd decompression failed: {e}") from None
        if rest:
            raise Bad("unexpected bytes after the zstd frame")
        if len(out) > limit:
            raise Bad("decompressed data exceeds 1 GiB")
        return out
    raise Bad("no zstd library found (install the 'zstandard' package)")


def _zstd_stdlib(data, limit):
    from compression import zstd
    d = zstd.ZstdDecompressor(options={zstd.DecompressionParameter.window_log_max: 27})
    out = d.decompress(data, max_length=limit + 1)
    if not d.eof and len(out) <= limit:
        raise Bad("truncated zstd frame")
    return out, d.unused_data


def _zstd_package(data, limit):
    import zstandard
    dctx = zstandard.ZstdDecompressor(max_window_size=1 << 27)
    d = dctx.decompressobj()
    out = bytearray()
    step = 1024                                 # small steps bound memory growth
    for i in range(0, len(data), step):
        out += d.decompress(data[i:i + step])
        if len(out) > limit or d.eof:
            return bytes(out), d.unused_data + data[i + step:]
    raise Bad("truncated zstd frame")


class _Buffer(ctypes.Structure):
    _fields_ = [("ptr", ctypes.c_void_p), ("size", ctypes.c_size_t), ("pos", ctypes.c_size_t)]


def _zstd_ctypes(data, limit):
    try:
        lib = ctypes.CDLL(ctypes.util.find_library("zstd") or "libzstd.so.1")
    except OSError as e:
        raise ImportError(e)
    lib.ZSTD_createDCtx.restype = ctypes.c_void_p
    lib.ZSTD_freeDCtx.argtypes = [ctypes.c_void_p]
    lib.ZSTD_DCtx_setParameter.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
    lib.ZSTD_decompressStream.argtypes = [ctypes.c_void_p] * 3
    lib.ZSTD_decompressStream.restype = ctypes.c_size_t
    lib.ZSTD_isError.argtypes = [ctypes.c_size_t]
    lib.ZSTD_DCtx_setParameter.restype = ctypes.c_size_t
    dctx = lib.ZSTD_createDCtx()
    if not dctx:
        raise Bad("cannot allocate zstd decoder")
    try:
        if lib.ZSTD_isError(lib.ZSTD_DCtx_setParameter(dctx, 100, 27)):
            raise Bad("cannot set zstd window limit")
        source = ctypes.create_string_buffer(data, len(data))
        chunk = ctypes.create_string_buffer(1 << 17)
        src = _Buffer(ctypes.addressof(source), len(data), 0)
        out = bytearray()
        while len(out) <= limit:
            dst = _Buffer(ctypes.addressof(chunk), len(chunk), 0)
            left = lib.ZSTD_decompressStream(dctx, ctypes.byref(dst), ctypes.byref(src))
            if lib.ZSTD_isError(left):
                raise Bad("zstd decompression failed")
            out += ctypes.string_at(chunk, dst.pos)
            if left == 0:
                break
            if src.pos == src.size and dst.pos < dst.size:
                raise Bad("truncated zstd frame")
        return bytes(out), data[src.pos:]
    finally:
        lib.ZSTD_freeDCtx(dctx)


def check_name(raw):
    """The name comes from paper: it must stay a plain file name."""
    try:
        name = raw.decode("utf-8")
    except UnicodeDecodeError:
        raise Bad("file name in the archive is not valid UTF-8") from None
    if (not 1 <= len(raw) <= NAME_LIMIT or name in (".", "..")
            or any(c in "/\\:" or unicodedata.category(c) == "Cc" for c in name)):
        raise Bad(f"unsafe file name in the archive: {name!r}")
    return name


def open_container(box):
    """u16 name length, name, u64 file length, BLAKE3 of the file, file bytes."""
    if len(box) < 2:
        raise Bad("container is too short")
    n = int.from_bytes(box[:2], "big")
    if len(box) < 42 + n:
        raise Bad("container is too short")
    name = check_name(box[2:2 + n])
    size = int.from_bytes(box[2 + n:10 + n], "big")
    data = box[42 + n:]
    if size > MAX_DATA or len(data) != size:
        raise Bad("container length does not match the declared file length")
    if blake3(data) != box[10 + n:42 + n]:
        raise Bad("file hash mismatch")
    return name, data


# --------------------------------------------------------- 4. Page geometry
# "Page coordinates" are pixels of the nominal A4 sheet at 600 dpi (4960x7016).

CORNER_SIDE = 165
CORNERS = np.array([(236, 236), (4559, 236), (4559, 6615), (236, 6615)]) + CORNER_SIDE / 2
MARKER = np.array([[max(abs(x - 3), abs(y - 3)) != 2 for x in range(7)] for y in range(7)])


def components(mask):
    """8-connected black components as (x0, y0, x1, y1, area, cx, cy)."""
    parent, stats, above = [], [], []

    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    padded = np.zeros((mask.shape[0], mask.shape[1] + 2), np.int8)
    padded[:, 1:-1] = mask
    edges = np.diff(padded, axis=1)
    for y, row in enumerate(edges):
        runs = []
        for a, b in zip(np.nonzero(row == 1)[0].tolist(), np.nonzero(row == -1)[0].tolist()):
            label = None
            for pa, pb, other in above:
                if pa <= b and pb >= a:
                    other = find(other)
                    if label is None:
                        label = other
                    elif other != label:
                        parent[other] = label
            if label is None:
                label = len(parent)
                parent.append(label)
            runs.append((a, b, label))
            stats.append((label, a, y, b, y + 1, b - a, (a + b) / 2 * (b - a), (y + .5) * (b - a)))
        above = runs
    total = {}
    for label, x0, y0, x1, y1, area, sx, sy in stats:
        t = total.setdefault(find(label), [x0, y0, x1, y1, 0, 0.0, 0.0])
        t[0], t[1] = min(t[0], x0), min(t[1], y0)
        t[2], t[3] = max(t[2], x1), max(t[3], y1)
        t[4] += area
        t[5] += sx
        t[6] += sy
    return [(x0, y0, x1, y1, a, sx / a, sy / a) for x0, y0, x1, y1, a, sx, sy in total.values()]


def corner_marker(mask, expected, anchor):
    """The marker-like component closest to anchor: (x, y, is_solid) or None."""
    parts = components(mask)
    best = None
    for x0, y0, x1, y1, area, cx, cy in parts:
        w, h = x1 - x0, y1 - y0
        if not (0.6 * expected < w < 1.6 * expected and 0.8 < w / h < 1.25):
            continue
        fill = area / (w * h)
        # A marker is either solid, or a ring with a separate black centre.
        ring = 0.3 < fill < 0.65 and any(
            abs(o[5] - cx) < w / 14 and abs(o[6] - cy) < h / 14 and .08 < o[4] / (w * h) < .28
            for o in parts)
        if fill > 0.75 or ring:
            distance = math.hypot(cx - anchor[0], cy - anchor[1])
            if best is None or distance < best[0]:
                best = (distance, cx, cy, fill > 0.75, (x0, y0, x1, y1))
    return best and best[1:]


def otsu(gray):
    hist = np.bincount(gray[::3, ::3].ravel(), minlength=256).astype(float)
    count = np.cumsum(hist)
    total = np.cumsum(hist * np.arange(256))
    between = (total[-1] * count - total * count[-1]) ** 2 / np.maximum(count * (count[-1] - count), 1)
    return float(np.argmax(between)) + 0.5


def homography(src, dst):
    rows, rhs = [], []
    for (x, y), (u, v) in zip(src, dst):
        rows += [[x, y, 1, 0, 0, 0, -u * x, -u * y], [0, 0, 0, x, y, 1, -v * x, -v * y]]
        rhs += [u, v]
    return np.append(np.linalg.solve(np.array(rows, float), np.array(rhs, float)), 1).reshape(3, 3)


class Page:
    """One scanned sheet, addressed in page coordinates."""

    def __init__(self, image):
        self.gray = np.asarray(image.convert("L"))
        if min(self.gray.shape) < 1000:
            raise Bad("not a PaperBak sheet (image too small)")
        self.threshold = otsu(self.gray)
        self.matrix = homography(CORNERS, self._find_corners())

    def _find_corners(self):
        height, width = self.gray.shape
        step = max(1, round(min(width, height) / 1240))
        small = np.asarray(Image.fromarray(self.gray).reduce(step)) if step > 1 else self.gray
        h, w = small.shape
        side = int(0.27 * min(w, h))
        expected = CORNER_SIDE / 4960 * min(w, h)
        found = []
        # Image corners clockwise: top-left, top-right, bottom-right, bottom-left.
        for left, top in ((0, 0), (w - side, 0), (w - side, h - side), (0, h - side)):
            region = small[top:top + side, left:left + side] < self.threshold
            hit = corner_marker(region, expected, (side if left else 0, side if top else 0))
            if not hit:
                raise Bad("not a PaperBak sheet (corner markers not found)")
            # Measure the centre again at full resolution.
            x0, y0, x1, y1 = [v * step for v in hit[3]]
            pad = 3 * step
            ox, oy = max(0, x0 + left * step - pad), max(0, y0 + top * step - pad)
            crop = self.gray[oy:y1 + top * step + pad, ox:x1 + left * step + pad] < self.threshold
            fine = corner_marker(crop, expected * step, (crop.shape[1] / 2, crop.shape[0] / 2))
            if not fine:
                raise Bad("not a PaperBak sheet (corner marker unreadable)")
            found.append((ox + fine[0], oy + fine[1], fine[2]))
        solid = [i for i, f in enumerate(found) if f[2]]
        if len(solid) != 1:
            raise Bad("not a PaperBak sheet (cannot tell which way is up)")
        # The solid marker is the page's top-left, which fixes the rotation.
        return [found[(solid[0] + i) % 4][:2] for i in range(4)]

    def sample(self, x, y):
        """Grey values (bilinear) at arrays of page coordinates."""
        m = self.matrix
        d = m[2, 0] * x + m[2, 1] * y + 1
        u = np.clip((m[0, 0] * x + m[0, 1] * y + m[0, 2]) / d - 0.5, 0, self.gray.shape[1] - 1.001)
        v = np.clip((m[1, 0] * x + m[1, 1] * y + m[1, 2]) / d - 0.5, 0, self.gray.shape[0] - 1.001)
        i, j = u.astype(np.int32), v.astype(np.int32)
        fu, fv = u - i, v - j
        g = self.gray
        top = g[j, i] * (1 - fu) + g[j, i + 1] * fu
        bottom = g[j + 1, i] * (1 - fu) + g[j + 1, i + 1] * fu
        return top * (1 - fv) + bottom * fv

    def bits(self, x, y, cell):
        """True where the cell centred at (x, y) is black (5 probes per cell)."""
        total = self.sample(x, y)
        for dx, dy in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
            total += self.sample(x + dx * cell * 0.2, y + dy * cell * 0.2)
        return total < 5 * self.threshold


# --------------------------------------------------------- 5. Page decoding

PROTECTED_MODULES = {2: 4, 3: 5, 4: 6}                       # ID -> dots
SIMPLE_MODULES = {5: (0.5, 32, 256, 37), 6: (0.7, 24, 182, 27),
                  7: (1.0, 16, 126, 20)}                     # ID -> mm, W, H, RS rows


def parse_header(raw):
    """Validate 202 header bytes and return the fields as a dict."""
    if raw[:4] != b"PBAK" or raw[4] != 1:
        raise Bad("unknown header magic or version")
    if zlib.crc32(raw[:198]) != int.from_bytes(raw[198:202], "big"):
        raise Bad("header checksum mismatch")
    mode, flags, module, P = raw[5], raw[6], raw[7], raw[8]
    index, D, R, L = struct.unpack(">HHHQ", raw[25:39])
    h = dict(raw=raw, mode=mode, flags=flags, module=module, P=P, id=raw[9:25],
             index=index, D=D, R=R, L=L, hash=raw[39:71], block_hash=raw[71:87])
    if mode == 1:
        if flags not in (0, 1, 3) or module not in PROTECTED_MODULES or P not in (16, 32, 64):
            raise Bad("unsupported header fields")
        dots = PROTECTED_MODULES[module]
        h["layout"] = Layout(dots)
        h["C"] = h["layout"].B * (255 - P)
        if any(raw[87:152]):
            raise Bad("reserved header bytes are not zero")
    elif mode == 0:
        if flags != 0 or module not in SIMPLE_MODULES or P != 32:
            raise Bad("unsupported header fields")
        _, W, H, _ = SIMPLE_MODULES[module]
        h["C"] = W * H
        n = raw[87]
        if not 1 <= n <= 64 or any(raw[88 + n:152]):
            raise Bad("bad file name field")
        h["name"] = check_name(raw[88:88 + n])
    else:
        raise Bad("unknown mode")
    expected_D = -(-L // h["C"])
    if mode == 0:
        expected_D = max(1, expected_D)
    if not (1 <= D <= 255 and D == expected_D and D + R <= 255 and index < D + R):
        raise Bad("inconsistent page numbers or length in the header")
    if flags == 3:
        memory, passes, lanes = struct.unpack(">IBB", raw[192:198])
        if not (1 <= passes <= 10 and 1 <= lanes <= 16 and 8 * lanes <= memory <= 4_194_304):
            raise Bad("Argon2id parameters are out of the allowed range")
    elif any(raw[152:198]):
        raise Bad("encryption fields of an unencrypted archive are not zero")
    # Everything that must be equal on all sheets of one archive.
    h["key"] = raw[:25] + raw[27:39] + raw[39:71] + raw[87:198]
    return h


def read_header(page):
    """Decode the two header strips; return the fields or None."""
    edge = (1500 * np.arange(235) + 63) // 127
    centre_x = (edge[:-1] + edge[1:]) / 2
    centre_y = (edge[:8] + edge[1:9]) / 2
    copies = []
    for top in (256, 6570):
        x, y = np.meshgrid(1098 + centre_x, top + centre_y)
        # The scanner feed can shift one strip independently of the other.
        shifts = ((dx, dy) for dy in (0, -1, 1, -2, 2, -3, 3, -6, 6, -9, 9)
                  for dx in (0, -3, 3, -6, 6))
        for dx, dy in shifts:
            word = np.zeros((1, 255), np.uint8)
            word[0, 21:] = np.packbits(page.bits(x + dx, y + dy, 1500 / 127), axis=0)[0]
            if rs_decode(word, 32) is None or word[0, :21].any():
                continue
            raw = word[0, 21:223].tobytes()
            if zlib.crc32(raw[:198]) == int.from_bytes(raw[198:], "big"):
                copies.append(raw)
                break
    if len(copies) == 2 and copies[0] != copies[1]:
        raise Bad("the two header copies disagree")
    return parse_header(copies[0]) if copies else None


class Layout:
    """The protected data grid for one module size."""

    def __init__(self, dots):
        self.dots = dots
        self.width, self.height = 4488 // dots, 6070 // dots
        self.starts_x, self.starts_y = self._starts(self.width), self._starts(self.height)
        self.B = (self.width * self.height - 49 * len(self.starts_x) * len(self.starts_y)) // 2040

    @staticmethod
    def _starts(n):
        return [min(64 * i, n - 7) for i in range(-(-(n - 7) // 64) + 1)]

    def free_cells(self):
        free = np.ones((self.height, self.width), bool)
        for y in self.starts_y:
            for x in self.starts_x:
                free[y:y + 7, x:x + 7] = False
        return free

    def drift(self, page):
        """Locate sync rings, ignoring markers with insufficient contrast."""
        d = self.dots
        axis = (np.arange(7) + .5) * d
        cx, cy = np.meshgrid(axis, axis)
        radius = max(9, 2 * d)
        reach = np.arange(-radius, radius + 1)
        ox, oy = (v.ravel() for v in np.meshgrid(reach, reach))
        white = ~MARKER.ravel()
        shifts = np.full((2, len(self.starts_y), len(self.starts_x)), np.nan)
        for r, sy in enumerate(self.starts_y):
            for c, sx in enumerate(self.starts_x):
                values = page.sample(236 + sx*d + cx.ravel() + ox[:, None],
                                     472 + sy*d + cy.ravel() + oy[:, None])
                score = values[:, white].mean(1) - values[:, ~white].mean(1)
                if score.max() >= 70:
                    best = score >= score.max() - .01
                    shifts[:, r, c] = ox[best].mean(), oy[best].mean()
        return shifts

    def track(self, image, along, across, offsets):
        """Follow the phase of cell edges along each strip, in nominal pixels."""
        d = self.dots
        n = image.shape[0] // d
        span, radius = max(32, 176 // d), max(4, 24 // d)
        omega = 2 * np.pi / d
        weights = np.exp(1j * omega * np.arange(d))
        paths = []
        for centre, anchors in zip(across, offsets):
            # image includes a one-pixel margin on the top and left.
            lo = 1 + max(0, centre - span) * d
            hi = 1 + (centre + span + 1) * d
            strip = image[:n*d + 1, lo:hi].astype(np.float32)
            energy = (np.diff(strip, axis=0) ** 2).sum(axis=1)
            phase = (energy.reshape(n, d) * weights).sum(axis=1)
            path = np.unwrap(np.angle(np.convolve(phase, np.ones(2*radius+1), 'same'))) / omega
            # Resolve the whole-cell ambiguity using the reliable sync rings.
            delta = anchors - path[along]
            delta = np.sort(delta[np.isfinite(delta)])
            if len(delta):
                ratio = delta[len(delta)//2] / d
                path += d * math.copysign(math.floor(abs(ratio) + .5), ratio)
            paths.append(path if len(delta) else None)
        valid = [i for i, path in enumerate(paths) if path is not None]
        for i, path in enumerate(paths):
            if path is None:
                nearest = min(valid, key=lambda j: abs(across[j] - across[i]), default=None)
                paths[i] = paths[nearest] if nearest is not None else np.zeros(n)
        left = np.clip(np.searchsorted(across, np.arange(image.shape[1] // d)) - 1,
                       0, len(across) - 2)
        t = np.clip((np.arange(len(left)) - across[left]) /
                    (across[left+1] - across[left]), 0, 1)
        paths = np.asarray(paths, np.float32)
        return (paths[left] * (1-t[:, None]) + paths[left+1] * t[:, None]).T

    def read(self, page):
        """Rectify once, then track horizontal and vertical printer feed errors."""
        d = self.dots
        shifts = self.drift(page)
        xs, ys = np.asarray(self.starts_x) + 3, np.asarray(self.starts_y) + 3
        image = Image.fromarray(page.gray).transform(
            (4960, 7016), Image.Transform.PERSPECTIVE, page.matrix.ravel()[:8].tolist(),
            resample=Image.Resampling.BILINEAR)
        grid = np.asarray(image)[471:472+self.height*d, 235:236+self.width*d]
        dy = self.track(grid, ys, xs, shifts[1].T)
        dx = self.track(grid.T, xs, ys, shifts[0]).T
        rows, cols = np.nonzero(self.free_cells())
        levels = np.empty(2040 * self.B, np.uint8)
        for start in range(0, len(levels), 65536):
            part = slice(start, min(start + 65536, len(levels)))
            r, c = rows[part], cols[part]
            x = 236 + (c + .5)*d + dx[r, c]
            y = 472 + (r + .5)*d + dy[r, c]

            def cross(q):
                return (page.sample(x-q, y) + page.sample(x+q, y)
                        + page.sample(x, y-q) + page.sample(x, y+q))

            center = (2*page.sample(x, y) + cross(.18*d)) / 6
            levels[part] = np.clip(center - .42*(cross(.85*d)/4 - 100), 0, 255)
        return np.packbits(levels < valley(levels))


def valley(levels):
    """Choose the upper middle of the first widest minimum, as in FORMAT §9."""
    cdf = np.r_[0, np.bincount(levels, minlength=256).cumsum()]
    cuts = np.arange(6, 251)
    cuts = cuts[(3*cdf[cuts] >= len(levels)) & (3*cdf[cuts] <= 2*len(levels))]
    if not len(cuts):
        return 128
    density = cdf[cuts+6] - cdf[cuts-6]
    best = cuts[density == density.min()]
    run = max(np.split(best, np.flatnonzero(np.diff(best) > 1) + 1), key=len)
    return int(run[len(run)//2])


def stride(N):
    s = N * 6180339887 // 10_000_000_000
    while math.gcd(s, N) != 1:
        s += 1
    return s


def read_protected(page, layout, P, file_id, index, physical=None):
    """Unmask, de-interleave and correct one block: (bytes, corrections) or None."""
    if physical is None:
        physical = layout.read(page)
    N = 255 * layout.B
    seed = file_id + struct.pack(">H", index)              # header bytes [9,27)
    mask = np.frombuffer(blake3(seed, N), np.uint8)
    order = np.arange(N, dtype=np.int64) * stride(N) % N
    words = (physical ^ mask)[order].reshape(layout.B, 255).copy()
    fixes = rs_decode(words, P)
    if fixes is None:
        return None
    return words[:, :255 - P].tobytes(), fixes


def read_simple(page, header, *, track=True):
    """Preserve raw bytes and mark failed interleaved codewords for partial recovery."""
    mm, W, H, rs_rows = SIMPLE_MODULES[header["module"]]
    C = header["C"]
    B = -(-C // 223)
    px = 600 / 25.4                                        # pixels per millimetre
    column = 108 - (9 * W + 8) * mm / 2 + 9 * mm * np.arange(W + 1)
    bit_x = (column[:, None] + mm * (np.arange(8) + .5)).ravel() * px

    width = (9*W + 8)*mm
    rail_x = (108 + np.array([-1, 1]) * (width/2 + 2.5 - .85)) * px
    u = (bit_x - (108 - width/2)*px) / (width*px)
    shifts = np.zeros(2)
    radius = int(.68 * mm * px)
    offsets = np.arange(-radius, radius + 1)[:, None]

    def table(rows, first_y):
        y = (first_y + 1.5 * mm * np.arange(rows) + mm / 2) * px
        gx, gy = np.meshgrid(bit_x, y)
        if track:
            for row, center in enumerate(y):
                dy = offsets + shifts
                weights = np.maximum(0, 128 - page.sample(rail_x, center + dy))
                total = weights.sum(axis=0)
                np.divide((dy * weights).sum(axis=0), total, out=shifts, where=total > 0)
                np.clip(shifts, -12, 12, out=shifts)
                gy[row] += shifts[0]*(1-u) + shifts[1]*u
        values = np.packbits(page.bits(gx, gy, mm * px), axis=1)
        bad = np.count_nonzero(np.bitwise_xor.reduce(values, axis=1))
        if bad:
            print(f"  {bad} row XOR mismatches before RS", file=sys.stderr)
        return values[:, :W].ravel()

    data = table(H, 35)
    parity = table(rs_rows, 35 + 1.5 * H * mm + 4)[:32 * B]
    total = 0
    suspect = np.zeros(C, bool)
    for c in range(B):
        inside = data[c::B].copy()
        k = len(inside)
        word = np.concatenate([np.zeros(223 - k, np.uint8), inside, parity[c::B]])[None, :]
        fixes = rs_decode(word, 32)
        if fixes is None or word[0, :223 - k].any():
            suspect[c::B] = True
            continue
        data[c::B] = word[0, 223 - k:223]
        total += fixes
    return data.tobytes(), total, suspect


# -------------------------------------------------------------- 6. Assembly

MAX_PAGES = 255
MAX_PDF_PIXELS = 40_000_000
PDF_HEADER = struct.Struct(">III")


def pdf_worker(path, index):
    """Only this short-lived child imports PDFium. Return metadata or raw grey pixels."""
    if os.name == "posix":
        import resource
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        resource.setrlimit(resource.RLIMIT_CPU, (25, 25))
        resource.setrlimit(resource.RLIMIT_FSIZE, (MAX_PDF_PIXELS+12,)*2)
        if sys.platform.startswith("linux"):
            resource.setrlimit(resource.RLIMIT_AS, (2 << 30,)*2)
    try:
        import pypdfium2 as pdfium
    except ImportError:
        return 3
    with pdfium.PdfDocument(path) as document:
        count = len(document)
        if not 1 <= count <= MAX_PAGES:
            return 4
        if index == -1:
            sys.stdout.buffer.write(PDF_HEADER.pack(count, 0, 0))
            return 0
        page = document[index]
        scale = 600 / 72
        w, h = (math.ceil(v * scale) for v in page.get_size())
        if min(w, h) < 1000 or w*h > MAX_PDF_PIXELS:
            return 4
        bitmap = page.render(scale=scale, grayscale=True)
        image = bitmap.to_pil().convert("L")
        sys.stdout.buffer.write(PDF_HEADER.pack(count, *image.size))
        sys.stdout.buffer.write(image.tobytes())
    return 0


def pdf_read(path, index=-1):
    """Never deserialize objects or compressed images supplied by the worker."""
    command = [sys.executable, "-I", os.path.abspath(__file__), "--pdf-worker",
               os.path.abspath(path), str(index)]
    with tempfile.TemporaryFile() as out:
        try:
            status = subprocess.run(command, stdin=subprocess.DEVNULL, stdout=out,
                                    stderr=subprocess.DEVNULL, timeout=35,
                                    env=dict(os.environ, OPENBLAS_NUM_THREADS="1")).returncode
        except subprocess.TimeoutExpired:
            raise Bad("PDF renderer timed out") from None
        if status == 3:
            raise Bad("install pypdfium2 in the Python environment to read PDFs")
        if status == 4:
            raise Bad("PDF page count or dimensions out of range")
        if status or out.tell() < PDF_HEADER.size:
            raise Bad("PDF renderer failed or file is invalid")
        out.seek(0)
        count, w, h = PDF_HEADER.unpack(out.read(PDF_HEADER.size))
        if not 1 <= count <= MAX_PAGES or index >= count:
            raise Bad("invalid PDF page count")
        if index == -1:
            return count
        if min(w, h) < 1000 or w*h > MAX_PDF_PIXELS:
            raise Bad("invalid PDF raster dimensions")
        data = out.read(w*h + 1)
        if len(data) != w*h:
            raise Bad("invalid PDF raster size")
        return Image.frombytes("L", (w, h), data)


def scans(paths):
    """Yield a loader per sheet, retaining no open document or full-size image."""
    for path in paths:
        kind = path.suffix.lower()
        if kind not in (".png", ".tif", ".tiff", ".pdf") or not path.is_file():
            continue
        try:
            if kind == ".pdf":
                for i in range(pdf_read(path)):
                    yield path, f"{path.name} page {i+1}", lambda p=path, i=i: pdf_read(p, i)
            else:
                with Image.open(path, formats=("PNG", "TIFF")) as image:
                    frames = getattr(image, "n_frames", 1)
                if not 1 <= frames <= MAX_PAGES:
                    raise Bad("too many frames")
                for i in range(frames):
                    label = path.name if frames == 1 else f"{path.name} frame {i+1}"
                    yield path, label, lambda p=path, i=i: load_frame(p, i)
        except Exception as e:
            print(f"  {path.name}: skipped ({e})")


def load_frame(path, frame):
    with Image.open(path, formats=("PNG", "TIFF")) as image:
        if image.width * image.height > 200_000_000:
            raise Bad("scan exceeds 200 megapixels")
        image.seek(frame)
        if image.mode in ("RGBA", "LA", "P"):              # transparency is paper
            image = image.convert("RGBA")
            image = Image.alpha_composite(Image.new("RGBA", image.size, "white"), image)
        elif image.mode.startswith("I"):                   # 16-bit greyscale
            return Image.fromarray((np.asarray(image) >> 8).astype(np.uint8))
        return image.convert("L")


def keep_damaged(archive, index, block, suspect):
    old = archive["damaged"].get(index)
    if old is None or suspect.sum() < old[1].sum():
        archive["damaged"][index] = block, suspect


def collect(paths, hints):
    """Group verified and damaged sheets by the common fields of their headers."""
    archives, anonymous, seen = {}, [], set()
    for path, label, load in scans(paths):
        hint = hints.get(path)
        if hint is not None:
            if path in seen:
                raise Bad("--page requires a single-sheet input")
            seen.add(path)
        try:
            page = Page(load())
            header = read_header(page)
            if header is None:
                print(f"  {label}: header unreadable")
                anonymous.append((label, load, hint))
                continue
            i = header["index"]
            if hint is not None and hint != i:
                raise Bad("--page conflicts with a readable header")
            archive = archives.setdefault(header["key"], {"header": header, "blocks": {},
                                                          "damaged": {}})
            if header["mode"] == 1:
                result = read_protected(page, header["layout"], header["P"], header["id"], i)
            else:
                # Preserve the original sampling path for damaged or obscured rails.
                for track in (True, False):
                    block, fixes, suspect = read_simple(page, header, track=track)
                    if not suspect.any() and blake3(block)[:16] == header["block_hash"]:
                        result = block, fixes
                        break
                else:
                    if not suspect.any():
                        suspect[:] = True
                    keep_damaged(archive, i, block, suspect)
                    result = None
            what = f"sheet {i + 1} of {header['D'] + header['R']}"
            if result is None or blake3(result[0])[:16] != header["block_hash"]:
                print(f"  {label}: {what}, data too damaged")
                continue
            print(f"  {label}: {what}, OK ({result[1]} bytes corrected)")
            old = archive["blocks"].get(i)
            if old is None or result[1] < old[1]:
                archive["blocks"][i] = result
        except Exception as e:
            if hint is not None:
                raise Bad(f"{label}: {e}") from e
            print(f"  {label}: skipped ({e})")
    if seen != set(hints):
        raise Bad("--page input was not read")
    if hints and len(archives) > 1:
        raise Bad("use --page with one archive at a time")
    return archives, anonymous


def guess_blocks(archive, anonymous):
    """Headerless blocks stay provisional until the complete payload is verified."""
    h, guessed = archive["header"], {}
    missing = set(range(h["D"] + h["R"])) - archive["blocks"].keys()
    explicit = [hint for _, _, hint in anonymous if hint is not None]
    if len(set(explicit)) != len(explicit) or not set(explicit) <= missing:
        raise Bad("duplicate, already verified or out-of-range --page number")
    pending = sorted(anonymous, key=lambda item: item[2] is None)
    for k, (label, load, hint) in enumerate(pending):
        if len(archive["blocks"]) + len(guessed) >= h["D"]:
            break
        if h["mode"] == 0 and hint is None:
            if len(missing) != 1 or len(pending)-k != 1:
                print(f"  {label}: ambiguous Simple sheet, use --page N=SCAN")
                continue
            hint = next(iter(missing))
        try:
            page = Page(load())
            if h["mode"] == 0:
                block, fixes, suspect = read_simple(page, h)
                # No page hash: all these bytes are uncertain in partial output.
                keep_damaged(archive, hint, block, np.ones(len(block), bool))
                if not suspect.any():
                    guessed[hint] = block, fixes
                    missing.remove(hint)
                    print(f"  {label}: provisional sheet {hint+1}")
                continue
            physical = h["layout"].read(page)
            for index in sorted(missing) if hint is None else [hint]:
                result = read_protected(page, h["layout"], h["P"], h["id"], index, physical)
                if result:
                    print(f"  {label}: provisional sheet {index+1}")
                    guessed[index] = result
                    missing.remove(index)
                    break
        except (Bad, OSError, ValueError) as e:
            print(f"  {label}: skipped ({e})")
    return guessed


def restore(archive, guessed):
    """Turn the blocks of one archive into (file name, file bytes)."""
    header = archive["header"]
    blocks = {i: b for i, (b, _) in {**guessed, **archive["blocks"]}.items()}
    joined = recover_blocks(blocks, header["D"], header["C"])
    L = header["L"]
    payload = joined[:L]
    if any(joined[L:]) or blake3(payload) != header["hash"]:
        raise Bad("payload hash mismatch")
    if header["mode"] == 0:
        return header["name"], payload
    if header["flags"] == 3:
        payload = decrypt(payload, header["raw"])
    if header["flags"]:
        payload = unzstd(payload)
    return open_container(payload)


def publish(path, data):
    """Sync a private file, then link it atomically without replacing any entry."""
    with tempfile.NamedTemporaryFile(dir=path.parent, prefix=".paperbak-", delete=False) as f:
        temp = Path(f.name)
        try:
            if hasattr(os, "fchmod"):
                os.fchmod(f.fileno(), 0o600)
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
            f.close()
            os.link(temp, path)
        finally:
            temp.unlink(missing_ok=True)


def identical(path, data):
    """Never follow an existing symlink or read a named pipe."""
    try:
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_size != len(data):
            return False
        flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
        with os.fdopen(os.open(path, flags), "rb") as f:
            if not os.path.samestat(info, os.fstat(f.fileno())):
                return False
            for start in range(0, len(data), 65536):
                if f.read(65536) != data[start:start+65536]:
                    return False
            return not f.read(1)
    except OSError:
        return False


def save(folder, name, data):
    stem, extension = os.path.splitext(name)
    for number in range(1000):
        candidate = name if number == 0 else f"{stem} ({number}){extension}"
        path = folder / candidate
        try:
            publish(path, data)
        except FileExistsError:
            if identical(path, data):
                print(f"Already restored: {candidate} is identical, nothing written")
                return
            continue
        print(f"Restored: {candidate} ({len(data)} bytes)")
        return
    raise Bad("too many files with the same name")


def partial(folder, archive):
    """Save incomplete Simple data at its original offsets, map first."""
    h = archive["header"]
    data = bytearray(h["L"])
    ranges = []
    for i in range(h["D"]):
        start = i * h["C"]
        n = min(h["C"], h["L"] - start)
        if i in archive["blocks"]:
            data[start:start+n] = archive["blocks"][i][0][:n]
        elif i in archive["damaged"]:
            block, suspect = archive["damaged"][i]
            data[start:start+n] = block[:n]
            edges = np.flatnonzero(np.diff(np.r_[False, suspect[:n], False]))
            for lo, hi in edges.reshape(-1, 2):
                ranges.append(dict(offset=start+int(lo), len=int(hi-lo), page=i+1,
                                   reason="uncorrectable"))
        else:
            ranges.append(dict(offset=start, len=n, page=i+1, reason="missing_page"))
    path = folder / (h["name"] + ".partial")
    mapping = folder / (path.name + ".json")
    if os.path.lexists(path) or os.path.lexists(mapping):
        raise Bad("partial output already exists; choose another output folder")
    publish(mapping, (json.dumps(ranges) + "\n").encode())
    publish(path, data)
    raise Bad(f"incomplete recovery, see {path} and {mapping}")


def main():
    parser = argparse.ArgumentParser(description="Recover PaperBak v1 files from scans and PDFs.")
    parser.add_argument("inputs", nargs="*", type=Path, help="files or folders (default: current folder)")
    parser.add_argument("-o", "--output", type=Path, default=Path.cwd(), help="destination folder")
    parser.add_argument("--page", action="append", default=[], metavar="N=SCAN",
                        help="assign a one-based sheet number to a single scan without a header")
    args = parser.parse_args()
    hints = {}
    for item in args.page:
        num, sep, filename = item.partition("=")
        path = Path(filename).absolute()
        if (not sep or not num.isdecimal() or not 1 <= int(num) <= MAX_PAGES
                or not path.is_file() or path in hints):
            parser.error("use --page N=SCAN with a sheet number from 1 to 255 and a unique file")
        hints[path] = int(num) - 1
    paths = {}
    for src in args.inputs or [Path.cwd()]:
        if not src.exists():
            parser.error(f"input not found: {src}")
        for path in sorted(src.iterdir()) if src.is_dir() else [src]:
            paths[path.absolute()] = None
    for path in hints:
        paths[path] = None

    print("Reading scans...")
    archives, anonymous = collect(paths, hints)
    if not archives:
        raise Bad("No readable PaperBak headers found. At least one intact header is required.")
    args.output.mkdir(mode=0o700, parents=True, exist_ok=True)
    failed = 0
    for archive in archives.values():
        h = archive["header"]
        try:
            # Never mix headerless Simple bytes into multiple unrelated partial files.
            candidates = [] if len(archives) > 1 and h["mode"] == 0 else anonymous
            guessed = guess_blocks(archive, candidates)
            if h["mode"] == 0 and len(archive["blocks"]) + len(guessed) < h["D"]:
                partial(args.output, archive)
            save(args.output, *restore(archive, guessed))
        except (Bad, OSError, MemoryError, ValueError) as e:
            print(f"Cannot restore archive {h['id'].hex()}: {e}", file=sys.stderr)
            failed += 1
    return 1 if failed else 0


if __name__ == "__main__":
    try:
        if len(sys.argv) == 4 and sys.argv[1] == "--pdf-worker":
            sys.exit(pdf_worker(sys.argv[2], int(sys.argv[3])))
        sys.exit(main())
    except (Bad, OSError, MemoryError, ValueError) as exc:
        sys.exit(f"Cannot restore: {exc}")
    except (KeyboardInterrupt, EOFError):
        sys.exit("\nCancelled.")
