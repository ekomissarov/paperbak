"""Render the repository's FORMAT*.md directly to PDF/A-2b. Run veraPDF -f 2b after rendering.

Python 3.12, ReportLab 4, Pillow and pypdf 6. Supply the DejaVu font directory
followed by optional language codes. Each Markdown horizontal rule starts a new A4 sheet.
"""
import argparse
from io import BytesIO
from pathlib import Path
import re
import subprocess
import tempfile
from xml.sax.saxutils import escape

from PIL import ImageCms
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DecodedStreamObject, DictionaryObject
from pypdf.generic import NameObject as Name, NumberObject, TextStringObject
from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import Paragraph

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[1]
SOURCES = {("ru" if p.name == "FORMAT.md" else p.name[7:-3]): p
           for p in sorted(REPO.glob("FORMAT*.md"))}
W, H = A4
M = 43
WIDTH = W - 2*M
INK, TEAL, GRAY, PALE = map(HexColor, ["#122C3B", "#006B62", "#425866", "#EDF5F4"])


def archival_pdf(buffer, title, lang, destination):
    writer = PdfWriter(clone_from=PdfReader(buffer))
    writer.pdf_header = "%PDF-1.7"
    writer.metadata = None
    catalog = writer.root_object
    catalog[Name("/Lang")] = TextStringObject(lang)
    xmp = f"""<?xpacket begin="\ufeff" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="" xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/"
 xmlns:dc="http://purl.org/dc/elements/1.1/">
<pdfaid:part>2</pdfaid:part><pdfaid:conformance>B</pdfaid:conformance>
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">{escape(title)}</rdf:li></rdf:Alt></dc:title>
<dc:language><rdf:Bag><rdf:li>{lang}</rdf:li></rdf:Bag></dc:language>
<dc:format>application/pdf</dc:format>
</rdf:Description></rdf:RDF></x:xmpmeta>
<?xpacket end="w"?>"""
    meta = DecodedStreamObject()
    meta.set_data(xmp.encode())
    meta.update({Name("/Type"): Name("/Metadata"), Name("/Subtype"): Name("/XML")})
    catalog[Name("/Metadata")] = writer._add_object(meta)
    profile = DecodedStreamObject()
    profile.set_data(ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes())
    profile[Name("/N")] = NumberObject(3)
    intent = DictionaryObject({
        Name("/Type"): Name("/OutputIntent"), Name("/S"): Name("/GTS_PDFA1"),
        Name("/OutputConditionIdentifier"): TextStringObject("sRGB"),
        Name("/DestOutputProfile"): writer._add_object(profile),
    })
    catalog[Name("/OutputIntents")] = ArrayObject([writer._add_object(intent)])
    writer.write(destination)


def label(c, x, y, text, size=9, font="Body", color=INK):
    if re.search(r"[\u3000-\u9fff\uff00-\uffef]", text):
        size = min(size, (W-M-x)/len(text))
        obj = para(text, W-M-x, size, True, color)
        if obj.height > 1.5*size:
            raise ValueError(text)
        obj.drawOn(c, x, y-size*.3)
        return
    if pdfmetrics.stringWidth(text, font, size) > W-M-x+1:
        raise ValueError(text)
    c.setFillColor(color)
    c.setFont(font, size)
    c.drawString(x, y, text)


def fill(c, x, y, width, height, color):
    c.setFillColor(color)
    c.rect(x, y, width, height, stroke=0, fill=1)


def para(text, width, size, bold=False, color=INK):
    style = ParagraphStyle("p", fontName="Bold" if bold else "Body",
                           fontSize=size, leading=size*1.38, textColor=color)
    markup = escape(text.replace("`", ""))
    if re.search(r"[\u3000-\u9fff\uff00-\uffef]", markup):
        style.wordWrap = "CJK"
        markup = re.sub(r"[\u3000-\u9fff\uff00-\uffef]+",
                        r'<font name="CJK">\g<0></font>', markup)
    p = Paragraph(markup, style)
    p.wrap(width, H)
    return p


