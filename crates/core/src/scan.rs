use super::*;
use image::{DynamicImage, ImageDecoder};
use image::{GrayImage, ImageReader, Luma};
use std::{io::BufReader, path::Path};

type Point = (f64, f64);
fn mix(a: Point, b: Point, t: f64) -> Point {
    (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
}

// Connected components in each corner. The ring's outer border is
// disconnected from its center and contains 24 of the 49 cells.
fn corner(img: &GrayImage, right: bool, bottom: bool, threshold: u8) -> Result<(Point, bool)> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let size = w.min(h) / 5;
    let x0 = if right { w - size } else { 0 };
    let y0 = if bottom { h - size } else { 0 };
    let mut mask = vec![false; size * size];
    for y in 1..size - 1 {
        for x in 1..size - 1 {
            mask[y * size + x] = img.as_raw()[(y + y0) * w + x + x0] < threshold;
        }
    }
    let expected = CORNER as f64 * w.min(h) as f64 / WIDTH as f64;
    let mut stack = Vec::new();
    let mut best = None;
    let mut score = 1.;
    for p in 0..mask.len() {
        if !mask[p] {
            continue;
        }
        stack.push(p);
        mask[p] = false;
        let (mut l, mut r, mut t, mut b, mut n) = (size, 0, size, 0, 0);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % size, i / size);
            l = l.min(x);
            r = r.max(x);
            t = t.min(y);
            b = b.max(y);
            n += 1;
            for j in [i - 1, i + 1, i - size, i + size] {
                if mask[j] {
                    mask[j] = false;
                    stack.push(j);
                }
            }
        }
        let (dx, dy) = ((r - l + 1) as f64, (b - t + 1) as f64);
        let area = n as f64 / (dx * dy);
        let err = (dx / expected - 1.).abs() + (dy / expected - 1.).abs();
        if l > 1
            && t > 1
            && r < size - 2
            && b < size - 2
            && err < 0.45
            && err < score
            && area > 0.32
        {
            best = Some((
                (
                    (l + r + 1) as f64 / 2. + x0 as f64,
                    (t + b + 1) as f64 / 2. + y0 as f64,
                ),
                area > 0.73,
            ));
            score = err;
        }
    }
    best.ok_or("missing corner mark; scan the entire A4 sheet".into())
}

fn sample(img: &GrayImage, x: f64, y: f64) -> f64 {
    let x = (x - 0.5).clamp(0., (img.width() - 2) as f64);
    let y = (y - 0.5).clamp(0., (img.height() - 2) as f64);
    let w = img.width() as usize;
    let p = y as usize * w + x as usize;
    let a = img.as_raw();
    let line = |i: usize| a[i] as f64 + x.fract() * (a[i + 1] as f64 - a[i] as f64);
    let top = line(p);
    top + y.fract() * (line(p + w) - top)
}

pub fn rectify(img: &GrayImage) -> Result<GrayImage> {
    if img.width().min(img.height()) < 2400 || img.len() > 200_000_000 {
        return Err("invalid scan dimensions".into());
    }
    let mut levels = [0usize; 256];
    for &v in img.as_raw().iter().step_by(97) {
        levels[v as usize] += 1;
    }
    let percentile = |target: usize| {
        let mut total = 0;
        levels
            .iter()
            .position(|n| {
                total += n;
                total > target
            })
            .unwrap_or(255)
    };
    // Sparse simple pages may have less than 10% ink.
    let black = percentile(img.len() / 970);
    let black = if black > 160 {
        percentile(img.len() / 9700)
    } else {
        black
    };
    let white = percentile(img.len() * 9 / 970);
    if white < black + 40 {
        return Err("insufficient contrast".into());
    }
    let threshold = ((black + white) / 2) as u8;
    let mut points = Vec::new();
    let mut top = None;
    for (r, b) in [(false, false), (true, false), (true, true), (false, true)] {
        let (p, solid) = corner(img, r, b, threshold)?;
        if solid && top.replace(points.len()).is_some() {
            return Err("ambiguous orientation".into());
        }
        points.push(p);
    }
    points.rotate_left(top.ok_or("missing solid corner")?);
    let mut aligned = GrayImage::new(WIDTH as u32, HEIGHT as u32);
    for (y, row) in aligned
        .as_mut()
        .as_chunks_mut::<WIDTH>()
        .0
        .iter_mut()
        .enumerate()
    {
        let v = (y as f64 + 0.5 - CENTER) / (HEIGHT as f64 - 2. * CENTER);
        let left = mix(points[0], points[3], v);
        let right = mix(points[1], points[2], v);
        for (x, pixel) in row.iter_mut().enumerate() {
            let u = (x as f64 + 0.5 - CENTER) / (WIDTH as f64 - 2. * CENTER);
            let (sx, sy) = mix(left, right, u);
            *pixel = ((sample(img, sx, sy) - black as f64) * 255. / (white - black) as f64).round()
                as u8;
        }
    }
    Ok(aligned)
}
fn align(img: &GrayImage) -> Result<(GrayImage, usize)> {
    let aligned = rectify(img)?;
    let mut ids = Vec::new();
    for y in [320, HEIGHT - 320] {
        let active: Vec<_> = IDS
            .iter()
            .enumerate()
            .filter(|(i, _)| aligned.as_raw()[y * WIDTH + 2240 + i * 120] < 128)
            .collect();
        if let [(_, id)] = active[..] {
            ids.push(*id);
        }
    }
    let id = *ids.first().ok_or("unknown calibration sheet")?;
    if ids.iter().any(|&v| v != id) {
        return Err("conflicting target identifiers".into());
    }
    Ok((aligned, id))
}

