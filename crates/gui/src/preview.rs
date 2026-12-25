use eframe::egui::ColorImage;
unsafe extern "C" {
    fn pdf_pages(data: *const u8, len: usize) -> usize;
    fn render_page(
        data: *const u8,
        len: usize,
        page: usize,
        pixels: *mut u8,
        width: usize,
        height: usize,
        gray: i32,
    ) -> i32;
}

pub fn raster(pdf: &[u8], page: usize) -> paperbak_core::Result<ColorImage> {
    let (w, h) = (1120, 1584);
    let mut pixels = vec![255; w * h * 4];
    // SAFETY: valid read-only PDF and w*h RGBA buffers; C retains neither.
    if unsafe { render_page(pdf.as_ptr(), pdf.len(), page, pixels.as_mut_ptr(), w, h, 0) } == 0 {
        return Err(tr!(
            "Не удалось показать страницу PDF",
            "Unable to display the PDF page"
        )
        .into());
    }
    Ok(ColorImage::from_rgba_unmultiplied([w, h], &pixels))
}

fn read_pdf(path: &std::path::Path) -> paperbak_core::Result<Vec<u8>> {
    use std::io::Read;
    const MAX: u64 = 128 * 1024 * 1024;
    let file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err(tr!("PDF больше 128 МиБ", "PDF exceeds 128 MiB").into());
    }
    Ok(bytes)
}

pub fn count(path: &std::path::Path) -> paperbak_core::Result<usize> {
    let pdf = read_pdf(path)?;
    // SAFETY: the provider borrows the slice only during the call.
    let n = unsafe { pdf_pages(pdf.as_ptr(), pdf.len()) };
    match n {
        0 => Err(tr!("PDF повреждён или закрыт паролем", "Invalid or locked PDF").into()),
        1..=255 => Ok(n),
        _ => Err(tr!("В PDF больше 255 страниц", "PDF exceeds 255 pages").into()),
    }
}

pub fn page_image(path: &std::path::Path, page: usize) -> paperbak_core::Result<image::GrayImage> {
    let pdf = read_pdf(path)?;
    let (w, h) = (4960, 7016);
    let mut img = image::GrayImage::new(w, h);
    // SAFETY: gray mode writes one byte per pixel and retains no borrowed storage.
    if unsafe {
        render_page(
            pdf.as_ptr(),
            pdf.len(),
            page,
            img.as_mut_ptr(),
            w as usize,
            h as usize,
            1,
        )
    } == 0
    {
        return Err(tr!(
            "Не удалось прочитать страницу PDF",
            "Could not read PDF page"
        )
        .into());
    }
    paperbak_core::rectify(&img)
}
