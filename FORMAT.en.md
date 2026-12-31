# PaperBak v1 · File recovery manual

<!-- navigation -->

English · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

[PDF/A-2b](docs/recovery/PaperBak-v1.en.pdf) · [CC0 1.0](LICENSE-CC0)

<!-- /navigation -->

You have found a paper archive. Each sheet stores bytes of a digital file or information that can replace a missing sheet. Keep every page, including duplicates and sheets marked PARITY or SKIP. Do not write on the grid.

### First steps

1. Keep the originals flat. Scan each entire sheet in grayscale at 600 dpi or higher. Include all four corner marks. Disable automatic cropping, sharpening, contrast changes and rescaling. Keep lossless PNG or TIFF masters. Work on copies.

2. Group sheets by the printed archive identifier. Preserve the printed numbers. Do not rely on filenames. Store the passphrase separately. An encrypted archive requires the exact passphrase.

3. Look for SIMPLE and a numbered grid. For manual reading go to §7. For a dense field of dots, use a computer. A developer can implement a reader using this manual and the general algorithms listed in §14.

### Reading order

| §§ | Task | Result |
|---|---|---|
| 2–3 | Orient the sheet, read both headers | Mode, size, index |
| 4–5 | Decode Compact and unpack | Container rules |
| 6–7 | Decode Simple or read by hand | Direct file bytes |
| 8–9 | Compensate for scan distortion | Sampled bits |
| 10–11 | Correct errors and rebuild missing pages | Verified file |
| 12–14 | Check a new decoder and identify dependencies | Known answers |

> Test a physical recovery while the original file still exists. Compare every byte. Keep a second digital copy and all 14 pages of this manual. No particular storage lifetime is guaranteed.

---

## 02 / Sheet geometry

Compact is called protected in the format. See §6 for Simple. All integers are unsigned and big-endian. Indices and offsets start at zero. Ranges exclude the upper bound. Hashes are stored as raw bytes and detect corruption. Encrypted archives also require authentication tag verification.

```text
(0,0)  +-----------------------------------+  x
       |  [###]    H0  234 x 8      [O]    |
       |                                   |       O = 7 x 7
       |   +---------------------------+   |       #######
       |   | (236,472)                 |   |       #.....#
       |   |                           |   |       #.###.#
       |   |    protected / Compact    |   |       #.###.#
       |   |                           |   |       #.###.#
       |   |             m x m         |   |       #.....#
       |   +---------------------------+   |       #######
       |   [O]      H1  234 x 8     [O]    |
    y  +-----------------------------------+  (4960,7016)
```

Diagram not to scale. # = black, dot = white. The four outer squares and H0/H1 are shared. Only the protected profile uses the inner sync pattern and grid origin shown here. See §6 for Simple.

Use an A4 page of 4960 × 7016 pixels at 600 dpi. The origin is at the top left. X increases to the right and Y increases downward. Logical 1 is black. Print at actual size without scaling. The decoder ignores PDF captions.

- The four corner squares are 165 pixels wide and start at x ∈ {236,4559}, y ∈ {236,6615}. The top-left square is solid black. The other three use the marker pattern below. For a local pixel coordinate p, the cell index is floor(7p/165).
- Place two copies of the header at (1098,256) and (1098,6570). Each spans 234 columns and 8 rows. Each byte occupies one column, most significant bit at the top. On each axis, boundary i lies floor((1500i+63)/127) pixels from the header origin. Do not interleave or mask the header.
- The grid starts at (236,472). Each cell measures m × m pixels. The grid is floor(4488/m) cells wide and floor(6070/m) cells high.
- On each axis of length n cells, marker starts are min(64i,n−7) for i from 0 through ceil((n−7)/64), inclusive. Place a 7 × 7 square at every intersection. In local cell coordinates (x,y), a cell is white if and only if `max(|x−3|,|y−3|) = 2`.
- For M markers, B = floor((width × height − 49M)/2040). Write the physical bitstream into the remaining cells from left to right and top to bottom, skipping all marker cells.

---

## 03 / Machine header