// Search only the sync template, never the known payload. Average tied
// positions to avoid bias on sharp, binary scans.
fn locate(img: &GrayImage, x: f64, y: f64, m: usize) -> Option<Point> {
    let radius = (2 * m as i32).max(9);
    let mut best = 0.;
    let mut peaks = Vec::new();
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let mut score = 0.;
            for j in 0..7 {
                for i in 0..7 {
                    let v = sample(
                        img,
                        x + dx as f64 + (i as f64 - 3.) * m as f64,
                        y + dy as f64 + (j as f64 - 3.) * m as f64,
                    );
                    score += if ring(i, j) { -v / 33. } else { v / 16. };
                }
            }
            if score > best + 0.01 {
                peaks.clear();
                best = score;
            }
            if (score - best).abs() < 0.01 {
                peaks.push((dx as f64, dy as f64));
            }
        }
    }
    if best < 70. {
        return None;
    }
    let sum = peaks.iter().fold((0., 0.), |p, q| (p.0 + q.0, p.1 + q.1));
    Some((sum.0 / peaks.len() as f64, sum.1 / peaks.len() as f64))
}
fn interval(axis: &[usize], i: usize) -> (usize, f64) {
    let a = axis
        .partition_point(|&p| p + 3 <= i)
        .saturating_sub(1)
        .min(axis.len() - 2);
    (
        a,
        ((i as f64 - axis[a] as f64 - 3.) / (axis[a + 1] - axis[a]) as f64).clamp(0., 1.),
    )
}

#[derive(Default)]
struct Stats {
    found: usize,
    marks: usize,
    bits: usize,
    bytes: usize,
    words: usize,
    max: usize,
    failed: usize,
    over_high: usize,
}
impl Stats {
    fn record(&mut self, errors: &[bool]) {
        let n = errors.len();
        let s = stride(n);
        for c in 0..n / 255 {
            let count = (c * 255..(c + 1) * 255)
                .filter(|i| errors[i * s % n])
                .count();
            self.bytes += count;
            self.words += 1;
            self.max = self.max.max(count);
            self.over_high += usize::from(count > 32);
            if count > 16 {
                self.failed += 1;
            }
        }
    }
    fn json(&self, m: usize) -> String {
        let bytes = self.words * 255;
        format!(
            r#"  {{"module_dots":{m},"markers_found":{},"markers_total":{},"bit_errors":{},"bit_error_rate":{:.10},"byte_errors":{},"byte_error_rate":{:.10},"codewords":{},"mean_errors":{:.5},"max_errors":{},"over_limit":{},"margin":{},"over_limit_high":{}}}"#,
            self.found,
            self.marks,
            self.bits,
            self.bits as f64 / (bytes * 8) as f64,
            self.bytes,
            self.bytes as f64 / bytes as f64,
            self.words,
            self.bytes as f64 / self.words as f64,
            self.max,
            self.failed,
            16 - self.max as i32,
            self.over_high
        )
    }
}

