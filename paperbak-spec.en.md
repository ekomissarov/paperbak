# PaperBak — project specification v0.7

English · [Русский](paperbak-spec.md) · [Deutsch](paperbak-spec.de.md) · [Français](paperbak-spec.fr.md) · [Español](paperbak-spec.es.md) · [Português (Brasil)](paperbak-spec.pt-BR.md) · [Italiano](paperbak-spec.it.md) · [Polski](paperbak-spec.pl.md) · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

PaperBak stores one file in a PDF of A4 sheets. It can recover the file from scans of printed sheets. The desktop app for macOS and Ubuntu also accepts the original PaperBak PDF.

This document describes the 0.1.3 app and CLI, plus the standalone Python decoder. The archive format remains **v1**. See the [format specification](FORMAT.en.md) for exact encoding rules, coordinates and test vectors, and the [README](README.md) for build instructions and examples. Sections 13–14 cover outstanding tests and future decisions.

## 1. Goals and scope

- The command-line and graphical interfaces share one core library.
- The two modes are `protected` (default) and `simple`.
- Target equipment is an ordinary monochrome printer and a consumer flatbed scanner.
- The first release excludes color codes, phone camera capture and multiple input files per job. Bundle multiple files into a tar archive first.

## 2. Modes

| | protected | simple |
|---|---|---|
| Compression | zstd | None |
| Encryption | Enabled unless disabled with `--no-encrypt` | None |
| Module size | 4, 5 or 6 dots at 600 dpi | 0.5, 0.7 or 1.0 mm |
| Default | 5 dots (0.21 mm) | 1.0 mm |
| Byte layout | Interleaved | Sequential data |
| Manual recovery | No | Yes |

## 3. Common sheet layout

The printable area is 190 × 277 mm with 10 mm margins. A black module represents 1 and a white module represents 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Corner markers** measure 7 × 7 mm. The upper left is solid black. The others follow the synchronization marker rule in section 15 with 1 mm cells. This lets the decoder determine orientation.
- **Machine-readable headers** always use 0.5 mm modules so the decoder can read them before it knows the sheet parameters. One column represents one byte with the most significant bit at the top. Each of the two copies measures 117 × 4 mm.
  - A copy is valid if its CRC matches after Reed–Solomon (RS) correction. Reject the scan if both copies are valid but differ.
  - If neither copy is readable, obtain common fields from other sheets in the archive. This requires a multi-sheet archive. In `protected`, try candidate `page_index` values until RS succeeds, since the mask depends on the index. In `simple`, there is no mask. Infer the number only when one headerless sheet remains and exactly one number among all D + R sheets is missing. Otherwise, enter the printed number with `--page` or the sheet number field in the GUI. Only the final `payload_hash` check confirms such a sheet.
- **Text below each header** gives the program name, format version, file ID, sheet number and total sheet count. Printed numbers start at 1 and the header field `page_index` starts at 0. In `protected`, the filename is omitted from the printout.

## 4. Sheet header

All multi-byte integers use big-endian byte order.

| Field | Bytes | Description |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | Always 0 in simple. In protected, 0 for legacy archives, 1 for zstd or 3 for zstd and encryption |
| module_id | 1 | 1 reserved. IDs 2–4 select 4, 5 and 6 dots. IDs 5–7 select 0.5, 0.7 and 1.0 mm |
| ecc_parity | 1 | Parity bytes per codeword |
| file_id | 16 | Random identifier |
| page_index | 2 | Zero-based index, with parity sheets after data sheets |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Payload length |
| payload_hash | 32 | BLAKE3 of the payload, including the tag for encrypted ciphertext |
| page_hash | 16 | First 16 bytes of the BLAKE3 digest of the sheet block (section 5.2) |
| name_len | 1 | Only used in simple, zero in protected |
| name | 64 | Zero-padded UTF-8. In simple, truncate at a character boundary to at most 64 bytes. Preserve extensions shorter than 60 bytes including the dot |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Memory |
| argon_t | 1 | Passes |
| argon_p | 1 | Parallelism |
| crc32 | 4 | Covers all preceding fields |

The header contains 202 bytes plus 32 bytes of Reed–Solomon parity, totaling 234 bytes. Without encryption, the salt, nonce and Argon2 fields are zero.

## 5. Error correction

### 5.1. Within a sheet

Reed–Solomon coding over GF(2^8) uses codewords of at most 255 bytes. The `--ecc` option selects the correction level.

