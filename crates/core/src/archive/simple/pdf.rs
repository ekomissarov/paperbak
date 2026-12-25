//! Vector A4 sheet. Coordinates below are millimetres from the top left.
use super::*;
use flate2::{Compression, write::ZlibEncoder};
use std::fmt::Write as _;
use std::io::Write as _;
const FONT: &[u8] = include_bytes!("../../../fonts/LiberationMono-Regular.ttf");
const PT: f64 = 72. / 25.4;
struct Sheet<'a> {
    content: String,
    face: &'a skrifa::charmap::Charmap<'a>,
    cmap: &'a mut BTreeMap<u16, char>,
}
impl Sheet<'_> {
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        writeln!(self.content, "{x:.4} {y:.4} {w:.4} {h:.4} re f").unwrap();
    }
    fn text(&mut self, x: f64, y: f64, size: f64, s: &str) {
        write!(
            self.content,
            "BT /F {:.4} Tf 1 0 0 -1 {x:.3} {y:.3} Tm <",
            size / PT
        )
        .unwrap();
        for c in s.chars() {
            let id = self
                .face
                .map(c)
                .or_else(|| self.face.map('?'))
                .unwrap_or_default()
                .to_u32() as u16;
            self.cmap.insert(id, c);
            write!(self.content, "{id:04X}").unwrap();
        }
        self.content.push_str("> Tj ET\n");
    }
    fn frame(&mut self, h: &Header) {
        let a = &h.archive;
        for y in [EDGE, HEIGHT - EDGE - CORNER] {
            for x in [EDGE, WIDTH - EDGE - CORNER] {
                for j in 0..7 {
                    for i in 0..7 {
                        if (x == EDGE && y == EDGE) || ring(i, j) {
                            let u = CORNER as f64 / 7.;
                            self.rect(
                                (x as f64 + i as f64 * u) * 25.4 / 600.,
                                (y as f64 + j as f64 * u) * 25.4 / 600.,
                                u * 25.4 / 600.,
                                u * 25.4 / 600.,
                            );
                        }
                    }
                }
            }
        }
        let k = 25.4 / 600.;
        let label = format!(
            "PAPERBAK v1   SIMPLE   {}   {}   {:03}/{:03}   {}",
            hex(&a.id),
            if h.index < a.pages { "DATA" } else { "PARITY" },
            h.index + 1,
            a.pages + a.extra,
            if h.index < a.pages {
                "ДАННЫЕ"
            } else {
                "РЕЗЕРВ"
            }
        );
        let bytes = h.bytes();
        for y in HEADER_Y {
            for (i, &v) in bytes.iter().enumerate() {
                for j in 0..8 {
                    if v & (128 >> j) != 0 {
                        self.rect(
                            (HEADER_X + header_edge(i)) as f64 * k,
                            (y + header_edge(j)) as f64 * k,
                            (header_edge(i + 1) - header_edge(i)) as f64 * k,
                            (header_edge(j + 1) - header_edge(j)) as f64 * k,
                        );
                    }
                }
            }
            self.text(43., y as f64 * k + 7., 8., &label);
        }
    }
    fn draw(&mut self, h: &Header, l: Layout, block: &[u8]) {
        self.frame(h);
        let a = &h.archive;
        let title = if h.index < a.pages {
            format!(
                "{}   /   Длина файла · File size   {} B",
                a.simple_name.as_deref().unwrap(),
                a.len
            )
        } else {
            format!(
                "РЕЗЕРВ / PARITY   {}   {} B",
                a.simple_name.as_deref().unwrap(),
                a.len
            )
        };
        self.text(12., 23., 8.5, &title);
        self.text(129., 32.5, 6.5, "01010000 = 64 + 16 = 80");
        self.text(12., 27., 7.5, &format!("BLAKE3  {}", hex(&a.hash)));
        self.rect(187., 24., 3., 3.);
        self.rect(192., 24., 3., 3.);
        self.content.push_str("1 g\n");
        self.rect(192.2, 24.2, 2.6, 2.6);
        self.content.push_str("0 g\n");
        let m = l.m;
        let x = l.x();
        let row_step = m * 1.5;
        let rs = l.y(l.rows);
        let bottom = l.y(l.rows + l.checks);
        let bytes = l.encode(block);
        self.text(
            12.,
            32.5,
            7.,
            if h.index < a.pages {
                "ДАННЫЕ / DATA"
            } else {
                "РЕЗЕРВ / SKIP"
            },
        );
        let columns = format!("{} B  x  {}   /   {:.1} mm", l.cols, l.rows, m);
        self.text(77., 32.5, 7., &columns);
        self.text(x + l.cols as f64 * 9. * m, 32.5, 6., "XOR");
        self.text(
            x,
            rs - 1.2,
            6.5,
            "REED-SOLOMON   /   ПРОПУСТИТЬ ПРИ РУЧНОМ ЧТЕНИИ   /   SKIP",
        );
        for (first, count) in [(0, l.rows), (l.rows, l.checks)] {
            let top = l.y(first);
            let height = count as f64 * row_step;
            for rail in l.rails() {
                self.rect(rail - 0.14, top, 0.28, height);
            }
            // Mark individual bit cells, including runs of eight white bits.
            self.content.push_str("0.78 g\n");
            for col in 0..=l.cols {
                for bit in 0..=8 {
                    let width = if bit == 4 { 0.065 } else { 0.035 };
                    self.rect(
                        x + (col * 9 + bit) as f64 * m - width / 2.,
                        top - 0.25 * m,
                        width,
                        height,
                    );
                }
            }
            self.content.push_str("0.48 g\n");
            for col in 0..=l.cols + 1 {
                let px = x + (9. * col as f64 - 0.5) * m;
                self.rect(px - 0.035, top - 0.3 * m, 0.07, height);
                for r in (0..count).step_by(32).chain([count]) {
                    self.rect(
                        px - 0.12,
                        top + r as f64 * row_step - 0.5 * m,
                        0.24,
                        0.7 * m,
                    );
                }
            }
            for r in 0..=count {
                let w = if r % 8 == 0 || r == count {
                    0.115
                } else {
                    0.035
                };
                self.rect(
                    x - m / 2.,
                    top + r as f64 * row_step - 0.25 * m - w / 2.,
                    l.width() + m,
                    w,
                );
            }
            self.content.push_str("0 g\n");
            self.rect(x + (9. * l.cols as f64 - 0.5) * m - 0.08, top, 0.16, height);
            for r in 0..count {
                let y = top + r as f64 * row_step;
                let [left, right] = l.rails();
                self.rect(left, y + m * 0.32, 1.65, m * 0.36);
                self.rect(right - 1.65, y + m * 0.32, 1.65, m * 0.36);
                self.text(left - 5., y + m, 3.9 * m, &format!("{:03}", r + 1));
                let offset = (r + first) * l.cols;
                let row = &bytes[offset..offset + l.cols];
                let xor = row.iter().fold(0u8, |a, b| a ^ b);
                for (c, &v) in row.iter().chain([&xor]).enumerate() {
                    let start = x + 9. * c as f64 * m;
                    for i in 0..8 {
                        if v & (128 >> i) != 0 {
                            self.rect(start + i as f64 * m + 0.035, y, m - 0.07, m);
                        }
                    }
                }
            }
        }
        self.text(
            12.,
            bottom + 3.1,
            8.,
            "РУЧНОЕ ЧТЕНИЕ    128  64  32  16  8  4  2  1",
        );
        self.text(
            108.,
            bottom + 3.1,
            8.,
            "MANUAL READING    128  64  32  16  8  4  2  1",
        );
        for (i, (ru, en)) in [
            (
                "8 клеток = 1 байт. Чёрная = 1, белая = 0.",
                "8 cells = 1 byte. Black = 1, white = 0.",
            ),
            (
                "Сложите веса чёрных клеток слева направо.",
                "Add black cell weights from left to right.",
            ),
            (
                "Читайте строки сверху вниз, листы по порядку.",
                "Read rows top down and sheets in order.",
            ),
            (
                "Пропустите XOR, блок RS и листы РЕЗЕРВ.",
                "Skip XOR, Reed-Solomon and PARITY sheets.",
            ),
            (
                "Остановитесь на указанной длине файла.",
                "Stop at the stated file size in bytes.",
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = bottom + 6.3 + i as f64 * 2.65;
            self.text(12., y, 7.3, ru);
            self.text(108., y, 7.3, en);
        }
    }
}