// Measure the phase of the periodic cell boundaries from image gradients.
// Follow each strip continuously, using sync marks to resolve whole-cell shifts.
fn track(img: &GrayImage, g: &Grid, offsets: &[Option<Point>], vertical: bool) -> Vec<Vec<f64>> {
    let (along, across, n, width) = if vertical {
        (&g.ys, &g.xs, g.h, g.w)
    } else {
        (&g.xs, &g.ys, g.w, g.h)
    };
    let m = g.m;
    let period = m as f64;
    let omega = std::f64::consts::TAU / period;
    // Keep enough edge samples even for the smallest printed cells.
    let span = (176 / m).max(32);
    let radius = (24 / m).max(4);
    let step = if vertical { WIDTH } else { 1 };
    let base = g.y * WIDTH + g.x;
    let src = img.as_raw();
    let mut paths: Vec<_> = across
        .iter()
        .enumerate()
        .map(|(k, &a)| {
            let mut sums = vec![(0., 0.); n + 1];
            let center = a + 3;
            for i in 0..n {
                let mut sum = sums[i];
                for r in 0..m {
                    let mut energy = 0.;
                    for t in center.saturating_sub(span) * m..(center + span + 1).min(width) * m {
                        let p = base + (i * m + r) * step + t * (if vertical { 1 } else { WIDTH });
                        let diff = src[p] as f64 - src[p - step] as f64;
                        energy += diff * diff;
                    }
                    let (sin, cos) = (r as f64 * omega).sin_cos();
                    sum.0 += energy * cos;
                    sum.1 += energy * sin;
                }
                sums[i + 1] = sum;
            }
            let mut last = 0.;
            let mut path: Vec<f64> = (0..n)
                .map(|i| {
                    let a = sums[i.saturating_sub(radius)];
                    let b = sums[(i + radius + 1).min(n)];
                    let phase = (b.1 - a.1).atan2(b.0 - a.0) / omega;
                    last = phase + period * ((last - phase) / period).round();
                    last
                })
                .collect();
            let mut anchors = Vec::new();
            for (j, &p) in along.iter().enumerate() {
                let idx = if vertical {
                    j * g.xs.len() + k
                } else {
                    k * g.xs.len() + j
                };
                if let Some((dx, dy)) = offsets[idx] {
                    anchors.push((if vertical { dy } else { dx }) - path[p + 3]);
                }
            }
            anchors.sort_by(f64::total_cmp);
            if let Some(&mid) = anchors.get(anchors.len() / 2) {
                let correction = (mid / period).round() * period;
                for v in &mut path {
                    *v += correction;
                }
            }
            if anchors.is_empty() { Vec::new() } else { path }
        })
        .collect();
    // Unanchored phase has an unknown whole-cell offset. Borrow only from
    // originally anchored strips, never propagate a replacement recursively.
    let valid: Vec<_> = (0..paths.len()).filter(|&k| !paths[k].is_empty()).collect();
    for k in 0..paths.len() {
        if paths[k].is_empty() {
            paths[k] = valid
                .iter()
                .min_by_key(|&&i| across[i].abs_diff(across[k]))
                .map_or_else(|| vec![0.; n], |&i| paths[i].clone());
        }
    }
    paths
}

// Masked payloads have roughly equal populations. Find a low-density
// brightness interval between the two classes, without consulting the reference.
fn valley(levels: impl Iterator<Item = u8>) -> u8 {
    let mut cdf = [0usize; 257];
    for v in levels {
        cdf[v as usize + 1] += 1;
    }
    for i in 1..=256 {
        cdf[i] += cdf[i - 1];
    }
    let total = cdf[256];
    let mut best = usize::MAX;
    let mut candidates = Vec::new();
    for t in 6..251 {
        if cdf[t] * 3 < total || cdf[t] * 3 > 2 * total {
            continue;
        }
        let count = cdf[t + 6] - cdf[t - 6];
        if count < best {
            best = count;
            candidates.clear();
        }
        if count == best {
            candidates.push(t as u8);
        }
    }
    // Prefer the widest continuous valley. Earlier runs win equal widths.
    let mut widest: &[u8] = &[];
    for run in candidates.chunk_by(|a, b| *b == *a + 1) {
        if run.len() > widest.len() {
            widest = run;
        }
    }
    widest.get(widest.len() / 2).copied().unwrap_or(128)
}