| Offset | Bytes | Value |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Version 1 |
| 5 | 1 | Mode 1 |
| 6 | 1 | Flags 0, 1 or 3 |
| 7 | 1 | Module ID, value 1 reserved |
| 8 | 1 | P |
| 9 | 16 | File identifier |
| 25 | 2 | Block index in [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Number of parity sheets R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 of the unpadded payload |
| 71 | 16 | First 16 bytes of the BLAKE3 digest of the padded C-byte block |
| 87 | 65 | Zeros, reserved for the filename fields in simple mode |
| 152 | 16 | Argon2id salt |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Memory m in KiB |
| 196 | 1 | Pass count t |
| 197 | 1 | Parallelism p |
| 198 | 4 | CRC-32/ISO-HDLC of bytes [0,198), check value CBF43926 for ASCII 123456789 |
| 202 | 32 | Reed–Solomon parity for the first 202 bytes |

### Admission checks

Prepend 21 zero bytes to each 234-byte strip. Correct RS(255,223) as in §10. Reject any change in the implicit zeros. Drop the prefix and parity. The remaining 202 bytes include a big-endian CRC. Use reflected CRC-32, initial and final XOR FFFFFFFF, reflected polynomial EDB88320. Discard a failed copy. Two valid copies must agree.

Common fields [0,25), [27,71) and [87,198) must match across sheets. Indices below D mean data. Other indices mean recovery. Printed numbers start at 1. Check D, R, L and C before allocating memory. The table describes mode 1. Apply §6 overrides for mode 0. Reject other modes and unlisted IDs.

---

## 04 / Compact · protected

Set P to 16, 32 or 64 for low, medium or high error correction, respectively. For B codewords, the capacity is C = B × (255 − P) bytes. The data page count D = ceil(L/C) must be in the range 1…255. Split the payload into D consecutive blocks of C bytes, padding the last block on the right with zeros. Use the same randomly generated 16-byte identifier for all pages. The defaults are a 5-dot module and medium error correction.

| Dots m | ID | Grid | B | low | medium | high |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Add R recovery blocks to the D data blocks, with D + R ≤ 255. By default, R = 1 for D ≥ 2 and 0 otherwise. For each byte offset in recovery row i = D + r, where 0 ≤ r < R, sum `data[j] / (i XOR j)` over j from 0 through D−1. Here `data[j]` is the byte at that offset in data block j. Use GF(256) with polynomial 0x11D and XOR for addition. Apply the same within-page encoding independently to all D + R blocks.

Define GF(256) using polynomial 0x11D with α = 2. For P parity bytes, the generator is the product of (x − α^i) for i from 0 through P−1. Store the highest-degree coefficient first. Append to the data M exactly P bytes representing the remainder of M(x) × x^P divided by the generator. The header always uses P = 32. Prepend 21 implicit zero bytes before encoding the header and omit them on paper.

Split the block into B consecutive chunks of 255 − P bytes and encode each independently. Concatenate the codewords in order into array A of length N = 255 × B. Choose s as the smallest integer coprime to N that is at least floor(N × 6180339887 / 10000000000). Unsigned 64-bit arithmetic suffices.

Generate stream X using BLAKE3 XOF in ordinary unkeyed mode with the 18 header bytes [9,27) as input. Initialize the physical byte array with this stream. For each i in [0,N), XOR A[i] into the byte at position (i × s) mod N. For spare bits beyond the first N bytes, continue stream X from byte offset N. Emit the most significant bit of each byte first.

### Reverse the mapping

```text
N = 255 * B
raw = pack_MSB_first(first 8*N non-marker bits)
X = BLAKE3_XOF(header[9:27], N)
for i = 0 .. N-1:
    j = (i * s) mod N
    A[i] = raw[j] XOR X[j]
block = empty
for k = 0 .. B-1:
    word = RS_correct(A[255*k : 255*(k+1)], P)
    append word[0 : 255-P] to block
require BLAKE3(block)[0:16] == header[71:87]
```

The first data cell is (7,0) in grid indices. Unused bits after 8N are outside the checks. The mask evens out the print pattern and provides no secrecy. Failure of any word makes this block unusable for full recovery. Try another scan or a recovery page.

---

## 05 / Compact · File contents

### Container

Write the following fields in order. Store the filename length in bytes (u16), the UTF-8 filename without a path or terminating null, the file length in bytes (u64), the BLAKE3-256 digest of the file and exactly the declared number of file bytes. The filename must be 1–255 bytes long. Reject the names `.` and `..`, as well as names containing a forward slash, backslash, colon or control character. Empty files are valid. The container size is 42 + filename length + file length in bytes.

### Payload

Flags 0 indicate a legacy container with no transformations. Flags 1 indicate a single zstd frame compressed at level 19. Flags 3 indicate the same frame followed by encryption. New archives use 3 by default or 1 with `--no-encrypt`. Reject all other combinations. Let L be the payload length in bytes after all transformations.

For flags 3, normalize the passphrase to Unicode NFC and encode it as UTF-8. Argon2id version 0x13 derives a 32-byte key. The defaults are m = 1,048,576 KiB, t = 3 and p = 4. The respective maxima are 4,194,304 KiB, 10 and 16. Generate a random salt and nonce for each archive. Apply XChaCha20-Poly1305 once to the entire frame. Form the additional authenticated data (AAD) by concatenating header byte ranges [0,7), [9,25) and [152,198) in that order. Append the 16-byte tag to the ciphertext and include it in both L and the payload hash. Without encryption, all bytes in [152,198) must be zero.

### Opening an encrypted archive

Use the stored parameters. Require a nonempty password, 1 ≤ t ≤ 10, 1 ≤ p ≤ 16 and 8p ≤ m ≤ 4194304 KiB. Do not trim whitespace or append a newline. No Argon2 secret or associated data. H denotes the corrected header. Concatenation is written ||.

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

Use either the XChaCha AEAD directly or this equivalent construction. HChaCha20 takes the ChaCha constants, key and 16 nonce bytes as 16 little-endian words. After 20 rounds without adding the initial state, serialize words 0–3 and 12–15 little-endian. Stop on tag failure. Never decompress unauthenticated ciphertext.

---

## 06 / Simple · Layout

Use a vector A4 page with the origin at the top left. Place the corner markers and both header copies as in protected, converting pixels to millimeters by multiplying by 25.4/600. Header bytes 5 and 6 are both 0. Byte 7 holds the ID from the table below and byte 8 is 32. Byte 87 holds the filename length in bytes, from 1 through 64. Store the UTF-8 filename in [88,152), padded on the right with zeros. All bytes in [152,198) are zero. The remaining fields, header CRC and header Reed–Solomon encoding are the same as in protected.

The payload consists of the original file bytes. L may be zero. The payload hash is the BLAKE3 digest of the file. D = max(1, ceil(L/C)). Use the protected rules for padding, recovery pages and the hash of each C-byte block. Omit compression, encryption, masking, permutation and the additional container.

| ID | m in mm | W bytes excluding XOR | H data rows | RS rows | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). For c from 0 through B−1, form a shortened codeword from block bytes at indices c, c+B, c+2B and so on through the end of the block. For Reed–Solomon encoding, prepend implicit zeros to reach 223 data bytes per word. Compute 32 parity bytes using the same field and generator parameters as in protected. Keep the data bytes in their original order on paper. In the separate RS block, parity byte j of word c has index jB+c. Fill the last eight unused positions with zeros when m = 0.7.

