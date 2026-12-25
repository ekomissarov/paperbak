// Draw an original folded sheet with a square data mark.
use image::{
    Rgba, RgbaImage,
    imageops::{FilterType, resize},
};
fn main() {
    let out = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let mut im = RgbaImage::new(1024, 1024);
    for (x, y, p) in im.enumerate_pixels_mut() {
        let x = x as f64;
        let y = y as f64;
        let d = (((x - 512.).abs() - 235.).max(0.).powi(2)
            + ((y - 512.).abs() - 235.).max(0.).powi(2))
        .sqrt();
        if d > 185. {
            continue;
        }
        let v = (x + y) / 2048.;
        *p = Rgba([
            (28. - 27. * v) as u8,
            (178. - 96. * v) as u8,
            (156. - 65. * v) as u8,
            255,
        ]);
        if ((x - 512.).abs() - 196.)
            .max(0.)
            .hypot(((y - 512.).abs() - 250.).max(0.))
            < 41.
            && x - y < 367.
        {
            *p = Rgba([246, 255, 251, 255]);
            if x > 588. && y < 382. {
                *p = Rgba([159, 222, 207, 255]);
            }
            let i = ((x - 353.) / 68.).floor() as usize;
            let j = ((y - 404.) / 68.).floor() as usize;
            if x >= 353.
                && y >= 404.
                && i < 5
                && j < 5
                && (x - 353.) % 68. < 48.
                && (y - 404.) % 68. < 48.
                && [b"11111", b"10001", b"11111", b"10010", b"10101"][j][i] == b'1'
            {
                *p = Rgba([0, 111, 102, 255]);
            }
        }
    }
    for size in [16, 32, 128, 256, 512] {
        for scale in [1, 2] {
            let n = size * scale;
            let suffix = if scale == 2 { "@2x" } else { "" };
            resize(&im, n, n, FilterType::Lanczos3)
                .save(out.join(format!("icon_{size}x{size}{suffix}.png")))
                .unwrap();
        }
    }
}