fn read_grid(
    img: &GrayImage,
    g: &Grid,
    mut mark: impl FnMut(f64, f64, Option<Point>),
    mut bit_read: impl FnMut(usize, usize, usize, u8, bool),
) {
    let mut offsets = Vec::new();

    let m = g.m as f64;
    for &b in &g.ys {
        for &a in &g.xs {
            let x = g.x as f64 + (a as f64 + 3.5) * m;
            let y = g.y as f64 + (b as f64 + 3.5) * m;
            let pos = locate(img, x, y, g.m);
            mark(x, y, pos);
            offsets.push(pos);
        }
    }
    let rows = track(img, g, &offsets, true);
    let columns = track(img, g, &offsets, false);
    let mut levels = Vec::with_capacity(g.cells.len());
    let horiz: Vec<_> = (0..g.w).map(|x| interval(&g.xs, x)).collect();
    for (y, cells) in g.cells.chunks_exact(g.w).enumerate() {
        let (j, v) = interval(&g.ys, y);
        for (x, &(i, u)) in horiz.iter().enumerate() {
            let value = cells[x];
            if value >= 2 || levels.len() >= g.words * 2040 {
                continue;
            }
            let dy = rows[i][y] * (1. - u) + rows[i + 1][y] * u;
            let dx = columns[j][x] * (1. - v) + columns[j + 1][x] * v;
            let px = g.x + x * g.m;
            let py = g.y + y * g.m;
            let cx = px as f64 + m / 2. + dx;
            let cy = py as f64 + m / 2. + dy;
            let q = m * 0.18;
            let center = (sample(img, cx, cy) * 2.
                + sample(img, cx - q, cy)
                + sample(img, cx + q, cy)
                + sample(img, cx, cy - q)
                + sample(img, cx, cy + q))
                / 6.;
            let z = m * 0.85;
            let adj = (sample(img, cx - z, cy)
                + sample(img, cx + z, cy)
                + sample(img, cx, cy - z)
                + sample(img, cx, cy + z))
                / 4.;
            let level = (center - 0.42 * (adj - 100.)).clamp(0., 255.);
            levels.push((level as u8, px, py, value));
        }
    }
    let threshold = valley(levels.iter().map(|v| v.0));
    for (bit, (level, px, py, value)) in levels.into_iter().enumerate() {
        bit_read(bit, px, py, value, level < threshold);
    }
}

