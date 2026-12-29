# PaperBak v1 · protected and simple

English · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

The format specification and test vectors in this document are dedicated to the public domain under [CC0 1.0 Universal](LICENSE-CC0).

The following sections describe the protected profile. The [simple](#simple) section specifies changes to the header fields, byte layout and grid. All integers are unsigned and big-endian. Indices and offsets start at zero. Ranges exclude the upper bound. Hashes are stored as raw bytes and detect corruption. Encrypted archives also require authentication tag verification.

## Container

Write the following fields in order. Store the filename length in bytes (u16), the UTF-8 filename without a path or terminating null, the file length in bytes (u64), the BLAKE3-256 digest of the file and exactly the declared number of file bytes. The filename must be 1–255 bytes long. Reject the names `.` and `..`, as well as names containing a forward slash, backslash, colon or control character. Empty files are valid. The container size is 42 + filename length + file length in bytes.

## Payload

Flags 0 indicate a legacy container with no transformations. Flags 1 indicate a single zstd frame compressed at level 19. Flags 3 indicate the same frame followed by encryption. New archives use 3 by default or 1 with `--no-encrypt`. Reject all other combinations. Let L be the payload length in bytes after all transformations.

For flags 3, normalize the passphrase to Unicode NFC and encode it as UTF-8. Argon2id version 0x13 derives a 32-byte key. The defaults are m = 1,048,576 KiB, t = 3 and p = 4. The respective maxima are 4,194,304 KiB, 10 and 16. Generate a random salt and nonce for each archive. Apply XChaCha20-Poly1305 once to the entire frame. Form the additional authenticated data (AAD) by concatenating header byte ranges [0,7), [9,25) and [152,198) in that order. Append the 16-byte tag to the ciphertext and include it in both L and the payload hash. Without encryption, all bytes in [152,198) must be zero.

## Splitting the payload into pages

Set P to 16, 32 or 64 for low, medium or high error correction, respectively. For B codewords, the capacity is C = B × (255 − P) bytes. The data page count D = ceil(L/C) must be in the range 1…255. Split the payload into D consecutive blocks of C bytes, padding the last block on the right with zeros. Use the same randomly generated 16-byte identifier for all pages. The defaults are a 5-dot module and medium error correction.

| Dots m | ID | Grid | B | low | medium | high |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Add R recovery blocks to the D data blocks, with D + R ≤ 255. By default, R = 1 for D ≥ 2 and 0 otherwise. For each byte offset in recovery row i = D + r, where 0 ≤ r < R, sum `data[j] / (i XOR j)` over j from 0 through D−1. Here `data[j]` is the byte at that offset in data block j. Use GF(256) with polynomial 0x11D and XOR for addition. Apply the same within-page encoding independently to all D + R blocks.

## Header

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

## Reed–Solomon coding and byte order

Define GF(256) using polynomial 0x11D with α = 2. For P parity bytes, the generator is the product of (x − α^i) for i from 0 through P−1. Store the highest-degree coefficient first. Append to the data M exactly P bytes representing the remainder of M(x) × x^P divided by the generator. The header always uses P = 32. Prepend 21 implicit zero bytes before encoding the header and omit them on paper.

Split the block into B consecutive chunks of 255 − P bytes and encode each independently. Concatenate the codewords in order into array A of length N = 255 × B. Choose s as the smallest integer coprime to N that is at least floor(N × 6180339887 / 10000000000). Unsigned 64-bit arithmetic suffices.

Generate stream X using BLAKE3 XOF in ordinary unkeyed mode with the 18 header bytes [9,27) as input. Initialize the physical byte array with this stream. For each i in [0,N), XOR A[i] into the byte at position (i × s) mod N. For spare bits beyond the first N bytes, continue stream X from byte offset N. Emit the most significant bit of each byte first.

## Raster and printing

Use an A4 page of 4960 × 7016 pixels at 600 dpi. The origin is at the top left. X increases to the right and Y increases downward. Logical 1 is black. Print at actual size without scaling. The decoder ignores PDF captions.

- The four corner squares are 165 pixels wide and start at x ∈ {236,4559}, y ∈ {236,6615}. The top-left square is solid black. The other three use the marker pattern below. For a local pixel coordinate p, the cell index is floor(7p/165).
- Place two copies of the header at (1098,256) and (1098,6570). Each spans 234 columns and 8 rows. Each byte occupies one column, most significant bit at the top. On each axis, boundary i lies floor((1500i+63)/127) pixels from the header origin. Do not interleave or mask the header.
- The grid starts at (236,472). Each cell measures m × m pixels. The grid is floor(4488/m) cells wide and floor(6070/m) cells high.
- On each axis of length n cells, marker starts are min(64i,n−7) for i from 0 through ceil((n−7)/64), inclusive. Place a 7 × 7 square at every intersection. In local cell coordinates (x,y), a cell is white if and only if `max(|x−3|,|y−3|) = 2`.
- For M markers, B = floor((width × height − 49M)/2040). Write the physical bitstream into the remaining cells from left to right and top to bottom, skipping all marker cells.

## Recovery

Apply Reed–Solomon correction to each header copy and check its CRC. If both copies are valid, they must match. Validate the fields, size and consistency across pages. Read N bytes from the physical stream. For each i in [0,N), read the byte at j = (i × s) mod N and XOR it with X[j] to remove the mask. Correct the codewords, strip parity and verify the block hash. For duplicate scans, retain the verified block with the fewest corrections.

If neither header copy is readable but parameters are known from other sheets of the same archive, try the missing indices using the mask and Reed–Solomon checks. Only the final payload check can confirm such blocks.

Any D distinct usable blocks suffice. Select one parity row for each missing data block. Subtract the contributions of the known blocks and solve the system for the unknown columns over GF(256). Concatenate the D data blocks in order. Verify that all padding bytes beyond L are zero, remove them and check the payload hash.

For flags 3, verify the tag and decrypt. For flags 1 or 3, then decompress exactly one frame with a window of at most 128 MiB. Reject trailing bytes, data sizes above 1 GiB and any mismatch with the declared length. Verify the file hash. On failure, do not output a recovered file.

**Implementation example.** The [Python decoder](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) reads both v1 profiles independently of the app. See the [recovery instructions](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Implementations may choose their own scan recognition algorithms.

## Test vectors

The [reference values](crates/core/vectors/protected-v1.txt) use flags 0, filename `a`, the three ASCII bytes `abc` as file contents, identifier 00 01 … 0f, m = 5 and P = 32. In line order, the file contains all 234 header bytes in hex, the first 32 mask bytes in hex, the stride in decimal and the BLAKE3 digest of the first N physical bytes after masking. The test `archive::tests::vector` checks these values.

Independent Reed–Solomon vectors were computed by polynomial division for the byte sequence 0…(254−P), inclusive. The test `independent_rs_vectors` in [archive.rs](crates/core/src/archive.rs) lists the expected parity bytes.

## Simple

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
