use super::*;
use flate2::{Compression, write::ZlibEncoder};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};

fn ink(page: &mut [u8], x: usize, y: usize, w: usize, h: usize) {
    for j in y..y + h {
        page[j * WIDTH + x..j * WIDTH + x + w].fill(0);
    }
}

fn blank() -> Vec<u8> {
    let mut page = vec![255; WIDTH * HEIGHT];
    for y in [EDGE, HEIGHT - EDGE - CORNER] {
        for x in [EDGE, WIDTH - EDGE - CORNER] {
            for j in 0..CORNER {
                for i in 0..CORNER {
                    if (x == EDGE && y == EDGE) || ring(i * 7 / CORNER, j * 7 / CORNER) {
                        page[(y + j) * WIDTH + x + i] = 0;
                    }
                }
            }
        }
    }
    page
}
pub(super) fn render(id: usize) -> Vec<u8> {
    let mut page = blank();
    // Two six-position strips identify the target, including after rotation.
    for y in [285, HEIGHT - 355] {
        for (i, &code) in IDS.iter().enumerate() {
            let x = 2205 + i * 120;
            ink(&mut page, x, y, 70, 70);
            if code != id {
                for j in y + 7..y + 63 {
                    page[j * WIDTH + x + 7..j * WIDTH + x + 63].fill(255);
                }
            }
        }
    }
    pack(page, grids(id))
}
fn pack(mut page: Vec<u8>, grids: Vec<Grid>) -> Vec<u8> {
    for g in grids {
        for (p, v) in g.cells.iter().enumerate() {
            if v & 1 != 0 {
                ink(
                    &mut page,
                    g.x + p % g.w * g.m,
                    g.y + p / g.w * g.m,
                    g.m,
                    g.m,
                );
            }
        }
    }
    page.as_chunks::<8>()
        .0
        .iter()
        .map(|s| s.iter().fold(0u8, |a, b| (a << 1) | (b >> 7)))
        .collect()
}

pub(crate) fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut buf = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    buf.extend(data);
    buf.extend(b"\nendstream");
    buf
}

pub fn generate(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    let pdf = pdf(TARGETS
        .into_iter()
        .enumerate()
        .map(|(index, id)| -> Result<_> {
            let raster = render(id);
            let label = if id == QUICK {
                "quick".into()
            } else {
                format!("{id}dots")
            };
            let mut png = png::Encoder::new(
                BufWriter::new(File::create(dir.join(format!("{label}.png")))?),
                WIDTH as u32,
                HEIGHT as u32,
            );
            png.set_depth(png::BitDepth::One);
            png.set_pixel_dims(Some(png::PixelDimensions {
                xppu: 23622,
                yppu: 23622,
                unit: png::Unit::Meter,
            }));
            let mut writer = png.write_header()?;
            writer.write_image_data(&raster)?;
            writer.finish()?;
            let mut content = String::new();
            let mut text = |x: f64, y: f64, size: u8, s: &str| {
                content.push_str(&format!("BT /F {size} Tf {x} {y} Td ({s}) Tj ET\n"));
            };
            text(62., 800., 11, "PAPERBAK   /   CALIBRATION");
            text(
                390.,
                800.,
                10,
                &format!(
                    "0{}    /    {}",
                    index + 1,
                    if id == QUICK {
                        "QUICK TEST".into()
                    } else {
                        format!("{id} DOTS    600 DPI")
                    }
                ),
            );
            text(62., 36., 8, "A4    /    PRINT AT 100%");
            text(390., 36., 8, "SCAN    /    600 OR 1200 DPI");
            if id == QUICK {
                for g in grids(QUICK) {
                    text(
                        g.x as f64 * 0.12,
                        845. - g.y as f64 * 0.12,
                        6,
                        &format!("{} DOTS", g.m),
                    );
                }
            }
            Ok((raster, content))
        }))?;
    fs::write(dir.join("calibration.pdf"), pdf)?;
    Ok(())
}

pub(super) fn pdf(pages: impl Iterator<Item = Result<(Vec<u8>, String)>>) -> Result<Vec<u8>> {
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None >> >>".to_vec(),
        Vec::new(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_vec(),
    ];
    let mut kids = Vec::new();
    for item in pages {
        let (raster, labels) = item?;
        let mut zip = ZlibEncoder::new(Vec::new(), Compression::default());
        zip.write_all(&raster)?;
        let page = objects.len() + 1;
        kids.push(format!("{page} 0 R"));
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.27559 841.88976] /Resources << /XObject << /Im {} 0 R >> /Font << /F 3 0 R >> >> /Contents {} 0 R >>",page+1,page+2).into_bytes());
        objects.push(stream("/Type /XObject /Subtype /Image /Width 4960 /Height 7016 /BitsPerComponent 1 /ColorSpace /DeviceGray /Interpolate false /Filter /FlateDecode",&zip.finish()?));
        let content = format!("q 595.2 0 0 841.92 0 0 cm /Im Do Q\n{labels}");
        objects.push(stream("", content.as_bytes()));
    }
    finish(objects, kids)
}
pub(crate) fn finish(mut objects: Vec<Vec<u8>>, kids: Vec<String>) -> Result<Vec<u8>> {
    objects[1] = format!(
        "<< /Type /Pages /Count {} /Kids [{}] >>",
        kids.len(),
        kids.join(" ")
    )
    .into_bytes();
    let mut pdf = b"%PDF-1.4\n%\xFF\xFF\xFF\xFF\n".to_vec();
    let mut offsets = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj", i + 1)?;
        pdf.extend(obj);
        pdf.extend(b"\nendobj\n");
    }
    let start = pdf.len();
    let size = objects.len() + 1;
    writeln!(pdf, "xref\n0 {size}\n0000000000 65535 f ")?;
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ")?;
    }
    writeln!(
        pdf,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF"
    )?;
    Ok(pdf)
}

pub(super) fn archive_page(grid: Grid, header: &[u8], label: &str) -> (Vec<u8>, String) {
    let mut page = blank();
    let mut labels = String::new();
    for y in HEADER_Y {
        for (i, &v) in header.iter().enumerate() {
            for j in 0..8 {
                if v & (128 >> j) != 0 {
                    let x = header_edge(i);
                    let top = header_edge(j);
                    ink(
                        &mut page,
                        HEADER_X + x,
                        y + top,
                        header_edge(i + 1) - x,
                        header_edge(j + 1) - top,
                    );
                }
            }
        }
        let baseline = (HEIGHT - y - 164) as f64 * 0.12;
        labels.push_str(&format!("BT /F 8 Tf 76 {baseline} Td ({label}) Tj ET\n"));
    }
    (pack(page, vec![grid]), labels)
}