| Level | Parity bytes | Correctable byte errors per codeword |
|---|---|---|
| low | 16 | 8 |
| medium (default) | 32 | 16 (about 6%) |
| high | 64 | 32 (about 12%) |

### 5.2. Across sheets

Reed–Solomon erasure coding uses D data sheets and R parity sheets, with D + R ≤ 255. Any R sheets may be lost. Set R with `--parity-pages R`. By default R = 1 when D ≥ 2 and 0 otherwise. Pad the final data sheet with zeros. For sheet capacity `C`, `D = max(1, ceil(payload_len / C))`. Even an empty file in `simple` has one data sheet.

Compute `page_hash` over the `C`-byte block after cross-sheet coding, including zero padding on data sheets, before adding within-sheet parity, interleaving or masking. Apply the same rule to parity sheets. Compute `payload_hash` without padding.

Treat a sheet whose `page_hash` fails as an erasure. Use parity or a new scan to recover it.

An archive consists of a single group. For a given R the maximum payload is `(255 − R) × C`. With R = 1 and medium correction, this is about 46.6 MB at 4 dots, 29.8 MB at 5 dots and 20.7 MB at 6 dots. In simple with R = 1 the limits are 512,064 bytes at 1.0 mm and 2,080,768 bytes at 0.5 mm. Compression in protected can accommodate a larger original file. Input reads are limited to 1 GiB in protected and 2,088,960 bytes in simple. PaperBak also checks the D + R limit after reading.

## 6. Protected mode

### 6.1. Encoding pipeline

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Encryption

- Derive the key with Argon2id version 0x13 using a 16-byte salt. Defaults are m = 1 GiB, t = 3 and p = 4.
- XChaCha20-Poly1305 uses a random 24-byte nonce.
- AAD comprises magic, version, mode, flags, file_id, salt, nonce and the Argon2 parameters.
- By default, generate a 5-word passphrase from the 7,776-word EFF list (about 64 bits). The archive contains no copy of the passphrase. CLI output may remain in terminal scrollback. The user re-enters the passphrase before PDF export. Select 5 to 32 words in the GUI or with `--words` in the CLI.
- Users may supply their own password. Normalize it to Unicode NFC before key derivation. Warn about weak passwords.
- The 16-byte authentication tag follows the ciphertext and counts toward `payload_len`.
- Use `zeroize` to clear the password, derived key and main data buffers when released. Complete erasure of copies held by libraries, the OS and the terminal cannot be guaranteed. Password fields discard undo and redo history.
- **A forgotten password cannot be recovered.**

Keep the password separate from the PDF and printed sheets. Anyone with a copy of an unencrypted archive can read its contents.

### 6.3. Grid

- Use a 1-bit raster at exactly 600 dpi.
- Synchronization markers are concentric squares measuring 7 × 7 modules at intervals of 64 modules. Align the outermost markers with the edges of the area.
- Fill free modules row by row, most significant bit first.
- **Interleaving** places byte `i` of `N = 255 × B` at `(i × s) mod N`. Choose `s` as the first integer coprime to N starting at `floor(N × 6180339887 / 10^10)`. Here `i = c × 255 + j` for codeword `c` and byte `j`.
- **Masking** applies XOR with the BLAKE3 XOF stream generated from `file_id || page_index` to avoid large uniform areas.
- Fill the remaining area after `N` bytes with the same stream.

### 6.4. Capacity per data sheet

| Module | low, KB | medium, KB | high, KB |
|---|---:|---:|---:|
| 4 dots | 196.458 | 183.306 | 157.002 |
| 5 dots | 125.714 | 117.298 | 100.466 |
| 6 dots | 87.235 | 81.395 | 69.715 |

1 KB = 1000 bytes. Capacity measures payload bytes. In protected, calculate D using the actual compressed container length plus 16 bytes when encrypted. In simple, use the original file length. Recovery sheets increase the sheet count without changing the capacity of each data sheet.

## 7. Simple mode

### 7.1. Principles

- The payload is the original file bytes without a container or mask.
- Each sheet displays the filename, length and BLAKE3 digest in text using an embedded font with Cyrillic support.
- All elements use vector graphics.
- With no mask, the reference marks must be independent of the data. Solid black scales on both sides have a tick at each row. Column scales mark byte boundaries at the top, bottom and every 32 rows. Black and white reference squares provide contrast samples. Sheets remain readable even if every byte is `0x00` or `0xFF`.

### 7.2. Grid

