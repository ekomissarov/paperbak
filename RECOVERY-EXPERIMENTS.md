# Can someone recover a PaperBak v1 file from the manual alone?

**Four trials produced four byte-for-byte matches.** In each trial Claude received the English v1 manual, unlabeled page images and, for the encrypted archive, the passphrase. It wrote a separate decoder. The organizer then ran the submitted code locally and compared the results with the originals.

The most demanding physical scan needed 1,079 byte corrections. Another archive was missing a whole data sheet. Both yielded the same original image through different encodings.

## Scope and controls

- Each task was prepared for a fresh conversation without the PaperBak repository, previous solutions, original files, filenames as hints or expected digests. The assignment allowed general-purpose libraries and algorithm references. Each submitter was asked to return an executable decoder, an output ZIP, a report and any assumptions.
- The input manual was [edition 1 of FORMAT.en.md](https://github.com/ekomissarov/paperbak/blob/34e3d06d2c33d27e25d240a63963882d2cda63c9/FORMAT.en.md) with repository navigation removed. [Edition 2](FORMAT.en.md) incorporates the lessons below. Both describe the same v1 archives.
- The organizer reviewed each submission, then ran its decoder without network access or access to the repository or originals in a macOS sandbox. Dependencies were prepared separately. The organizer compared the single ZIP member’s filename and bytes outside the sandbox, including trailing newlines. SHA-256 below is an external record. PaperBak uses BLAKE3 internally.
- A, B and D used grayscale PNG scans of physical sheets from one Epson L3210 at 600 dpi. C used a digital raster at 600 dpi. Letters in this report identify experiments, independently of the synthetic vectors in §§12–13 of the manual.

## Results

| Trial | Material supplied | Verified output | Evidence from the submitted decoder |
|---|---|---|---|
| A | Compact, 6 dots, Zstandard. Only DATA 1 and PARITY 3 of three sheets | julia.png · 111,175 bytes | 48 and 38 corrected bytes. Rebuilt DATA 2 from parity and verified the payload and file. |
| B | Simple, 1 mm cells, one sheet | пример.txt · 64 bytes | Recovered the UTF-8 name and three LF characters, including the last one. All 10 body words passed without correction. |
| C | Compact, 6 dots, encrypted and compressed, one sheet | record-8037c06d5f.bin · 16,531 bytes | All 365 words passed. A wrong passphrase failed authentication. An empty passphrase was rejected before key derivation. Both failures produced only a log. |
| D | Compact, 5 dots, uncompressed and unencrypted, one sheet | julia.png · 111,175 bytes | Both header copies agreed after alignment. 454 of 526 body words needed correction. The worst word needed 7 of the 16 correctable bytes. |

### Original file digests

```text
30715f3f52e0e0516789a9da5ec2ae07da9645562aa7788281ae1d65438ad8bb  julia.png
c473e920c6b6d0daf2b313f37759354c27e3f507122c423b3dbd8f0b202325e1  пример.txt
5272945ba2bde0d8eb22b503a58525493188ede8735c7838e45d515a3ada353a  record-8037c06d5f.bin
```

### Cross-checks by the organizer

The decoder from A also recovered D. Conversely, the decoder from D read the two original scans from A, rebuilt the absent second data block and decompressed the file. These runs reuse the same inputs and count as cross-checks only.

After the reader changes for edition 2, both the Rust CLI and the standalone Python decoder reproduced all four original files. Both rejected a wrong passphrase in C and recovered D despite an extra truncated PNG.

| Body bytes corrected | A, DATA 1 + PARITY 3 | B | C | D |
|---|---:|---:|---:|---:|
| Submitted decoder for each trial | 48 + 38 | 0 | 0 | 1,079 |
| PaperBak Rust | 28 + 31 | 0 | 0 | 763 |
| PaperBak Python | 44 + 36 | 0 | 0 | 1,005 |

Sampling changes the input to Reed–Solomon correction. The counts include parity symbols within codewords and exclude header repairs. The acceptance criteria are integrity checks and exact file equality.

## What the trials changed

**Read each header independently (§8).** A nominal sample of the upper strip failed in A, B and D. In A the lower copy sufficed. In B and D the upper copy also passed after a shift of two and one nominal pixels upward, respectively. Test both copies with RS and CRC. Reject disagreement between valid copies.

**Follow the printed grid (§9).** On D, the best marker-only strategy still left 523 of 526 words unreadable. Tracking vertical edge phase with multi-point sampling recovered every word with 2,856 corrections. Tracking both axes reduced the count to 1,079. On B, ticks on the two rails supplied row alignment for Simple.

**Resolve threshold ties (§9).** In a diagnostic replay of C, selecting the first minimum gave a threshold of 7 and 365 unreadable words. The submitted reader selected 116 in the middle of a broad minimum and recovered every word without correction. These thresholds belong to that raster and implementation. Edition 2 gives a deterministic rule and small numerical examples.

**Isolate bad inputs (§11).** An extra truncated PNG stopped the submitted B, C and D readers in separate negative tests. A reader should record that failure and continue with other copies. An incomplete set must never be reported as a verified file.

## How to repeat the experiment

1. Choose a new original unknown to the implementer. Record its exact name, length and SHA-256 privately. Print and scan at the intended settings or explicitly label a digital raster test.
2. Give the implementer just the [offline manual](docs/recovery/README.md), the lossless images with neutral names and any required passphrase. Withhold this report and the implementation. Record the tools, model or human participants, access restrictions and any hints.
3. Ask for a one-command decoder, dependencies, a per-page diagnostic log and a ZIP containing exactly one recovered file. Require an explicit failure if verification fails.
4. Inspect the code and rerun it offline in a disposable environment without the original. Compare the name and every byte externally. Repeat with a wrong passphrase, insufficient pages and a damaged extra scan where applicable.

## Limits

The trials used one AI system in separate sessions, three distinct original files and one printer/scanner. A and D shared the original. Prior exposure during training and the full conditions of the original sessions cannot be independently verified. The submissions covered different subsets of v1. The scans, private controls and submitted source ZIPs are local experiment records and are not bundled here.

These trials demonstrate recovery in the tested conditions. They do not measure paper lifetime or a general success rate. Human transcription, aged paper, encrypted physical sheets and other devices need separate testing. Keep another backup and test a real restore before relying on a printed archive.
