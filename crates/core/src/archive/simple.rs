//! Direct, MSB-first bytes with separate horizontal XOR and vertical RS.
use super::*;
mod pdf;
pub(super) use pdf::document;

#[derive(Clone, Copy)]
pub(super) struct Layout {
    m: f64,
    cols: usize,
    rows: usize,
    checks: usize,
}
impl Layout {
    pub(super) fn new(id: usize) -> Result<Self> {
        let (m, cols, rows, checks) = match id {
            5 => (0.5, 32, 256, 37),
            6 => (0.7, 24, 182, 27),
            7 => (1., 16, 126, 20),
            _ => return Err("simple expects 0.5mm, 0.7mm or 1.0mm".into()),
        };
        Ok(Self {
            m,
            cols,
            rows,
            checks,
        })
    }
    pub(super) fn cap(self) -> usize {
        self.cols * self.rows
    }
    fn words(self) -> usize {
        self.cap().div_ceil(223)
    }
    fn x(self) -> f64 {
        108. - self.width() / 2.
    }
    fn width(self) -> f64 {
        (9 * self.cols + 8) as f64 * self.m
    }
    fn y(self, r: usize) -> f64 {
        35. + r as f64 * 1.5 * self.m + if r >= self.rows { 4. } else { 0. }
    }
    fn rails(self) -> [f64; 2] {
        [self.x() - 2.5, self.x() + self.width() + 2.5]
    }
    fn encode(self, data: &[u8]) -> Vec<u8> {
        let mut bytes = data.to_vec();
        bytes.resize(self.cols * (self.rows + self.checks), 0);
        let rs = Encoder::new(32);
        let b = self.words();
        for c in 0..b {
            let word: Vec<_> = data[c..].iter().step_by(b).copied().collect();
            for (j, &v) in rs.encode(&word).ecc().iter().enumerate() {
                bytes[self.cap() + j * b + c] = v;
            }
        }
        bytes
    }
    fn correct(self, bytes: &[u8]) -> Readout {
        let mut data = bytes[..self.cap()].to_vec();
        let mut suspect = vec![false; self.cap()];
        let mut corrected = 0;
        let rs = Decoder::new(32);
        let b = self.words();
        for c in 0..b {
            let mut word: Vec<_> = data[c..].iter().step_by(b).copied().collect();
            for j in 0..32 {
                word.push(bytes[self.cap() + j * b + c]);
            }
            match rs.correct_err_count(&word, None) {
                Ok((result, count)) => {
                    corrected += count;
                    for (i, &v) in result.data().iter().enumerate() {
                        data[i * b + c] = v;
                    }
                }
                Err(_) => {
                    for pos in (c..self.cap()).step_by(b) {
                        suspect[pos] = true;
                    }
                }
            }
        }
        Readout {
            data,
            suspect,
            corrected,
        }
    }
    pub(super) fn read(self, img: &GrayImage) -> Readout {
        let mut bytes = Vec::new();
        let mut bad_xor = 0;
        let mut shifts = [0.; 2];
        let unit = 600. / 25.4;
        let m = self.m * unit;
        for r in 0..self.rows + self.checks {
            let y = self.y(r) * unit + m / 2.;
            // Follow the two row ticks independently to accommodate paper skew.
            for (k, rail) in self.rails().into_iter().enumerate() {
                let x = (rail + if k == 0 { 0.85 } else { -0.85 }) * unit;
                let center = y + shifts[k];
                let radius = (0.68 * m) as isize;
                let mut sum = 0.;
                let mut weights = 0.;
                for dy in -radius..=radius {
                    let pos = center + dy as f64;
                    let weight = (128. - sample(img, x, pos)).max(0.);
                    weights += weight;
                    sum += weight * (pos - y);
                }
                if weights > 0. {
                    shifts[k] = (sum / weights).clamp(-12., 12.);
                }
            }
            let mut xor = 0;
            for col in 0..=self.cols {
                let mut value = 0;
                for bit in 0..8 {
                    let offset = (9 * col + bit) as f64 + 0.5;
                    let u = offset * self.m / self.width();
                    let cy = y + shifts[0] * (1. - u) + shifts[1] * u;
                    let cx = self.x() * unit + offset * m;
                    let sum = sample(img, cx, cy)
                        + sample(img, cx - m * 0.15, cy)
                        + sample(img, cx + m * 0.15, cy);
                    value = (value << 1) | u8::from(sum < 384.);
                }
                xor ^= value;
                if col < self.cols {
                    bytes.push(value);
                }
            }
            bad_xor += usize::from(xor != 0);
        }
        if bad_xor > 0 {
            eprintln!("{bad_xor} row XOR mismatches before RS");
        }
        self.correct(&bytes)
    }
}
fn sample(img: &GrayImage, x: f64, y: f64) -> f64 {
    img.get_pixel(x as u32, y as u32)[0] as f64
}
pub(super) struct Readout {
    pub data: Vec<u8>,
    pub suspect: Vec<bool>,
    pub corrected: usize,
}

