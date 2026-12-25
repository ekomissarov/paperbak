# PaperBak: I printed two pages of a three-page backup and recovered the whole file

The printer only saw pages 1 and 3. I put them through the scanner on my Epson L3210, saved two grayscale PNGs, and asked a program I’d been building to recover a third PNG, called `julia.png`.

Here’s what the program reported when I ran it again on those scans:

```text
page 1/3, corrected 28 bytes, page hash OK
page 3/3, corrected 31 bytes, page hash OK
Recovered data page 2 from parity
File restored
```

I compared the recovered file with the original. All 111,175 bytes matched.

That program is [PaperBak](https://github.com/ekomissarov/paperbak), an open-source Mac app and command-line tool written in Rust. It turns a file into a printable A4 PDF. Each sheet holds a grid of black and white cells encoding the file’s bytes. If you printed the image itself, you’d get a picture to look at. Print the PaperBak archive and you can get back the original PNG, right down to its metadata.

## What would I actually put on paper?

Imagine opening a binder next to a piece of equipment that’s been running for ten years. The maintenance manual is there. The laptop used to configure the equipment is long gone. Somewhere on that laptop was a small configuration file.

That’s the kind of file I’d like to keep in the binder. A technician could scan the sheet, recover the file, and load it into the replacement device without retyping a single setting.

Paper is a poor place to keep a photo library. For a small file that belongs with a physical object, though, it has one useful property. You can put the backup exactly where someone will go looking for it.

## How much fits on a sheet?

At 600 dpi, making each cell just one printer dot wider can change how many pages come out of the printer. Here’s what I measured on full-page calibration scans from the Epson, alongside the capacity of each setting in **Compact** mode with **Medium** error correction.

| Cell width | Archive capacity per A4 data sheet | Most incorrect bytes in any 255-byte block |
|---|---:|---:|
| 4 dots | 183,306 bytes | 26 |
| 5 dots | 117,298 bytes | 7 |
| 6 dots | 81,395 bytes | 2 |

The last column decided the default. Medium error correction can repair up to 16 incorrect bytes in each 255-byte block. At four dots, the worst block exceeded that budget. At five, the worst block still had room for nine more errors.

Six dots gave the cleanest scan, but the sample image crossed a threshold. At five dots it fit on one sheet. At six it needed two data sheets, which triggered an automatic recovery sheet. One extra dot turned a one-page print job into three pages.

These numbers came from one printer and scanner, and the first calibration run came out at about 92% scale. PaperBak includes a calibration tool so you can measure your own setup. I’d start at 100% scale. The app shows the estimated page count as you change settings, before you spend any ink.

## Why pages 1 and 3 were enough

The first two lines of the recovery log describe damage **within** each sheet. Reed–Solomon error correction repaired 28 bytes on one page and 31 on the other. Both totals are higher than 16, which sounds odd until you remember that each page contains many independently protected blocks. The errors were spread across them.

The third line describes a different problem. A whole sheet was missing.

Page 3 held recovery data calculated from both data pages. With page 1 and that recovery data, PaperBak could reconstruct page 2. Any two readable sheets from this set would have worked. You can add more recovery sheets if you expect to lose more pages.

There’s a practical consequence for storage. If you keep all three sheets in the same binder, a torn page is manageable. A flooded binder is another matter. I’d keep an independent digital backup too.

## What if the software disappears?

Compact mode compresses the file with zstd and encrypts it by default. That’s useful for a configuration file containing credentials. It also means you need a compatible decoder and the passphrase. Keep the passphrase separately. There’s no reset button.

For a short note, I wanted a way to read the sheet with a pencil. That became **Simple** mode. It holds 2,016 file bytes per sheet at the default settings and prints the reading instructions alongside the data.

Here’s the first byte of the [Simple example](https://github.com/ekomissarov/paperbak/blob/main/demo/simple.pdf). A filled square represents a black cell.

```text
Cell     □   ■   □   ■   □   □   □   □
Value  128  64  32  16   8   4   2   1
```

Add the values under the two black cells. You get 64 + 16 = 80, the ASCII code for **P**. The next group gives **A**. Keep going and the first line reads `PAPERBAK SIMPLE`.

I also scanned that sheet and recovered the original 64-byte text file automatically. The pencil is a fallback. It’s also a reminder that anyone holding a Simple sheet can read it. There’s no encryption in this mode.

## Try losing a page yourself

You can repeat the missing-page experiment without a printer. Follow the [macOS build instructions](https://github.com/ekomissarov/paperbak#install-on-macos), then open PaperBak.

1. Choose **Restore** and drop in [demo/parity-test.pdf](https://github.com/ekomissarov/paperbak/blob/main/demo/parity-test.pdf). This example is unencrypted.
2. Click **×** next to page 2. This removes it from the recovery list and leaves the PDF untouched.
3. Look for `julia.png` and **111,175 bytes** in the preview. Choose **Compare with original…** and select [demo/julia.png](https://github.com/ekomissarov/paperbak/blob/main/demo/julia.png).

That checks the recovery math. To test the paper, print just pages 1 and 3 on A4 at actual size. Scan each full sheet at 600 dpi in grayscale, keeping all four corner marks visible. Start a fresh recovery using only the two scans and run the comparison again.

The [PaperBak source code](https://github.com/ekomissarov/paperbak) is available under the MIT License. I’ve also released the [v1 format specification and test vectors](https://github.com/ekomissarov/paperbak/blob/main/FORMAT.md) under CC0. The specification is currently in Russian. I want someone who finds a sheet years from now to have enough information to write a new decoder, even if they’ve never used a Mac.

If you try PaperBak on another printer, I’d love to hear which cell size worked for you. Along with the printer model, please include the worst error count from the calibration report (`max_errors`).
