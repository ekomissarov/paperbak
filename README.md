# PaperBak — Back up files on paper and restore them from scans

English · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Download](#download)

PaperBak is a free, open-source tool for offline backups on macOS and Ubuntu. It encodes a file as a black-and-white grid in a printable PDF. Print it on A4 paper, then scan the sheets at 600 dpi to recover the original file byte for byte.

![Print julia.png on three A4 sheets and scan at 600 dpi to recover an identical file](docs/images/paperbak.png)

The desktop app and command-line tool use the same v1 archive format. You can create a backup on one platform and restore it on the other.

[Choose recovery sheets](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Try the demo](#try-it-without-a-printer) · [Print a backup](#make-and-test-a-paper-backup) · [Use the CLI](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Download PaperBak 0.1.3

Download the installer and checksum from the same row. Save both files in one folder. You don’t need Rust to install a prebuilt package.

| System | Installer | Checksum | Installation |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Release notes and all files](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 supports ten interface languages. Choose your language below Help in the sidebar.

| Create a backup | Restore and verify |
|:---:|:---:|
| [![PaperBak — 2 data sheets + 1 recovery sheet](docs/images/screenshots/en-save.webp)](docs/images/screenshots/en-save.webp) | [![PaperBak — Sheets 1 and 3 are enough for an exact match](docs/images/screenshots/en-restore.webp)](docs/images/screenshots/en-restore.webp) |
| 2 data sheets + 1 recovery sheet | Sheets 1 and 3 are enough for an exact match |

You can also open the [demo PDF](demo/parity-test.pdf) directly in PaperBak.

## When is a paper backup useful for long-term storage?

Slip a paper backup of a device’s configuration file into its service manual. When the device needs a reset, a technician can scan the sheets to recover the file under its archived name. For short notes, Simple mode also lets you transcribe the data by hand.

Test the printed backup and keep a separate digital copy. If the app is no longer available, the [independent Python decoder](#recover-with-python) can recover v1 archives from scans or a PaperBak PDF.

> **PaperBak is designed to outlive PaperBak itself.**
>
> Your data can be recovered even if the original software, its source code and its developers are no longer available.

Keep this manual with the sheets. Recovery requires enough readable pages, the archive parameters, implementations of the listed standard algorithms and, for encrypted archives, the passphrase.

**Offline v1 format and recovery manual** · [PDF/A-2b](docs/recovery/PaperBak-v1.en.pdf) · [Markdown](FORMAT.en.md) · [Recovery experiments](RECOVERY-EXPERIMENTS.md)

## Choose a mode

| | Compact (default) | Simple |
|---|---|---|
| Best for | Images, documents and other small binary files | Short notes or data you may need to transcribe by hand |
| CLI mode | `protected` | `simple` |
| Compression | zstd | None |
| Encryption | On by default, optional | None. Anyone with a sheet can read the name and data. |
| Default capacity per data sheet | 117,298 bytes of compressed archive data | 2,016 original file bytes |
| Recovery | PaperBak reconstructs and checks the whole file | PaperBak or manual transcription using the printed instructions |

## How many recovery sheets do I need?

**Add one recovery sheet for each sheet you want to be able to lose.** With 10 data sheets and 2 recovery sheets, PaperBak can restore the file from **any 10 of the 12**. You can lose two data sheets, one of each kind, or both recovery sheets. If you lose three, the remaining nine are insufficient for a full recovery.

Each recovery sheet combines information from all the data sheets. In both Compact and Simple, **error correction** repairs damaged cells within a sheet. If a sheet is still unreadable after correction, it counts as missing. **Recovery sheets** let PaperBak reconstruct missing data from the distinct, readable sheets that remain. Scanning the same sheet twice still counts as one sheet.

If your file takes 10 data sheets, each recovery sheet adds 10% to the print job.

| Sheets you can lose | Recovery sheets to add | Total sheets | Extra paper |
|---|---:|---:|---:|
| None | 0 | 10 | 0% |
| Any 1 | 1 | 11 | 10% |
| Any 2 | 2 | 12 | 20% |
| Any 3 | 3 | 13 | 30% |
| Any 5 | 5 | 15 | 50% |

**Auto** adds no recovery sheets for a single data sheet and exactly one for any larger set. It uses a fixed count regardless of archive size. For the 10 + 2 example, select **2** manually or pass `--parity-pages 2` on the command line. The archive must fit within 255 sheets including recovery sheets.

## Install on macOS

The DMG is for Apple Silicon Macs only. In Terminal, go to the folder containing both downloads and verify the disk image.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. If the check reports `OK`, open the `.dmg` file.
2. Drag **PaperBak.app** into **Applications**.
3. Eject the disk image and launch **PaperBak** from Applications.

Version 0.1.3 is signed locally and has not been notarized by Apple. If macOS cannot verify the developer and you trust the source, go to **System Settings → Privacy & Security** after the first launch attempt and select **Open Anyway** for PaperBak. See [Apple’s instructions](https://support.apple.com/en-us/102445).

### Build the macOS app from source

Build the app from source on macOS 13 or later. You need Apple's Command Line Tools and a current stable [Rust toolchain](https://www.rust-lang.org/tools/install) with Cargo. If the Apple tools are missing, run `xcode-select --install` and finish the installer first.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

The script builds and locally signs `dist/PaperBak.app`. You can drag it into Applications. The first build may download dependencies. Encoding and recovery work offline. Choose the interface language below **Help** in the sidebar. The app remembers your choice.

## Install on Ubuntu

Run `dpkg --print-architecture` and match the result (`amd64` or `arm64`) to the [download table](#download). For another Ubuntu release, [build the package locally](#build-the-ubuntu-package).

Open a terminal in the folder containing the `.deb` and `.sha256` files. These commands verify the checksum and install and launch PaperBak only if it matches.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

The package includes the GUI, CLI, Poppler PDF helper and v1 format reference. You can also start **PaperBak** from the applications menu. The terminal command `paperbak` runs the CLI. Both X11 and Wayland use the desktop file chooser portal. On native Wayland, use **Choose a file** or **Add PDF or scans**. Drag and drop is available on X11 and macOS. The language setting lives in `$XDG_CONFIG_HOME/paperbak/language`, defaulting to `~/.config/paperbak/language`. Use **Ctrl+V** to paste a password. The offline format reference is in `/usr/share/doc/paperbak/`.

### Build the Ubuntu package

Install a current stable [Rust toolchain](https://www.rust-lang.org/tools/install) with Cargo. On Ubuntu Desktop, run the following in a terminal. Build as your normal user.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

For development use `cargo run --locked --release -p paperbak-gui`. The GUI needs a working OpenGL/EGL driver and an XDG desktop portal with a file chooser backend. Allow memory for the desktop, PDF rendering and scans in addition to the default 1 GiB Argon2id allocation for encrypted archives. The package installs its helper under `/usr/lib/paperbak/`. Keep it with the GUI for PDF import and preview. Archives use the same v1 format on both platforms.

## Try it without a printer

The repository includes an unencrypted [three-sheet demo](demo/parity-test.pdf) containing [julia.png](demo/julia.png). Two sheets hold data and the third provides recovery.

1. Open **Restore**, click **Add PDF or scans** and select `demo/parity-test.pdf`. Each PDF page appears as a separate row.
2. Remove the row for **page 2** using **×**. This leaves data sheet 1 and recovery sheet 3. The PDF on disk stays intact.
3. Check that the app identifies **julia.png** and reports a size of **111,175 bytes**. Choose **Compare with original…** and select `demo/julia.png` to check every byte without saving a copy.
4. To keep the result, choose **Restore to folder…** and select an empty folder.

You can also try the [single-sheet archive](demo/paperbak-test.pdf) or the [Simple text example](demo/simple.pdf). Direct PDF recovery tests the archive. To check your printer and scanner, repeat the test with physical sheets.

## Make and test a paper backup

1. **Choose a file.** In **Save**, click **Choose a file**. For a first test, use `demo/julia.png`. The app shows capacity per sheet, the data and recovery sheet counts, and the total before you export. For several files, first bundle them into one archive.
2. **Choose the settings.** Start with Compact, 5 dots and Medium correction. With the sample image, this takes one sheet. At 6 dots it takes two data sheets plus one automatic recovery sheet. Larger cells are easier to scan but hold fewer bytes.
3. **Prepare the PDF.** Click **Prepare PDF**, record and confirm the passphrase, review the pages, then click **Save PDF…**. Store the passphrase separately from the sheets. **A lost passphrase cannot be recovered.**
4. **Print and scan.** Print single-sided on A4 at 100% scale and 600 dpi. Turn off fit-to-page, ink saving and image enhancement. Scan each full page, including all four corner marks, in 8-bit grayscale at 600 or 1200 dpi. Save one PNG or TIFF per sheet. Disable automatic cropping and corrections.
5. **Verify the paper copy.** In **Restore**, add only the scans for this test, in any order. For an encrypted archive, enter the passphrase and click **Unlock / Open**. Check the file name and original size, then use **Compare with original…**. A successful comparison confirms that the scans reproduce the original bytes.

For later recovery, the desktop app can combine scans and PDF pages from the same archive. It counts duplicate sheets once. A PaperBak PDF can contain up to 255 pages and be up to 128 MiB. The app supports PaperBak's own encryption but cannot open a PDF locked with a separate document password. Choose **Cancel** during import to stop after the current task. Already checked sheets remain available.

### Recovery safeguards

- The desktop app keeps decoded page blocks in memory. Saving a verified file uses the same bytes you previewed. To replace a scan, add its path again. Headerless pages are checked against their original aligned image before reuse.
- Password fields discard undo and redo history. The app clears password dialogs and unlocked encrypted results after five minutes of inactivity. Leaving Restore also clears the unlocked result. Keep your passphrase separately.
- Automatic decompression stops at 128 MiB. To continue with a larger archive, click **Unlock / Open**. The full output limit is 1 GiB. Check the Argon2 memory requirement before opening an encrypted archive.
- Imported PDFs are rendered by a separate local process with a 120-second CPU budget per document, a 20-second socket inactivity timeout and a 1 GiB memory limit (resident memory watchdog on macOS, address space limit on Linux). This limits failures but does not provide an OS sandbox. Keep your OS and PDF libraries up to date. A successful byte check does not establish who created an archive.
- On macOS and Ubuntu new output files are owner-only (0600), and newly created output directories are private (0700). Existing directories keep their permissions. Output files are published only after a successful write and sync, without replacing existing files.
- The app prompts for a new name if a stored name is hidden or ambiguous. The CLI accepts a single visible file name, for example `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. File contents and archive format stay unchanged.

### Capacity and limits

Compact capacity depends on cell size and the amount of error correction. Each value below is the number of payload bytes on one A4 data sheet at 600 dpi.

| Cell size | Low | Medium | High |
|---|---:|---:|---:|
| 4 dots | 196,458 | 183,306 | 157,002 |
| 5 dots | 125,714 | **117,298** | 100,466 |
| 6 dots | 87,235 | 81,395 | 69,715 |

The app uses decimal KB (1,000 bytes). Compact counts the compressed file and metadata, plus a 16-byte authentication tag when encrypted. Already compressed files may grow slightly. The input limit is 1 GiB, but the processed archive still has to fit within 255 sheets including recovery sheets. Encryption uses XChaCha20-Poly1305 with Argon2id, which uses 1 GiB of memory by default.

Simple uses Medium correction and stores bytes in their original order. File names longer than 64 UTF-8 bytes are shortened. The app shows the name that will appear on paper.

| Cell size | Data bytes per row | Bytes per sheet |
|---|---:|---:|
| 1.0 mm (default) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

## Command line

The Ubuntu package includes `paperbak`. If you installed it, skip the Cargo command and replace `./target/release/paperbak` with `paperbak` in all examples. For a source build, run these commands from the repository root.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

The default command displays five random words from the bundled [EFF word list](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) and asks you to repeat them. On compatible terminals the CLI uses the alternate screen. Terminal logging and screen capture may still record the phrase. Password prompts require an interactive terminal.

| Option | Effect |
|---|---|
| `--words 7` | Generate a seven-word passphrase. The allowed range is 5–32. |
| `--own-password` | Prompt for your own password twice. |
| `--no-encrypt` | Keep compression but let anyone with the archive read it. |
| `--module 5 --ecc medium` | Use the default Compact settings. Other sizes are 4 and 6 dots. Other correction levels are `low` and `high`. |
| `--parity-pages 2` | Add two recovery sheets. Use 0 to disable recovery sheets. |

The CLI reads **PNG or TIFF scans**. Use the desktop app for direct PDF import. To reproduce the missing-page demo on paper, print pages 1 and 3 of [parity-test.pdf](demo/parity-test.pdf) and save the scans as `scans/p1.png` and `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` reads one sheet's header. `verify` compares the decoded bytes without writing a file. `decode` writes to a directory. Archive export and recovery refuse to overwrite existing files. Treat files recovered from unfamiliar sources with care.

## Recover with Python

Download [paperbak_restore.py](recovery/paperbak_restore.py) to recover v1 Compact and Simple archives from PNG, TIFF or PDF without the app or Rust. The script is available separately in the repository. The 0.1.3 installers do not include it.

To try it without a printer, run these commands from the repository root on macOS or Ubuntu with Python 3.10 or later and `venv`.

This example uses Python 3.12. For another supported version, replace `python3.12` with the corresponding interpreter command. Create the environment once. In each new terminal, run `source .venv/bin/activate` from the project root.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

If `cmp` exits silently with status 0, all 111,175 bytes match. Scans require NumPy and Pillow. Add pypdfium2 for PDFs, zstandard for compressed archives and cryptography with Argon2id support for encrypted archives. The script includes a BLAKE3 implementation, so the `blake3` package is optional.

If you have only sheets 1 and 3 from this example, substitute your own scan paths below. Sheet 3 supplies the recovery data for sheet 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

If you downloaded only the script, replace `recovery/paperbak_restore.py` with its location. You can pass a folder instead of individual files. Input and output default to the current directory. Use a separate empty folder with `-o` and trusted inputs. PDF rendering runs in a separate process without a full OS sandbox.

Each archive needs at least one readable header. If the number of a headerless Simple sheet is ambiguous, use `--page 2=unknown.png`. Sheet numbers start at 1. Encrypted archives prompt for the passphrase. Insufficient Simple sheets can produce [partial recovery files](#incomplete-simple-archives) and exit status 1.

## Read a Simple sheet by hand

The [Simple demo](demo/simple.pdf) encodes a [64-byte UTF-8 text file](demo/пример.txt). Each sheet carries instructions in English and Russian. You can generate a fresh copy with the following command.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Start at row 001 of the DATA block. Each group of eight cells represents one byte. From left to right the weights are 128, 64, 32, 16, 8, 4, 2 and 1. Add the weights of the black cells.
2. In the first group, cells two and four are black. The result is `01010000`, or 64 + 16 = 80, hexadecimal `50`, the letter **P**. The next group gives `41`, the letter **A**.
3. Write each byte as two hex digits, including `00` for an empty group. Read left to right, then top to bottom. The rightmost XOR group checks the row. XOR of all groups including that check byte should give zero. Leave the check byte out of the file.
4. The first row should read `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`. Four rows of 16 bytes complete this example. Preserve the original UTF-8 bytes.
5. For larger files, read DATA sheets in order. Skip the Reed–Solomon blocks and PARITY sheets. Stop at the printed file length. To turn your hex pairs into a file, run `xxd -r -p bytes.hex > manual-copy.txt`. Compare its BLAKE3 hash with the printed value.

### Incomplete Simple archives

If both header copies on a sheet are unreadable, PaperBak needs at least one valid header elsewhere in the archive. It can infer a single missing position. For ambiguous cases, enter the printed page number in the app or use `--page` with `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

If recovery sheets cannot cover the missing data, Simple can save a file ending in `.partial` and a matching `.partial.json` map while reporting an error. Missing ranges contain zeros and uncertain ranges contain unverified bytes. Always keep the map with the file. The map is written first. If only a map remains after an interruption, retry in a new directory. The displayed size is the full original length. Compact only returns a complete, verified file.

## Calibrate your printer and scanner

The calibration scans `scans/calibration-4dots.png`, `scans/calibration-5dots.png` and `scans/calibration-6dots.png` contain test patterns. Use `analyze` for these sheets. For single-sheet recovery, use `scans/julia-5dots.png`. These Epson scans are local files excluded from the repository.

Open **Calibration** in the app or run the following commands. The second command checks the analyzer against a reference image without printing anything.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Open the generated `calibration/calibration.pdf`. Page 1 compares three cell sizes. Pages 2–4 test 4, 5 and 6 dots across a whole page. Start with pages 1 and 3. Scan each separately and use a fresh report directory for each run. Both calibration commands refuse to overwrite existing outputs.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` records error rates, detected markers and error counts per 255-byte codeword. `max_errors` is the worst count. `margin` is 16 minus that count. `over_limit` and `over_limit_high` count words exceeding 16 and 32 errors respectively.
- `markers.png` shows detected and missing synchronization marks. `aligned.png` shows the aligned grayscale scan. `errors.png` marks incorrect bits in black.

If the margin is near zero, try larger cells or stronger correction. Repeat the full-page test. On the project's Epson L3210, 5 dots with Medium correction worked well at 600 dpi. Check your own hardware before choosing a denser setting.

## Development and references

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

The [security workflow](.github/workflows/security.yml) checks macOS and Ubuntu builds and RustSec advisories on pushes, pull requests and a weekly schedule. Run `cargo audit --deny warnings` locally with cargo-audit installed.

The macOS build script defaults to local ad hoc signing. For distribution, set `PAPERBAK_SIGN_IDENTITY` to a Developer ID Application identity. The script signs the helper and app. Distribution outside the Mac App Store also requires a separate notarization step before publication.

Ubuntu CI builds native Debian packages, installs them and launches the GUI under Xvfb and headless Weston. After installing the package, reproduce this with `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` and `dbus-run-session -- ./scripts/test-ubuntu.sh`.

Tests that require local Epson scans are skipped by default. Run `cargo test --locked --release --workspace -- --include-ignored` to include them when the scans are available. The project specification ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) lists the required files. The v1 format reference ([English](FORMAT.en.md) · [Русский](FORMAT.md)) includes the layout and test vectors. Simple sheets use [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) for Cyrillic text.

### Translating the interface

A source build uses your system language preferences until you choose a language manually. English is the fallback. The app embeds translations at build time. Changing the interface language leaves printed sheets and the v1 format unchanged.

To add a language, copy [en.json](locales/en.json) to `locales/<code>.json` (for example, `nl.json`). Set `locale.name` to the language’s native name. Translate the values, keeping keys and placeholders such as `{0}` and `{0:.2}` intact. You can reorder placeholders. See [ru.json](locales/ru.json) for an example and run `cargo test --locked --release -p paperbak-gui`. Rebuilding adds the language to the selector automatically.

## Licensing

PaperBak is free and open source. The source code is available under the [MIT License](LICENSE).

The [archive format specification](FORMAT.en.md), including its test vectors, is dedicated to the public domain under [CC0 1.0 Universal](LICENSE-CC0). You can use it to build and test an independent decoder without relying on the PaperBak app.

Third-party components retain their own licenses. The bundled Liberation Mono font is distributed under the [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION).

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Support

PaperBak is free to use. Voluntary donations are welcome.

| Asset | Network | Wallet address |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
