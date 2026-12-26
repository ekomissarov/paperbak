use eframe::egui::ColorImage;
#[cfg(target_os = "macos")]
unsafe extern "C" {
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

#[cfg(target_os = "macos")]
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

#[cfg(target_os = "linux")]
pub fn raster(pdf: &[u8], page: usize) -> Result<ColorImage> {
    let mut worker = Worker::start(pdf, pdf.len() as u64, true)?;
    let mut rgba = vec![0; 1120 * 1584 * 4];
    worker.read_page(page, &mut rgba)?;
    Ok(ColorImage::from_rgba_unmultiplied([1120, 1584], &rgba))
}

use paperbak_core::{Result, regular};
use std::{
    io::{Read, Write},
    os::unix::{io::OwnedFd, net::UnixStream},
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

// Untrusted documents are parsed out of process. One worker serves the
// current PDF. No raster cache or decoded file is written to disk.
pub struct Worker {
    child: Child,
    stream: UnixStream,
    pub count: usize,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    pub fn open(path: &Path) -> Result<Self> {
        let file = regular(path)?;
        let len = file.metadata()?.len();
        Self::start(file, len, false)
    }
    fn start(input: impl Read, len: u64, preview: bool) -> Result<Self> {
        const MAX: u64 = 128 * 1024 * 1024;
        if len == 0 || len > MAX {
            return Err(tr!(
                "Недопустимый PDF (до 128 МиБ)",
                "Expected PDF up to 128 MiB"
            )
            .into());
        }
        let exe = std::env::current_exe()?;
        #[cfg(target_os = "linux")]
        let installed = exe.ends_with("lib/paperbak/paperbak-gui");
        #[cfg(target_os = "macos")]
        let installed = exe.parent().and_then(Path::file_name) == Some("MacOS".as_ref());
        let helper = if installed {
            exe.with_file_name("paperbak-render")
        } else {
            Path::new(env!("OUT_DIR")).join("paperbak-render")
        };
        let (stream, peer) = UnixStream::pair()?;
        let timeout = Some(Duration::from_secs(20));
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        let child = Command::new(helper)
            .args(preview.then_some("--preview"))
            .env_clear()
            .stdin(Stdio::from(OwnedFd::from(peer.try_clone()?)))
            .stdout(Stdio::from(OwnedFd::from(peer)))
            .stderr(Stdio::null())
            .spawn()?;
        let mut worker = Self {
            child,
            stream,
            count: 0,
        };
        worker.stream.write_all(&(len as u32).to_ne_bytes())?;
        if std::io::copy(&mut input.take(len), &mut worker.stream)? != len {
            return Err("PDF changed while reading".into());
        }
        let mut count = [0];
        worker.stream.read_exact(&mut count).map_err(|_| {
            tr!(
                "Ошибка PDF, пароль или более 255 стр.",
                "Invalid, locked or oversized PDF"
            )
        })?;
        worker.count = count[0] as usize;
        if worker.count == 0 {
            return Err("empty PDF".into());
        }
        Ok(worker)
    }
    pub fn page(&mut self, n: usize) -> Result<image::GrayImage> {
        let mut img = image::GrayImage::new(4960, 7016);
        self.read_page(n, &mut img)?;
        paperbak_core::rectify(&img)
    }
    fn read_page(&mut self, n: usize, pixels: &mut [u8]) -> Result<()> {
        if !(1..=self.count).contains(&n) {
            return Err("invalid PDF page".into());
        }
        self.stream.write_all(&[n as u8])?;
        self.stream.read_exact(pixels).map_err(|_| {
            tr!(
                "Не удалось прочитать страницу PDF",
                "Could not read PDF page"
            )
        })?;
        Ok(())
    }
}