- A byte occupies 8 horizontal modules with the most significant bit on the left. A thin guide line runs down the middle of the 1-module gap between bytes.
- Row pitch is 1.5 modules, with a thicker divider every 8 rows.
- Decimal row numbers appear on the left.
- The final column holds the XOR of all data bytes in the row. It is additional to the byte counts in the table.
- Data rows come first, followed by a separate Reed–Solomon block.

RS codewords are logical groups. Data byte `i` belongs to word `i mod B` and stays in place on paper. Parity byte `j` of word `c` occupies position `j × B + c` in the parity block. Use `B = ceil(C / 223)`. Fill unused positions (8 bytes at 0.7 mm) with zeros and include them in the row XOR.

| Module | Bytes per row | Data rows | Parity rows | Data per sheet |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 bytes |
| 0.7 mm | 24 | 182 | 27 | 4368 bytes |
| 0.5 mm | 32 | 256 | 37 | 8192 bytes |

Simple always uses medium error correction.

### 7.3. Manual reading

Each sheet includes brief instructions in Russian and English.

> Each row contains bytes. Each group of 8 cells represents one byte. Black means 1 and white means 0. From left to right the cell weights are 128, 64, 32, 16, 8, 4, 2 and 1. Read rows from top to bottom, bytes from left to right and sheets in numerical order. Omit the last group in each row, which checks the other groups using XOR. Skip the Reed–Solomon block and parity sheets. Stop after the number of bytes shown in the file length field.

## 8. Rust decoder

1. Convert the source to grayscale. For PDFs the GUI uses CoreGraphics on macOS and Poppler/Cairo on Ubuntu to process each page separately in memory at 4960 × 7016 pixels. It writes no intermediate PNGs to disk.
2. Normalize contrast, determine orientation from the corner markers and align the sheet. Read both header copies as described in section 3.
3. In protected, refine synchronization marker locations, interpolate offsets and determine a threshold from the distribution of sample brightness. Remove the mask, reverse the permutation and correct RS errors. In simple, track ticks on both sides, read bytes by row, check the XOR and correct logical RS codewords.
4. Verify sheet hashes. Accept sheets from a single archive in any order and count duplicates once. Abort assembly if archive parameters conflict. Where possible, include headerless sheets before recovering missing blocks from parity.
5. Verify zero padding and `payload_hash`. In protected, decrypt and decompress the container as needed and verify the filename, length and BLAKE3 digest of the file. In simple, the payload hash is already the file hash.

Protected supports only complete recovery. In simple, if a header is known but too few sheets are readable, saving attempts to write two files and reports incomplete recovery. Preview and comparison with the original do not create these files.

- `<name>.partial` retains the original length and offsets, replacing missing bytes with zeros.
- `<name>.partial.json` records ranges as `{offset, len, page, reason}`. The reason `missing_page` indicates zero filling. The reason `uncorrectable` indicates a recorded but uncertain value.

### 8.1. Input limits and safeguards

- Argon2id parameters must satisfy m ≤ 4 GiB, t ≤ 10 and p ≤ 16.
- The shorter scan dimension must be at least 2400 pixels. The maximum area is 200 megapixels. A set may contain up to 1000 sources, counting each PDF page separately.
- The GUI accepts PaperBak PDFs up to 128 MiB each with 1 to 255 pages. It supports PaperBak payload encryption but cannot open password-locked PDF documents.
- Among duplicates with a valid `page_hash`, select the copy with the fewest corrected bytes.
- The zstd decoder reads one frame with a window of at most 128 MiB, verifies the declared size and rejects files larger than 1 GiB.
- Output filenames must be path-free UTF-8 strings of 1 to 255 bytes. Reject `.`, `..`, path separators, colons and control characters. Simple applies the additional truncation rule in section 4.
- PDF export, recovery and calibration write and sync a temporary file before publishing it without replacing an existing path. On macOS and Ubuntu, permissions are restricted to 0600 for new files and 0700 for new directories. Write the map first for partial results. If interrupted with only the map present, retry in a new directory.
- Hidden names, invisible bidirectional text controls and ambiguous filename endings require a safe replacement name before saving. Use `decode --name FILE_NAME` in the CLI or the rename dialog in the GUI. Legacy headers remain readable under the original rules.
- A separate `paperbak-render` process handles input PDFs. Each document has a 120-second CPU budget. I/O times out after 20 seconds without progress. On macOS the helper checks resident memory periodically and exits above 1 GiB. On Linux the helper limits its address space to 1 GiB, disables core dumps and sets no_new_privs. Linux previews of generated PDFs use the same helper. A separate process does not provide full OS isolation.
- Automatic decompression stops at 128 MiB. Explicitly choosing **Unlock / Open** allows decompression up to 1 GiB. For encrypted archives, the GUI displays Argon2id memory requirements before password entry.