def content(c, blocks, size):
    y = H-109
    for block in blocks:
        if block.startswith("### "):
            label(c, M, y-14, block[4:], 12, "Bold", TEAL)
            y -= 23
        elif block.startswith("```text"):
            lines = block.splitlines()[1:-1]
            fs = min(10, (WIDTH-22)/max(pdfmetrics.stringWidth(t, "Mono", 1) for t in lines))
            dy = fs*1.29
            height = dy*len(lines)+16
            fill(c, M, y-height, WIDTH, height, PALE)
            fill(c, M, y-height, 2, height, TEAL)
            for i, line in enumerate(lines):
                label(c, M+11, y-7-dy*(i+1)+2, line, fs, "Mono")
            y -= height+10
        elif block.startswith("|"):
            rows = [[s.strip() for s in line.strip("|").split("|")] for line in block.splitlines()]
            weights = {2: [32, 68], 3: [12, 13, 75] if len(rows)>10 else [10, 53, 37],
                       7: [13, 8, 22, 9, 15, 18, 15] if rows[0][0] != "ID"
                       else [8, 11, 24, 20, 15, 12, 10]}[len(rows[0])]
            for i, row in enumerate(rows):
                if i == 1:
                    continue
                cells = [para(t, WIDTH*w/100-10, min(9.3, size*.9), i==0,
                              INK if i else HexColor("#FFFFFF"))
                         for t, w in zip(row, weights, strict=True)]
                y -= max(p.height for p in cells)+6
                fill(c, M, y, WIDTH, max(p.height for p in cells)+6,
                     INK if not i else PALE if i%2==0 else HexColor("#F8FAFA"))
                x = M
                for cell, w in zip(cells, weights):
                    cell.drawOn(c, x+5, y+3)
                    x += WIDTH*w/100
            y -= 9
        else:
            for item in block.split("\n"):
                quote = item.startswith("> ")
                pad = 9 if quote else 0
                p = para(item[2:] if quote else item, WIDTH-2*pad, size, False,
                         TEAL if quote else INK)
                y -= p.height+2*pad
                if quote:
                    fill(c, M, y, WIDTH, p.height+2*pad, PALE)
                p.drawOn(c, M+pad, y+pad)
                y -= 8
    return y


def manuscript(lang):
    raw = SOURCES[lang].read_text(encoding="utf-8")
    # Navigation, download links and repository-only notes do not go on paper.
    data = re.sub(r"<!-- navigation -->.*?<!-- /navigation -->\n\n", "", raw, flags=re.S)
    if len(data.split("\n---\n")) != 14:
        raise ValueError(f"{lang}: expected 14 sections")
    return data


def verify_editions():
    """Check protocol literals separately from translatable explanations."""
    reference = manuscript("en").split("\n---\n")
    for lang in SOURCES:
        pages = manuscript(lang).split("\n---\n")
        for n, (page, expected) in enumerate(zip(pages, reference, strict=True), 1):
            if n > 1 and not page.strip().startswith(f"## {n:02} / "):
                raise ValueError(f"{lang}: section order at {n}")
            blocks = re.findall(r"^```text\n(.*?)^```", page, re.M | re.S)
            for sample in re.findall(r"^```text\n(.*?)^```", expected, re.M | re.S):
                if not any(sample in block for block in blocks):
                    raise ValueError(f"{lang}: different listing in section {n}")
            if n in (3, 4, 6):
                def numbers(text):
                    rows = [line.split("|")[1:-1] for line in text.splitlines()
                            if line.startswith("|")][2:]
                    return [[cell.strip() for cell in (row[:2] if n == 3 else row)]
                            for row in rows]
                if numbers(page) != numbers(expected):
                    raise ValueError(f"{lang}: different table in section {n}")