pub(super) fn extract(img: &GrayImage, g: &Grid) -> Vec<u8> {
    let mut data = vec![0u8; g.words * 255];
    read_grid(
        img,
        g,
        |_, _, _| {},
        |i, _, _, _, black| {
            if black {
                data[i / 8] |= 128 >> (i % 8);
            }
        },
    );
    data
}
fn measure(
    img: &GrayImage,
    g: &Grid,
    marks: &mut GrayImage,
    map: &mut GrayImage,
    stats: &mut Stats,
) {
    let mut errors = vec![false; g.words * 255];
    read_grid(
        img,
        g,
        |x, y, pos| {
            stats.marks += 1;
            stats.found += usize::from(pos.is_some());
            let delta = pos.unwrap_or_default();

            let cx = ((x + delta.0) / 4.) as i32;
            let cy = ((y + delta.1) / 4.) as i32;
            for j in -4i32..=4 {
                for i in -4i32..=4 {
                    let dark = if pos.is_some() {
                        i == 0 || j == 0
                    } else {
                        i.abs() == j.abs()
                    };
                    marks.put_pixel(
                        (cx + i) as u32,
                        (cy + j) as u32,
                        Luma([if dark { 0 } else { 255 }]),
                    );
                }
            }
        },
        |bit, px, py, value, read| {
            if read != (value == 1) {
                stats.bits += 1;
                errors[bit / 8] = true;
                for j in 0..g.m {
                    let start = (py + j) * WIDTH + px;
                    map.as_mut()[start..start + g.m].fill(0);
                }
            }
        },
    );
    stats.record(&errors);
}
fn load(path: &Path) -> Result<GrayImage> {
    let mut reader = ImageReader::new(BufReader::new(regular(path)?)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(1024 * 1024 * 1024);
    reader.limits(limits.clone());
    let decoder = reader.into_decoder()?;
    let dims = decoder.dimensions();
    if dims.0.min(dims.1) < 2400
        || u64::from(dims.0) * u64::from(dims.1) > 200_000_000
        || decoder.total_bytes() > limits.max_alloc.unwrap()
    {
        return Err("expected a full scan up to 200 MP".into());
    }
    let img = DynamicImage::from_decoder(decoder)?.into_luma8();
    if img.dimensions() != dims {
        return Err("image dimensions changed".into());
    }
    Ok(img)
}
pub(super) fn load_page(path: &Path) -> Result<GrayImage> {
    rectify(&load(path)?)
}
pub fn analyze(path: &Path, out: &Path) -> Result<()> {
    calibration(path, out).map(|_| ())
}
pub struct Measurement {
    pub module: usize,
    pub max: usize,
    pub failed: usize,
    pub rate: f64,
    pub found: usize,
    pub marks: usize,
}
pub fn calibration(path: &Path, out: &Path) -> Result<Vec<Measurement>> {
    let img = load(path)?;
    let (w, h) = img.dimensions();
    let (aligned, id) = align(&img)?;
    drop(img);
    let mut marks = image::imageops::thumbnail(&aligned, 1240, 1754);
    let mut map = GrayImage::from_pixel(WIDTH as u32, HEIGHT as u32, Luma([255]));
    let mut stats = std::collections::BTreeMap::new();
    for g in grids(id) {
        measure(
            &aligned,
            &g,
            &mut marks,
            &mut map,
            stats.entry(g.m).or_default(),
        );
    }
    let rows = stats
        .iter()
        .map(|(&m, s)| s.json(m))
        .collect::<Vec<_>>()
        .join(",\n");
    let report = format!(
        "{{\"target\":\"{}\",\"width\":{w},\"height\":{h},\"ecc\":\"medium\",\"results\":[\n{rows}\n]}}\n",
        if matches!(id, QUICK | LEGACY_QUICK) {
            "quick"
        } else {
            "full"
        }
    );
    private_dir(out)?;
    for (name, img) in [
        ("aligned.png", &aligned),
        ("markers.png", &marks),
        ("errors.png", &map),
    ] {
        storage::publish(&out.join(name), |file| {
            Ok(img.write_to(file, image::ImageFormat::Png)?)
        })?;
    }
    storage::save(&out.join("report.json"), report.as_bytes())?;
    print!("{report}");
    Ok(stats
        .into_iter()
        .map(|(module, s)| Measurement {
            module,
            max: s.max,
            failed: s.failed,
            rate: s.bytes as f64 / (255 * s.words) as f64,
            found: s.found,
            marks: s.marks,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_strip_uses_nearest_original_anchor() {
        let g = grids(5).pop().unwrap();
        let img = GrayImage::new(WIDTH as u32, HEIGHT as u32);
        let mut offsets = vec![None; g.xs.len() * g.ys.len()];
        offsets[0] = Some((0., 5.));
        offsets[4] = Some((0., -5.));
        let paths = track(&img, &g, &offsets, true);
        // A tie chooses the first strip. Replacements must not become anchors.
        assert_eq!(paths[2], vec![5.; g.h]);
        assert_eq!(paths[3], vec![-5.; g.h]);
    }

    #[test]
    fn threshold_plateaus() {
        assert_eq!(valley([0, 255].into_iter()), 128);
        assert_eq!(valley([0, 0, 0].into_iter()), 128);
        // An isolated gray sample splits the valley into two unequal runs.
        assert_eq!(valley([0, 0, 60, 255, 255].into_iter()), 158);
        assert_eq!(valley([0, 0, 127, 128, 255, 255].into_iter()), 64);
    }

    #[test]
    fn correction_budget_after_permutation() {
        let mut errors = vec![false; 255 * 3];
        let s = stride(errors.len());
        for (word, count) in [16, 17, 0].into_iter().enumerate() {
            for i in 0..count {
                let pos = (word * 255 + i) * s % errors.len();
                errors[pos] = true;
            }
        }
        let mut stats = Stats::default();
        stats.record(&errors);
        assert_eq!((stats.bytes, stats.max, stats.failed), (33, 17, 1));
    }

    #[test]
    fn rotated_skewed_scan_with_known_damage() {
        let mut packed = crate::print::render(4);
        // First data byte starts immediately after the upper-left sync mark.
        for bit in [0, 1, 9] {
            for y in 472..476 {
                for x in 236 + (7 + bit) * 4..236 + (8 + bit) * 4 {
                    packed[(y * WIDTH + x) / 8] ^= 128 >> (x % 8);
                }
            }
        }
        let src = GrayImage::from_fn(WIDTH as u32, HEIGHT as u32, |x, y| {
            let p = y as usize * WIDTH + x as usize;
            Luma([if packed[p / 8] & (128 >> (p % 8)) == 0 {
                0
            } else {
                255
            }])
        });
        // Quarter turn plus shear, unequal scales and reduced contrast.
        let scan = GrayImage::from_fn(HEIGHT as u32, WIDTH as u32, |x, y| {
            let v = HEIGHT as f64 - x as f64 - 0.5;
            let u = y as f64 + 0.5;
            let b = sample(&src, u * 0.997 + v * 0.006, v * 1.003 - u * 0.004);
            Luma([(32. + b * 0.76) as u8])
        });
        let scan = image::imageops::fast_blur(&scan, 0.85);
        let (aligned, id) = align(&scan).unwrap();
        assert_eq!(id, 4);
        let mut marks = GrayImage::new(1240, 1754);
        let mut map = GrayImage::new(WIDTH as u32, HEIGHT as u32);
        let mut stats = Stats::default();
        measure(&aligned, &grids(id)[0], &mut marks, &mut map, &mut stats);
        assert_eq!((stats.found, stats.bits, stats.bytes), (475, 3, 2));
    }
}