### 8.2. Independent Python decoder

[paperbak_restore.py](recovery/paperbak_restore.py) recovers both v1 profiles without Rust, Cargo or an installed copy of PaperBak. See the [setup and examples](README.md#recover-with-python) in the README. The limits in section 8.1 apply to the Rust implementation.

- The script accepts PNG, TIFF, PDF and directory inputs. It groups sheets by shared header fields and keeps the verified duplicate with the fewest corrections.
- For protected sheets, it tracks cell boundary shifts along rows and columns using synchronization marks as anchors. For Simple, it marks bytes belonging to uncorrectable codewords.
- Each archive requires at least one readable header. For protected sheets with missing headers, the decoder tries indices using the mask and error correction. For Simple, it infers the number when one unknown sheet and one open position remain. Otherwise supply `--page N=SCAN` for each such sheet of a single archive. Numbers start at 1. The full payload hash confirms provisional assignments.
- Scans may contain up to 200 megapixels with a shorter side of at least 1,000 pixels. PDFs may contain up to 255 pages. A separate PDFium process renders grayscale pages at 600 dpi up to 40 megapixels. Each invocation has a 35-second timeout. This process has no full OS sandbox.
- Use a separate output directory on a filesystem that supports hard links. The script writes and syncs a temporary file before publishing it without replacing an existing path. New files have mode `0600` on macOS and Linux. For complete output, it skips identical files and adds a numeric suffix when contents differ.
- Exit status 0 means all recognized archives were recovered. Unreadable inputs may be skipped. When Simple sheets are insufficient, the script writes the map and data described in section 8 and returns 1. Protected archives yield no partial output.

## 9. CLI

```text
paperbak encode <FILE> -o <PDF> [--mode protected|simple] [--module <SIZE>]
                [--ecc low|medium|high] [--parity-pages N]
                [--no-encrypt | --own-password | --words N]
paperbak decode <SCANS...> -o <DIR> [--page N=SCAN]... [--name FILE_NAME]
paperbak info <SCAN>
paperbak verify <SCANS...> --original <FILE>
paperbak generate [-o <DIR>]
paperbak analyze <SCAN> [-o <DIR>]
```

- `encode` accepts cell sizes `4`, `5` or `6` in protected and `0.5mm`, `0.7mm` or `1.0mm` in simple. Choose 0 to 254 recovery sheets subject to D + R ≤ 255. Simple supports only medium correction and unencrypted output.
- `decode`, `info` and `verify` accept PNG and TIFF scans. The GUI supports PDF import. Password entry is interactive. The `--page` hint in `decode` uses one-based numbering.
- `info` reads a single sheet header. It reports the payload length in protected and also the filename and original size in simple. `verify` compares the recovered bytes with the original without saving a file.
- `generate` creates a calibration set in `calibration` by default. `analyze` processes a single calibration scan and saves results in `report` by default. The long form of `-o` is `--output`.

## 10. Desktop app for macOS and Ubuntu

Source builds offer ten languages in a dropdown. The language selector appears below **Help**. The app stores the choice in `~/Library/Application Support/PaperBak/language` on macOS. On Linux it uses `$XDG_CONFIG_HOME/paperbak/language` or `~/.config/paperbak/language` by default. All processing is local. Reading, compression, PDF creation, page processing, recovery and Argon2id run in background tasks.

In current source builds the GUI uses [JSON catalogs](locales/). A saved language code takes priority. On first launch the app checks macOS language preferences or Linux locale variables, trying the exact tag first and then a less specific tag (for example, `ru-RU` → `ru`). English is the fallback.

The build embeds the catalogs and rejects duplicate or unknown keys, blank values and incompatible formatting parameters. Missing strings fall back to English and fail the translation completeness test in CI. The interface language does not affect printed instructions.

### 10.1. Save

Select a file in the dialog, drag it into the window on macOS or X11, or launch the app with `--input <FILE>`. **Compact** corresponds to protected and **Simple** to simple. Before file selection, the app shows sheet capacity in KB above the preview. After loading, it shows the original size, archived size, total sheet count and breakdown into data and recovery sheets. If simple shortens the name, the app shows the printed name.

Changing cell size, correction level, recovery sheet count or encryption updates the estimate. Select recovery sheets automatically or manually. PDF preparation is disabled above 255 sheets. For example, with medium correction, encryption and automatic recovery, `demo/julia.png` takes one sheet at 5 dots and two data sheets plus one recovery sheet at 6 dots.

The preview shows a sample layout before PDF preparation. With encryption enabled, **Prepare PDF** requests passphrase confirmation. Once prepared, the PDF can be previewed, zoomed and saved. Changing settings discards the prepared PDF.

### 10.2. Restore

1. Add one or more files using the PDF and scan picker or drag and drop on macOS or X11. Combine PDF, PNG and TIFF sources from the same archive. Each PDF page gets its own row showing its position in the document.
2. The list shows each sheet’s archive number, role and corrected byte count or error. The summary shows the mode, distinct usable sheet count, required count and recovery allowance. Remove individual rows or clear the list. In simple, a sheet number field is available for scans with missing headers.
3. The filename and original size appear below the list **before folder selection**. Hover to see a long name in full. For files of at least 1000 bytes, the exact byte count appears alongside KB or MB.
4. **Compare with original…** checks byte-for-byte equality. **Restore to folder…** prompts for a destination. The recovered file stays off disk until this action.

| Mode | When the filename and size become available |
|---|---|
| Simple | As soon as the header is read. With missing sheets, the displayed size is the full file length. Saving may yield a partial result as described in section 8. |
| Compact without a password | After automatic assembly and verification in memory when enough usable sheets are available. If a header is readable but too few sheets are usable, **Unlock / Open** starts a manual assembly attempt. |
| Compact with a password | After entering the passphrase, choosing **Unlock / Open** and completing verification. A wrong password reveals neither field. |

In both modes the app saves and compares the verified file held in memory. Import caches decoded blocks. For headerless sheets, the app checks subsequent reads against the aligned image hash. Adding the same path again replaces its previous pages. Cancellation stops the queue after the current task. Five minutes of inactivity closes password dialogs and clears the decrypted result. Changing the page set, clearing the list or switching sections clears both the result and the entered password.

### 10.3. Calibration and help

**Calibration** creates a four-sheet set and analyzes a single PNG or TIFF scan. Section 13.1 describes the set and report. **Help** covers archive creation, printing, scanning and manual reading.

## 11. Printing and scanning

- Print at exactly 100% scale.
- Disable toner saving and image enhancement.
- Scan in grayscale at 600 dpi or higher without automatic corrections. Save PNG or TIFF files.

## 12. Project structure

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

The [build-macos.sh](scripts/build-macos.sh) script builds a locally signed `dist/PaperBak.app` for macOS 13 or later. Optionally set `PAPERBAK_SIGN_IDENTITY` to a Developer ID identity. Notarization for distribution is a separate step. Build the CLI separately with `cargo build --release -p paperbak`.

On Ubuntu, [build-ubuntu.sh](scripts/build-ubuntu.sh) builds a native AMD64 or ARM64 Debian package. It installs the CLI as `paperbak`, the GUI as `paperbak-gui`, a desktop launcher and the PDF worker under `/usr/lib/paperbak/`. The offline format reference is in `/usr/share/doc/paperbak/`. The GUI supports X11 and Wayland, XDG portal file dialogs and the system clipboard. Drag and drop is available on X11 and macOS. Use the file picker on native Wayland. See [Ubuntu installation](README.md#install-on-ubuntu).

The core generates PDFs and uses `image` for scans and `reed-solomon` for within-sheet correction. [parity.rs](crates/core/src/parity.rs) implements cross-sheet recovery. The GUI uses `rfd` for file dialogs and platform-specific PDF rendering. [Cargo.lock](Cargo.lock) pins dependency versions.

## 13. Development stages

| Stage | Deliverable |
|---|---|
| 1 | Test sheet generator and scan analyzer without GUI, encryption or container |
| 2 | Printing, scanning and error measurements |
| 3 | Selection of geometry, markers and density |
| 4 | Format definition, RS, `FORMAT.md` and test vectors |
| 5 | Complete encoding and recovery cycle |
| 6 | Encryption and parity sheets |
| 7 | Simple mode and manual recovery |
| 8 | CLI, calibration and GUI |
| 9 | Safe writes, password protection, separate PDF import process, compatibility tests and CI |
| 10 | Ubuntu desktop and CLI, PDF worker, Debian packages and cross-platform v1 tests |
| 11 | Offline v1 format and recovery manual · [PDF/A-2b](docs/recovery/PaperBak-v1.en.pdf) · [Markdown](FORMAT.en.md) |

**Paper acceptance test.** Print, scan and recover a 500 KB file byte for byte. This full run remains unconfirmed. The test plan also covers random incompressible data, an empty file, all-`0x00` and all-`0xFF` inputs, paper damage, duplicate scans, a wrong password and loss of any one sheet when `R ≥ 1`.

### 13.1. Calibration set

- Use the geometry in section 15 and reproducible random data.
- The quick sheet repeats samples of all three sizes three times at different locations. Three full sheets each test one module size.
- The report covers detected markers, bit and byte error rates, mean and maximum errors per codeword, counts of words exceeding medium (16) and high (32) thresholds and the remaining medium correction margin relative to the maximum.
- Diagnostic images show detected markers, the aligned scan and a bit error map.

The set contains `calibration.pdf` and four reference PNGs. Analysis produces `report.json`, `markers.png`, `aligned.png` and `errors.png`.

### 13.2. Verified results

- [Recovery experiments](RECOVERY-EXPERIMENTS.md) · All four trials reproduced the original bytes. Three used Epson scans and one used an encrypted digital raster.
- Epson L3210 tests used grayscale PNGs at 600 dpi. On full calibration sheets, the worst codeword had 26 incorrect bytes at 4 dots, 7 at 5 dots and 2 at 6 dots. This series led to the choice of 5 dots and medium correction. The first calibration series had an effective scale of about 92%. Use 100% for new printouts. Archives no longer use the 3-dot profile. The analyzer still supports older calibration sheets.
- Scans yielded `julia.png` (111,175 bytes), including recovery from sheets 1 and 3 with sheet 2 missing, and `пример.txt` (64 bytes) in simple. See [demo](demo/) for originals and PDFs.
- Automated tests cover the format, recovery from PDFs and mixed PDF and scan inputs, sheet estimates, filename and size display, and correct and incorrect passwords. Run `cargo test --release --workspace` for the regular suite. Run `cargo test --release --workspace -- --include-ignored` to include Epson tests when `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` and `simple.png` are available locally in `scans/`.
- Ubuntu 24.04 packages were installed and launched with X11 and Wayland in ARM64 and emulated AMD64 containers. Both read all three pages of the macOS demo PDF and recovered the original files from the Epson scans. macOS recovered `julia.png` from pages 1 and 3 of archives created by both Linux builds. The full encrypted preview test with a 1 GiB Argon2id allocation ran only on macOS due to limited Docker memory.
- The Python decoder recovered `julia.png` (111,175 bytes) from the Epson L3210 scan `julia-5dots.png` and separately from `p1.png` and `p3.png` without sheet 2. It recovered `пример.txt` (64 bytes) from `simple.png`. All results matched the originals byte for byte.

## 14. Open decisions

- Splitting large archives into independent groups of sheets.
- Testing duplex printing for show-through. Single-sided printing is currently recommended.
- A separate printable passphrase card remains a proposal.

## 15. Summary of v1 format definitions

See the [full specification](FORMAT.en.md) for test vectors. The following formulas cover protected mode and the shared error correction codes.

**GF(2^8)** uses polynomial `0x11D` and primitive element `α = 2`.

**Within-sheet and header RS** uses systematic encoding with generator `∏(x − α^i)` for `i = 0..P−1`. Data precedes parity, highest-degree coefficient first. Shortening omits leading zeros.

**Cross-sheet RS** uses a Cauchy matrix. Compute `parity[r] = Σ data[d] / ((D + r) ⊕ d)` byte by byte in GF(2^8).

**CRC32** uses CRC-32/ISO-HDLC.

**Protected raster** dimensions are 4960 × 7016 pixels. The data area starts at (236, 472) with `W = 4488` and `H = 6070`. For a module of `m` pixels, `gw = floor(W/m)` and `gh = floor(H/m)`.

**Synchronization markers** use `K = ceil((gw−7)/64)` and `L = ceil((gh−7)/64)`. Each marker starts at `x = min(64k, gw−7)`, `y = min(64l, gh−7)` for `k = 0..K` and `l = 0..L`. Marker cell (dx, dy) is black when `max(|dx−3|, |dy−3|) ≠ 2`.

**Protected codewords** use `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` and `k = 255 − P`. Word `c` contains sheet bytes `[c·k, (c+1)·k)`.

**Masking** uses the BLAKE3 XOF stream generated from `file_id (16 bytes) || page_index (u16 BE)`. Apply it in physical position order after interleaving. Fill spare bits after `N` bytes directly from the same stream.