pub(super) fn short_name(name: &str) -> String {
    if name.len() <= 64 {
        return name.to_owned();
    }
    let ext = name
        .rfind('.')
        .map(|i| &name[i..])
        .filter(|s| s.len() < 60)
        .unwrap_or("");
    let mut end = 64 - ext.len();
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{ext}", &name[..end])
}
pub(super) fn partial(
    a: &Archive,
    pages: &parity::Pages,
    damaged: &BTreeMap<usize, Readout>,
    dir: &Path,
) -> Result<()> {
    let cap = Layout::new(a.module)?.cap();
    let mut out = Vec::with_capacity(a.len);
    let mut ranges = Vec::new();
    for i in 0..a.pages {
        let n = cap.min(a.len - out.len());
        if let Some((_, block)) = pages.get(&i) {
            out.extend_from_slice(&block[..n]);
            continue;
        }
        let page = i + 1;
        let start = out.len();
        if let Some(read) = damaged.get(&i) {
            out.extend_from_slice(&read.data[..n]);
            let mut j = 0;
            while j < n {
                if !read.suspect[j] {
                    j += 1;
                    continue;
                }
                let begin = j;
                while j < n && read.suspect[j] {
                    j += 1;
                }
                ranges.push(format!(
                    r#"{{"offset":{},"len":{},"page":{page},"reason":"uncorrectable"}}"#,
                    start + begin,
                    j - begin
                ));
            }
        } else {
            out.resize(start + n, 0);
            ranges.push(format!(
                r#"{{"offset":{start},"len":{n},"page":{page},"reason":"missing_page"}}"#
            ));
        }
    }
    let name = a.simple_name.as_deref().unwrap();
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{name}.partial"));
    let map = dir.join(format!("{name}.partial.json"));
    if path.try_exists()? || map.try_exists()? {
        return Err("partial output already exists".into());
    }
    save(&path, &out)?;
    save(&map, format!("[{}]\n", ranges.join(",\n")).as_bytes())?;
    Err(format!(
        "incomplete recovery: {} and {}",
        path.display(),
        map.display()
    )
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logical_order_and_error_limits() {
        for (id, cap, b) in [(5, 8192, 37), (6, 4368, 20), (7, 2016, 10)] {
            let l = Layout::new(id).unwrap();
            assert_eq!((l.cap(), l.words()), (cap, b));
            let data: Vec<_> = (0..cap).map(|i| (i * 53 + 17) as u8).collect();
            let mut encoded = l.encode(&data);
            assert_eq!(encoded[..cap], data);
            assert_eq!(
                &encoded[cap + b * 32..],
                if id == 6 { &[0; 8][..] } else { &[] }
            );
            for v in &mut encoded[..16 * b] {
                *v ^= 0x55;
            }
            let read = l.correct(&encoded);
            assert_eq!(read.corrected, 16 * b);
            assert_eq!(read.data, data);
            encoded[16 * b] ^= 0x55;
            let read = l.correct(&encoded);
            for i in 0..cap {
                assert_eq!(read.suspect[i], i % b == 0);
                assert_eq!(read.data[i], if i % b == 0 { encoded[i] } else { data[i] });
            }
        }
    }
    #[test]
    fn name_and_header() {
        let name = short_name(&format!("{}.txt", "д".repeat(60)));
        assert!(name.ends_with(".txt") && name.len() <= 64);
        let a = Archive {
            simple_name: Some(name),
            module: 6,
            protection: Protection::parse(0, [0; 46]).unwrap(),
            extra: 0,
            id: [3; 16],
            parity: 32,
            pages: 1,
            len: 0,
            hash: *blake3::hash(&[]).as_bytes(),
        };
        let h = Header {
            archive: a,
            index: 0,
            hash: short_hash(&[0; 4368]),
        };
        let mut raw = h.bytes();
        assert_eq!(Header::parse(&raw[..202]).unwrap(), h);
        for (pos, v) in [(87, 65), (6, 1), (8, 16), (7, 3), (88, b'/')] {
            let old = raw[pos];
            raw[pos] = v;
            assert!(Header::parse(&raw[..202]).is_err());
            raw[pos] = old;
        }
    }
    #[test]
    fn partial_offsets() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "paperbak-{}",
            hex(&getrandom::u64()?.to_be_bytes())
        ));
        let a = Archive {
            simple_name: Some("a".into()),
            module: 7,
            protection: Protection::parse(0, [0; 46])?,
            extra: 0,
            id: [3; 16],
            parity: 32,
            pages: 3,
            len: 4040,
            hash: [0; 32],
        };
        let mut pages = parity::Pages::new();
        pages.insert(0, (0, vec![42; 2016]));
        let mut suspect = vec![false; 2016];
        suspect[4..10].fill(true);
        let damaged = BTreeMap::from([(
            2,
            Readout {
                data: vec![54; 2016],
                suspect,
                corrected: 0,
            },
        )]);
        assert!(partial(&a, &pages, &damaged, &root).is_err());
        assert_eq!(
            fs::read(root.join("a.partial"))?,
            [vec![42; 2016], vec![0; 2016], vec![54; 8]].concat()
        );
        assert_eq!(
            fs::read_to_string(root.join("a.partial.json"))?.trim(),
            r#"[{"offset":2016,"len":2016,"page":2,"reason":"missing_page"},
{"offset":4036,"len":4,"page":3,"reason":"uncorrectable"}]"#
        );
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