Divide each block into rows of W bytes. Append one byte on the right containing the XOR of all W values. Printed row numbers start at 1 separately in each block. Coordinates below are in millimeters and indices start at zero. Byte c in row r starts at the following coordinates.

- x = 108 − (9W+8)m/2 + 9cm, where c = W for the XOR byte.
- y = 35 + 1.5rm for data and 35 + 1.5(H+r)m + 4 for RS.

Each byte comprises eight horizontally arranged square cells of side m, most significant bit on the left. Black represents 1. The gap between bytes is m. Vertical scales sit 2.5 mm outside the left and right grid edges. Center the tick marks at y+m/2. Guide lines, row numbers, black and white samples and text labels carry no data.

If recovery sheets are insufficient, retain the available bytes at their original offsets. The partial recovery map is a JSON array of objects with fields `offset` (zero-based byte offset), `len` (byte count), `page` (one-based page number) and `reason`. The value `missing_page` indicates zero-filled bytes. The value `uncorrectable` indicates uncertain bytes in uncorrectable codewords. If the page hash fails but Reed–Solomon decoding identified no specific faulty word, mark the entire page as uncertain.

### Correction order

Remove the XOR column from both tables. Read the first 32B bytes of the RS table. Reconstruct each word, correct it with §10, verify the implicit zeros and scatter the corrected data back to the same indices. Each Simple page also needs the block check in §3. XOR is diagnostic. A bad XOR byte alone does not invalidate a verified block.

---

## 07 / Read Simple by hand

### Example · A three-byte file

Find DATA and the file size in bytes above the grid. Order DATA sheets by printed number. For intact data set PARITY sheets aside. Never substitute them directly for missing data. Skip the lower Reed–Solomon section during direct transcription. Use a magnifier or enlarge a lossless scan.

Count exactly eight cells per group including white cells. Ignore the one-cell gap between groups. For each black cell add the corresponding weight. Write the sum as a byte from 0 to 255. Here # means black and a dot means white.

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

