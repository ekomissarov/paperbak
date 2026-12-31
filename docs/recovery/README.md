# PaperBak v1 recovery manual · Edition 2

| Language | Canonical Markdown | Print · 14 A4 pages |
|---|---|---|
| English | [FORMAT.en.md](../../FORMAT.en.md) | [PDF/A-2b](PaperBak-v1.en.pdf) |
| Русский | [FORMAT.md](../../FORMAT.md) | [PDF/A-2b](PaperBak-v1.ru.pdf) |
| Deutsch | [FORMAT.de.md](../../FORMAT.de.md) | [PDF/A-2b](PaperBak-v1.de.pdf) |
| Español | [FORMAT.es.md](../../FORMAT.es.md) | [PDF/A-2b](PaperBak-v1.es.pdf) |
| Français | [FORMAT.fr.md](../../FORMAT.fr.md) | [PDF/A-2b](PaperBak-v1.fr.pdf) |
| Italiano | [FORMAT.it.md](../../FORMAT.it.md) | [PDF/A-2b](PaperBak-v1.it.pdf) |
| Polski | [FORMAT.pl.md](../../FORMAT.pl.md) | [PDF/A-2b](PaperBak-v1.pl.pdf) |
| Português (Brasil) | [FORMAT.pt-BR.md](../../FORMAT.pt-BR.md) | [PDF/A-2b](PaperBak-v1.pt-BR.pdf) |
| Українська | [FORMAT.uk.md](../../FORMAT.uk.md) | [PDF/A-2b](PaperBak-v1.uk.pdf) |
| 简体中文 | [FORMAT.zh-CN.md](../../FORMAT.zh-CN.md) | [PDF/A-2b](PaperBak-v1.zh-CN.pdf) |

Keep one complete edition with the archive. Each root FORMAT file includes the format tables, diagrams, pseudocode and known answers inline. The PDF/A designation applies to the manuals only. The archive version is still v1.

## Edition 2

[Four recovery experiments](../../RECOVERY-EXPERIMENTS.md) informed the scan guidance in §§8–9 and the handling of unreadable copies in §11. The archive layout, encoding rules and known answers remain unchanged. Existing v1 sheets need no reprinting.

## Earlier implementation checks for edition 1

- A temporary reader used the algorithms in §§8–11 on 600 dpi grayscale Epson L3210 scans. It used Pillow, NumPy, BLAKE3 and Zstandard without loading the Rust core or the Python decoder. The author had seen both implementations. This was an implementation check, not a blind interoperability trial.
- The reader reproduced the original bytes from each set below. The correction counts refer to this particular sampling method. Different counts are normal. The physical scans are local test material.
- Synthetic raster pages built from vectors A, B and C in §§12–13 were decoded by the v1 Rust CLI as the three bytes 61 62 63. This includes an encrypted digital fixture. No encrypted physical print was tested in this exercise.
- The linear systems in §10 corrected 8, 16 and 32 byte errors in the three §12 RS examples. The complete header, mask prefix, stride and physical digest for A matched the existing v1 fixture.

| Input | Expected output | Corrected bytes |
|---|---|---:|
| simple.png | пример.txt, 64 bytes | 0 |
| julia-5dots.png | julia.png, 111175 bytes | 806 |
| p1.png and p3.png only | julia.png, 111175 bytes | 25 and 34 |

For a blind trial, give an independent implementer only one manual, unlabeled scans, public algorithm references and the passphrase for any encrypted sample. Withhold the implementation, the original files and this answer key. Include repeated scans and a missing data page. Require rejection of a wrong passphrase and of an insufficient set for full recovery. Compare the recovered files byte for byte with the originals. These external SHA-256 digests identify the test files only. Archive checks use BLAKE3.

```text
30715f3f52e0e0516789a9da5ec2ae07da9645562aa7788281ae1d65438ad8bb  julia.png
c473e920c6b6d0daf2b313f37759354c27e3f507122c423b3dbd8f0b202325e1  пример.txt
```

## Rebuilding the manuals

The root FORMAT files are the only sources. Russian uses FORMAT.md. English and the eight other translations use FORMAT followed by the language code. Keep all ten editions synchronized. English is the reference for checking the translations. Preserve the existing section numbers, fenced diagrams, table layouts and known answers. A horizontal rule starts a new page. Only the marked repository navigation block is omitted from the printed edition.

Run from the repository root in an isolated Python 3.12 environment with the directory containing DejaVuSans.ttf and DejaVuSans-Bold.ttf. The repository supplies the monospaced and Chinese fonts. For a validated build install the veraPDF CLI (tested with 1.30.4) and a compatible Java runtime.

```sh
python -m pip install reportlab==4.4.10 Pillow==13.0.0 pypdf==6.21.4
python docs/recovery/render.py /path/to/dejavu/fonts --verapdf /path/to/verapdf
```

With no language codes this command builds all editions. Pass codes after the font directory to build a subset, for example `ru en zh-CN`. The renderer compares the header offsets and widths, capacity tables and common code blocks with the English edition. It checks the extracted text against each corresponding source page before replacing any output. With `--verapdf` every PDF must additionally pass the 2b profile. Without that option the result is an unvalidated preview. Inspect page layout and validate before publication.

PaperBak-specific text and vectors are dedicated under CC0 1.0. The rendering script is covered by the project MIT license. Embedded font programs retain their own licenses.