fn compressed(data: &[u8], attrs: &str) -> Result<Vec<u8>> {
    let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
    z.write_all(data)?;
    Ok(print::stream(
        &format!("/Filter /FlateDecode {attrs}"),
        &z.finish()?,
    ))
}

pub(in crate::archive) fn document(a: &Archive, data: &[u8], l: Layout) -> Result<Vec<u8>> {
    let font = skrifa::FontRef::new(FONT).map_err(|_| "invalid embedded font")?;
    let face = skrifa::charmap::Charmap::new(&font);
    let mut cmap = BTreeMap::new();
    let mut objects=vec![
 b"<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None >> >>".to_vec(),
 Vec::new(),
 b"<< /Type /Font /Subtype /Type0 /BaseFont /LiberationMono /Encoding /Identity-H /DescendantFonts [4 0 R] /ToUnicode 7 0 R >>".to_vec(),
 b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /LiberationMono /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 5 0 R /DW 600 /CIDToGIDMap /Identity >>".to_vec(),
 b"<< /Type /FontDescriptor /FontName /LiberationMono /Flags 33 /FontBBox [-500 -320 1000 1100] /ItalicAngle 0 /Ascent 833 /Descent -300 /CapHeight 659 /StemV 80 /FontFile2 6 0 R >>".to_vec(),
 compressed(FONT,&format!("/Length1 {}",FONT.len()))?,Vec::new()];
    let mut kids = Vec::new();
    let cap = l.cap();
    for index in 0..a.pages + a.extra {
        let recovery;
        let block = if index < a.pages {
            &data[index * cap..(index + 1) * cap]
        } else {
            recovery = parity::encode(data, cap, index);
            &recovery
        };
        let h = Header {
            archive: a.clone(),
            index,
            hash: short_hash(block),
        };
        let mut sheet = Sheet {
            content: format!("q {PT} 0 0 -{PT} 0 841.88976 cm\n"),
            face: &face,
            cmap: &mut cmap,
        };
        sheet.draw(&h, l, block);
        sheet.content.push_str("Q\n");
        let page = objects.len() + 1;
        kids.push(format!("{page} 0 R"));
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.27559 841.88976] /Resources << /Font << /F 3 0 R >> >> /Contents {} 0 R >>",page+1).into_bytes());
        objects.push(compressed(sheet.content.as_bytes(), "")?);
    }
    let mut mapping = String::from(
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def /CMapName /PB def /CMapType 2 def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n",
    );
    for chunk in cmap.into_iter().collect::<Vec<_>>().chunks(100) {
        writeln!(mapping, "{} beginbfchar", chunk.len())?;
        for &(id, c) in chunk {
            writeln!(
                mapping,
                "<{id:04X}> <{}>",
                hex(&c
                    .encode_utf16(&mut [0; 2])
                    .iter()
                    .flat_map(|u| u.to_be_bytes())
                    .collect::<Vec<_>>())
            )?;
        }
        mapping.push_str("endbfchar\n");
    }
    mapping.push_str("endcmap CMapName currentdict /CMap defineresource pop end end");
    objects[6] = print::stream("", mapping.as_bytes());
    print::finish(objects, kids)
}