For W = 16, fill the remaining 13 bytes with zeros in this example. The final group is a check byte. XOR all data bytes in the row, including padding. Here 61 XOR 62 XOR 63 = 60 in hex. For one known unreadable group, XOR the check byte and the other groups. Two errors may cancel.

Write only the first L bytes in row order, excluding every XOR column. Keep real trailing zeros. For L = 3 the file contains exactly 61 62 63 with no newline. For L = 0 create an empty file. Interpret as text only if the character encoding is known. Compare the BLAKE3 digest with the printed value when possible.

> A manual transcription remains provisional until verified. Without the machine header the printed size and digest may still allow a manual Simple recovery.

---

## 08 / From scan to coordinates

The following is a reproducible starting point for flatbed scans, not a constraint on readers. Use grayscale 0 for black and 255 for white. Pixel (i,j) has centre (i+0.5,j+0.5). Render a PaperBak PDF at 600 dpi before applying the same procedure.

### 1 / Find four anchors

Choose threshold T by maximizing w0 w1 (u0 − u1)² over cuts of the gray histogram. The two classes below and above the cut have fractions w and mean gray levels u. Ignore empty classes. In each corner search a square of side 0.27 times the shorter image dimension. Label dark pixels with 8-neighbour connectivity.

Expect a square about 165/4960 of the short dimension. Try 0.6–1.6 times this size and width/height 0.8–1.25. The solid corner fills over 75% of its bounding box. An outer ring fills roughly 30–65% and encloses a disconnected central square. When multiple candidates fit, prefer the one closest to the image corner. Verify all four against the predicted rectangle. Rotate until the solid square is at top left with the long edge vertical. If detection fails, mark centres by hand.

### 2 / Map nominal points to the scan

Pair each nominal centre (x,y) with the measured centre (u,v) in the same corner. Multiply through by q and solve the eight linear equations for a through h. Sample the original image by bilinear interpolation at array coordinates (u−0.5,v−0.5).

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

For header cells use midpoints of adjacent rounded edges from §2. Average the centre and four diagonal samples offset by ±0.2 cell on both axes. Below T means 1. Pack each column from top to bottom. Apply §3 before reading the body.

Use the corner centres to correct scale, even if the raster dimensions differ. Search each strip independently in nominal pixels. Try (0,0) first, then the remaining pairs below. Stop at the first RS and CRC success per strip. One valid copy suffices. If both pass, their 202 bytes must match.

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

For Simple (§9), sample one vertical line per tick. Weight each pixel by max(0,128−gray). Limit each shift to ±12 nominal pixels. Keep the previous shift if no tick is visible. Start at zero. Interpolate across the printed table.

---

## 09 / Tracking print distortion

### Simple

Use the five probes in §8 at the centres given by §6 plus half a cell in both directions. For skew, find each row tick independently on both rails within ±0.68m of the predicted centre, using a vertical dark-pixel centroid about 0.85 mm inward from each rail. Carry the shift to the next row and interpolate the two offsets across the row. Check row XOR before RS.

### Compact

1. For each 7 × 7 marker search integer shifts within ±max(9,2m) nominal pixels on both axes. Include that search margin beyond the grid on all sides. Sample the 49 cell centres. Score the mean white level minus the mean black level using §2. Average tied maxima. Reject scores below 70. Interpolate offsets between reliable marker centres as a first estimate.

2. If local feed drift persists, rectify to the nominal grid. For each marker column take a vertical strip extending max(32,floor(176/m)) cells to either side. At each horizontal pixel boundary t from the grid origin, sum squared differences of the rows immediately above and below over the strip to get E[t]. The dominant periodic edge phase estimates vertical shift.

```text
n = gridHeightInCells    # transpose for X
r = max(4, floor(24/m))
z[k] = sum(E[k*m+j] * exp(2*pi*i*j/m) for j = 0 .. m-1)
phase[k] = arg(sum(z[t] for t in max(0,k-r) .. min(n-1,k+r)))
path = unwrap(phase) * m / (2*pi)
a = sort((markerShift - path[markerRow])/m)   # reliable only
q = a[floor(count(a)/2)]                     # if nonempty
path += m * sign(q) * floor(abs(q)+0.5)
```

Here i is imaginary. Unwrap by adding multiples of 2π to minimize successive jumps. Use reliable marker rows (start + 3) for the median. Interpolate paths linearly across strips. Transpose for horizontal shift. Without anchors use a neighbouring path or rescan.