def render(lang, dest):
    data = manuscript(lang)
    for char in set(data) - {"\n"}:
        font = "CJK" if re.search(r"[\u3000-\u9fff\uff00-\uffef]", char) else "Body"
        if ord(char) not in pdfmetrics.getFont(font).face.charWidths:
            raise ValueError(f"{lang}: glyph {char!r} missing from {font}")
    pages = data.strip().split("\n---\n")
    buf = BytesIO()
    c = Canvas(buf, pagesize=A4, initialFontName="Body", invariant=True)
    for n, page in enumerate(pages, 1):
        # A blank line in a diagram must not terminate its fenced block.
        head, *blocks = re.findall(r"^```text\n.*?^```|^\S.*?(?=\n\n|\Z)",
                                    page.strip(), flags=re.M | re.S)
        title = re.sub(r"^#+ (?:\d+ / )?", "", head)
        c.bookmarkPage(str(n))
        c.addOutlineEntry(head.lstrip("# "), str(n))
        fill(c, M, H-49, 15, 15, TEAL)
        fill(c, M+3, H-46, 9, 9, HexColor("#FFFFFF"))
        fill(c, M+5, H-44, 5, 5, TEAL)
        label(c, M+24, H-45, "PAPERBAK   /   V1     +     "+lang.upper(), 10, "Bold", TEAL)
        label(c, W-M-77, H-45, f"{n:02d}   /   {len(pages):02d}", 10, "Mono", GRAY)
        fill(c, M, H-60, WIDTH, .75, TEAL)
        label(c, M, H-90, title, min(22, WIDTH/pdfmetrics.stringWidth(title,"Bold",1)), "Bold")
        size = 11
        while content(Canvas(BytesIO(), initialFontName="Body"), blocks, size) < 52:
            size -= .25
            if size < 8.5:
                raise ValueError((lang, n, "page overflow"))
        bottom = content(c, blocks, size)
        print(lang, n, size, round(bottom))
        fill(c, M, 47, WIDTH, .5, GRAY)
        footer = data.splitlines()[0][2:].split(" · ")[-1]
        label(c, M, 30, footer, 9, "Body", GRAY)
        label(c, W-M-181, 30, "CC0 1.0    /    PDF/A-2b    /    02", 8, "Mono", GRAY)
        c.showPage()
    c.save()
    archival_pdf(buf, data.splitlines()[0][2:], lang, dest)
    verify_text(dest, pages)


def verify_text(dest, pages):
    """Check every nonempty source line on its corresponding output page."""
    def normalized(text):
        return re.sub(r"[\s`|]", "", text)

    for i, (page, source) in enumerate(zip(PdfReader(dest).pages, pages, strict=True), 1):
        printed = normalized(page.extract_text())
        for line in source.splitlines():
            if line.startswith(("```", "|---")):
                continue
            body = re.sub(r"^(?:#+ (?:[0-9]+ / )?|> )", "", line)
            if normalized(body) not in printed:
                raise ValueError((dest, i, line))


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("fonts", type=Path, help="directory containing DejaVu Sans TTFs")
    cli.add_argument("languages", nargs="*", help="default: all FORMAT editions")
    cli.add_argument("--verapdf", metavar="PATH", help="run veraPDF before publishing")
    args = cli.parse_args()
    languages = args.languages or list(SOURCES)
    if not set(languages) <= SOURCES.keys():
        cli.error("available languages: " + ", ".join(SOURCES))
    for alias, path in {
        "Body": args.fonts / "DejaVuSans.ttf",
        "Bold": args.fonts / "DejaVuSans-Bold.ttf",
        "Mono": REPO / "crates/core/fonts/LiberationMono-Regular.ttf",
        "CJK": REPO / "crates/gui/fonts/NotoSansSC-GB2312.ttf",
    }.items():
        pdfmetrics.registerFont(TTFont(alias, str(path)))
    verify_editions()
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        paths = []
        for lang in dict.fromkeys(languages):
            dest = Path(tmp) / f"PaperBak-v1.{lang}.pdf"
            render(lang, dest)
            paths.append(dest)
        if args.verapdf:
            result = subprocess.run([args.verapdf, "-f", "2b", "--format", "text", *paths],
                                    check=True, text=True, stdout=subprocess.PIPE)
            print(result.stdout, end="")
            passed = {line[5:-3] for line in result.stdout.splitlines()
                      if line.startswith("PASS ") and line.endswith(" 2b")}
            if passed != set(map(str, paths)):
                raise ValueError("veraPDF did not confirm PDF/A-2b for every file")
        for path in paths:
            path.replace(ROOT / path.name)


if __name__ == "__main__":
    main()