3. Sample shifted centres (236 + (c+0.5)m, 472 + (r+0.5)m). Weight the centre twice and the four axis samples at 0.18m once each, divide by six. Subtract 0.42 times the difference between the four-point mean at 0.85m and 100. Clamp to 0…255.

Clip strips and phase windows to the grid. Use the nearest anchored strip if one lacks anchors. If the block fails, track both axes and check again. Among equal minima, take the longest consecutive run. Break ties in favor of the first run and round its midpoint up.

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / Correcting Reed–Solomon words

### Field arithmetic

Bytes are polynomials over GF(2), bit k is the coefficient of x^k. Addition and subtraction are XOR. The following multiplication uses at least 9 bits internally. For nonzero b divide a by b using mul(a,b^254). Powers use repeated field multiplication with exponent zero giving 1.

```text
mul(a,b):
    v = 0
    while b > 0:
        if b AND 1: v = v XOR a
        b = b >> 1
        a = a << 1
        if a AND 256: a = a XOR 0x11D
    return v
```

### Reference decoder · Unknown byte errors

Expand shortened words on the left with zeros to 255 bytes. For received bytes y[0…254], form syndromes S[k] = sum(y[j] × (2^(254−j))^k) over j for k = 0…P−1. All arithmetic below is in this field. If all syndromes are zero, return the word. Otherwise try these small linear systems.

```text
for e = 1 .. P/2:
    solve sum(c[t] * S[k+t], t=0..e-1) = S[k+e], k=0..e-1
    if singular: continue
    F(x) = x^e + sum(c[t] * x^t, t=0..e-1)
    J = [j for j=0..254 if F(2^(254-j)) == 0]
    if count(J) != e or J intersects implicit prefix: continue
    solve sum(delta[j] * (2^(254-j))^k, j in J) = S[k], k=0..e-1
    candidate = copy(y)
    for j in J: candidate[j] = y[j] XOR delta[j]
    if all P syndromes(candidate) are zero: return candidate
fail
```

For each pivot swap in a row with a nonzero entry, divide the whole row by the pivot and eliminate the column in all other rows using XOR of scaled rows. A missing pivot means singular. Never accept a word by syndrome alone beyond the correction budget. Recheck page and payload hashes.

---

## 11 / Reassemble and verify

Log an unreadable scan and continue with other copies. Count each verified index once. Keep provisional data separate. Check the payload before releasing any file.

Validate both headers (§3). Use §4 for Compact or §6 for Simple. Group by common fields. Keep the verified scan with the fewest corrections per index. Require D distinct usable blocks. Select one parity row per missing data block and solve as below.

Concatenate D data blocks in index order. Check that bytes from L to D × C are zero. Truncate to L and verify BLAKE3 against [39,71). In Simple this is the file. For flags 3 authenticate and decrypt (§5). For flags 1 or 3 decompress exactly one zstd frame with a window up to 128 MiB. Flags 0 in Compact give the container directly. Reject trailing bytes, size above 1 GiB or an incorrect declared length. Verify the file hash. Never publish a failed result as recovered.

### Recovery matrix

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

Apply the §10 row operations to entire C-byte right-hand sides. Example D = 2, R = 1, i = 2. At one offset data bytes 61 and 62 hex yield 6B because inverses of 02 and 03 are 8E and F4. Recover the second byte as mul(03, 6B XOR mul(61,8E)) = 62. The same rule holds in Simple.

### Missing headers

At least one valid header supplies the common parameters. In Compact replace bytes [25,27) with each candidate index before deriving the mask. In Simple there is no mask. Assign a single anonymous scan automatically only if exactly one index among D+R is absent. Otherwise use the printed number minus one. Never count repeats twice. Headerless blocks remain provisional until the final payload check.

---

## 12 / Known answers · Layout and RS

Hexadecimal throughout the vector blocks. Join continuation lines without whitespace. File name a (61), bytes abc (61 62 63), ID 00 through 0F in order, index 0, D = 1, R = 0. All Compact cases use five dots, ID 3, P = 32, B = 526, C = 117298, N = 134130, stride 82897. Physical means BLAKE3 of exactly N masked bytes.

### A / Compact · flags = 0 · L = 46

```text
fileHash = 6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85
box = 00016100000000000000036437b3ac38465133ffb63b75273a8db548c558465d
      79db03fd359c6cd5bd9d85616263
header = 5042414b0101000320000102030405060708090a0b0c0d0e0f00000001000000
         0000000000002eb4c26d4534b6f5c6ac64d36a18c34cf4d047971fa5c18fa78e
         40bde2d3007693db6c06830c44faee3b108890f3737854000000000000000000
         0000000000000000000000000000000000000000000000000000000000000000
         0000000000000000000000000000000000000000000000000000000000000000
         0000000000000000000000000000000000000000000000000000000000000000
         0000000000007d75cbeb675e0b2fbce0d4124be58b5df52f01ead1d70d53e962
         e9c6843d3e30fbd66e02
mask[0:32] = 2ae069bc85c56f40814b9f55b0e011f39391541d294938db751742d52e8152f5
physical = 56a49e4ed79f9c8e1fb00f386900f4038aaf1bf673d2fb95a91c7137c7e516ee
```

### RS / P = 16, 32, 64

For each P use bytes 0 through 254−P inclusive as the data. Expected parity follows. To test correction, XOR AD hex into positions (37i + 254) mod 255 for i = 0…P/2−1 of the full codeword. Expect the exact original word after correcting P/2 bytes.

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

Use S (§13) with 61 hex, 2015 zero bytes, then 62 hex. L = 2017. Lose printed sheet 2. Sheet 3 contains 6B hex followed by 2015 zeros. Use §11 to recover 62 followed by zeros. Verify the first 16 bytes of the recovery block digest and the complete payload hash.

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / Known answers · Payloads

### B / Compact · flags = 1 · L = 55

Use case A with the exact zstd frame below as the payload. Encoders may emit different valid frames. Always start with these bytes when checking the following hashes. Header CRC covers the first 198 bytes.

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

Encrypt frame B. Password is ASCII paper (70 61 70 65 72). Salt bytes 10…1F hex, nonce 20…37 hex, both inclusive. Argon2id v19, m = 8192 KiB, t = 2, p = 1. Use §5 AAD with flags 3. Sealed includes the tag. Fixed values and reduced cost are for tests only. A changed tag must fail authentication.

```text
key = 86dc06fe6b2d03e6e00bf5c6e276083d1dd2a41be02ba89c863cf2b96973daff
sealed = 2a2e8b1ca32e6bd20eb37f2d47688d6e61347e0e921dc1d4f06b0de56247860d
         0ea38c8bbcb718dfbd81b1b3519e53bd77c977924a5ef8115aa2001f902754d1
         f1efd1a2e4cfb7
payloadHash = 187408784a1264ece042676d55eca86b2958f983f2f577b555c443f833126ef8
pageHash = 67ac481e9cbf3184be06a68082c5fcb0
CRC = cb08261f
physical = 962269223bac9f2b0b0364ed56f7f751cfd08841f792bc40be01259c539dea05
```

### S / Simple · ID 7 · L = 3

Use the same file and identifier as A, mode 0, flags 0, name length 1. S.hash covers 2016 padded bytes, truncated to 16 bytes. S.RS.hash covers the 320 parity bytes in print order without row XOR. See §7 for the first row.

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / Preservation checklist

### What to keep with the sheets

Retain this entire document, a verified second copy of the data and, when possible, offline copies of the following public algorithm descriptions and compatible libraries. No PaperBak repository is required to interpret the layout. Reimplementing general codecs from first principles requires their own specifications. Keep passphrases accessible to the intended recipient but separate from the archive.

| Use | Algorithm and reference identifier |
|---|---|
| All profiles | CRC-32/ISO-HDLC (§3), GF(256) and RS (§§4,10,11) |
| File integrity and mask | BLAKE3, unkeyed 256-bit digest and XOF, draft-aumasson-blake3-00 |
| Names and passphrases | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| Flags 1, 3 | Zstandard, RFC 8878, one frame, no external dictionary |
| Flags 3 | Argon2id v1.3, RFC 9106 |
| Flags 3 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

### When a check fails

- No valid header. Check orientation, crop and contrast, then try both strips and another sheet. Without the common fields an encrypted archive may be unrecoverable.

- Page hash mismatch. Recheck the module ID, physical bit order, marker exclusions and scan alignment. Try a new scan. Keep any failed Simple output separate and label uncertain byte ranges (§6).

- Payload mismatch. Recheck the archive identifier, page numbering, guessed indices, padding and parity arithmetic. Do not publish partial Compact data as a file.

- A valid checksum does not identify the sender. Limit memory and decompression, never execute output, use a fresh directory and a safe local filename. Never overwrite an existing file.

> PaperBak v1 · Archival edition 2 · CC0 1.0 Universal. The encoding rules in §§2–6 remain v1. Scanner settings are implementation advice. Keep all 14 sections together.
