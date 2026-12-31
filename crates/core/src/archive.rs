//! Version 1, protected layout, legacy and compressed profiles.
mod simple;
use super::*;
use crate::storage::save;
use image::GrayImage;
use protection::Protection;
use reed_solomon::{Decoder, Encoder};
#[cfg(test)]
use std::fs;
use std::{
    collections::BTreeMap,
    io::Read,
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Archive {
    simple_name: Option<String>,
    protection: Protection,
    extra: usize,
    id: [u8; 16],
    module: usize,
    parity: usize,
    pages: usize,
    len: usize,
    hash: [u8; 32],
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Header {
    archive: Archive,
    index: usize,
    hash: [u8; 16],
}

fn grid(m: usize) -> Grid {
    grids(m).pop().unwrap()
}
fn validate(m: usize, p: usize) -> Result<()> {
    if !(4..=6).contains(&m) || !matches!(p, 16 | 32 | 64) {
        return Err("unsupported module or ECC".into());
    }
    Ok(())
}
fn short_hash(data: &[u8]) -> [u8; 16] {
    blake3::hash(data).as_bytes()[..16].try_into().unwrap()
}
fn hex(id: &[u8]) -> String {
    id.iter().map(|v| format!("{v:02x}")).collect()
}
impl Header {
    fn bytes(&self) -> Vec<u8> {
        let a = &self.archive;
        let mut h = [0u8; 202];
        h[..7].copy_from_slice(b"PBAK\x01\x01\x00");
        h[6] = a.protection.flags;
        h[152..198].copy_from_slice(&a.protection.fields);
        h[29..31].copy_from_slice(&(a.extra as u16).to_be_bytes());
        if let Some(name) = &a.simple_name {
            h[5] = 0;
            h[7] = a.module as u8;
            h[87] = name.len() as u8;
            h[88..88 + name.len()].copy_from_slice(name.as_bytes());
        } else {
            h[7] = a.module as u8 - 2;
        }
        h[8] = a.parity as u8;
        h[9..25].copy_from_slice(&a.id);
        h[25..27].copy_from_slice(&(self.index as u16).to_be_bytes());
        h[27..29].copy_from_slice(&(a.pages as u16).to_be_bytes());
        h[31..39].copy_from_slice(&(a.len as u64).to_be_bytes());
        h[39..71].copy_from_slice(&a.hash);
        h[71..87].copy_from_slice(&self.hash);
        let crc = crc32fast::hash(&h[..198]);
        h[198..].copy_from_slice(&crc.to_be_bytes());
        Encoder::new(32).encode(&h).to_vec()
    }
    fn parse(h: &[u8]) -> Result<Self> {
        if h.len() != 202 || &h[..5] != b"PBAK\x01" || h[5] > 1 {
            return Err("unsupported version, flags or reserved fields".into());
        }
        let protection = Protection::parse(h[6], h[152..198].try_into()?)?;
        let extra = u16::from_be_bytes(h[29..31].try_into()?) as usize;
        let parity = h[8] as usize;
        let (simple_name, module, cap, min_len) = if h[5] == 0 {
            let n = h[87] as usize;
            if protection.flags != 0
                || parity != 32
                || n > 64
                || h[88 + n..152].iter().any(|&v| v != 0)
            {
                return Err("invalid simple header".into());
            }
            let name = std::str::from_utf8(&h[88..88 + n])?;
            check_name(name)?;
            let module = h[7] as usize;
            (
                Some(name.to_owned()),
                module,
                simple::Layout::new(module)?.cap(),
                0,
            )
        } else {
            if h[87..152].iter().any(|&v| v != 0) {
                return Err("invalid protected name fields".into());
            }
            let module = h[7] as usize + 2;
            validate(module, parity)?;
            let min = match protection.flags {
                0 => 43,
                1 => 1,
                _ => 17,
            };
            (None, module, grid(module).words * (255 - parity), min)
        };
        let pages = u16::from_be_bytes(h[27..29].try_into()?) as usize;
        let index = u16::from_be_bytes(h[25..27].try_into()?) as usize;
        let len = usize::try_from(u64::from_be_bytes(h[31..39].try_into()?))?;
        if pages == 0
            || pages + extra > 255
            || index >= pages + extra
            || len < min_len
            || len.div_ceil(cap).max(1) != pages
        {
            return Err("invalid page count or payload length".into());
        }
        Ok(Self {
            archive: Archive {
                simple_name,
                protection,
                extra,
                id: h[9..25].try_into()?,
                module,
                parity,
                pages,
                len,
                hash: h[39..71].try_into()?,
            },
            index,
            hash: h[71..87].try_into()?,
        })
    }
    fn mask(&self, n: usize) -> Vec<u8> {
        let mut out = vec![0; n];
        blake3::Hasher::new()
            .update(&self.archive.id)
            .update(&(self.index as u16).to_be_bytes())
            .finalize_xof()
            .fill(&mut out);
        out
    }
    fn physical(&self, g: &Grid, block: &[u8]) -> Vec<u8> {
        let n = g.words * 255;
        let s = stride(n);
        let mut data = self.mask(g.cells.len().div_ceil(8));
        let parity = self.archive.parity;
        let encoder = Encoder::new(parity);
        for (c, chunk) in block.chunks_exact(255 - parity).enumerate() {
            for (j, &v) in encoder.encode(chunk).iter().enumerate() {
                data[((c * 255 + j) * s) % n] ^= v;
            }
        }
        data
    }
    fn render(&self, mut g: Grid, block: &[u8]) -> (Vec<u8>, String) {
        let data = self.physical(&g, block);
        for (bit, cell) in g.cells.iter_mut().filter(|v| **v < 2).enumerate() {
            *cell = (data[bit / 8] >> (7 - bit % 8)) & 1;
        }
        let a = &self.archive;
        let label = format!(
            "PAPERBAK v1     /     {}     /     {} {} OF {}     /     {}     /     PRINT 100%",
            hex(&a.id),
            if self.index < a.pages {
                "DATA"
            } else {
                "PARITY"
            },
            self.index + 1,
            a.pages + a.extra,
            a.protection.label()
        );
        print::archive_page(g, &self.bytes(), &label)
    }
    fn recover(&self, data: &[u8]) -> Result<(Vec<u8>, usize)> {
        let (block, count) = self.correct_words(data)?;
        if short_hash(&block) != self.hash {
            return Err("page hash mismatch".into());
        }
        Ok((block, count))
    }
    fn correct_words(&self, data: &[u8]) -> Result<(Vec<u8>, usize)> {
        let n = data.len();
        let s = stride(n);
        let mask = self.mask(n);
        let decoder = Decoder::new(self.archive.parity);
        let mut block = Vec::with_capacity(n);
        let mut corrections = 0;
        for c in 0..n / 255 {
            let mut word = [0; 255];
            for (j, v) in word.iter_mut().enumerate() {
                let k = (c * 255 + j) * s % n;
                *v = data[k] ^ mask[k];
            }
            let (decoded, count) = decoder
                .correct_err_count(&word, None)
                .map_err(|_| format!("uncorrectable word {c}"))?;
            block.extend_from_slice(decoded.data());
            corrections += count;
        }
        Ok((block, corrections))
    }
}

// Search small alignment residuals independently at each end of the sheet.
// Only a corrected header with a matching CRC can supply decoder settings.
fn read_copy(img: &GrayImage, y: usize) -> Option<Vec<u8>> {
    let decoder = Decoder::new(32);
    for dy in [0, -1, 1, -2, 2, -3, 3, -6, 6, -9, 9] {
        for dx in [0, -3, 3, -6, 6] {
            let mut raw = [0; 234];
            for (i, v) in raw.iter_mut().enumerate() {
                let cx = (HEADER_X + (header_edge(i) + header_edge(i + 1)) / 2)
                    .checked_add_signed(dx)?;
                for j in 0..8 {
                    let cy =
                        (y + (header_edge(j) + header_edge(j + 1)) / 2).checked_add_signed(dy)?;
                    let sum: usize = (cy - 2..cy + 3)
                        .flat_map(|r| &img.as_raw()[r * WIDTH + cx - 2..r * WIDTH + cx + 3])
                        .map(|&v| v as usize)
                        .sum();
                    if sum < 25 * 128 {
                        *v |= 128 >> j;
                    }
                }
            }
            if let Ok(corrected) = decoder.correct(&raw, None) {
                let h = corrected.data();
                if h[198..] == crc32fast::hash(&h[..198]).to_be_bytes() {
                    return Some(h.to_vec());
                }
            }
        }
    }
    None
}
fn header(img: &GrayImage) -> Result<Header> {
    read_header(img)?.ok_or("both headers unreadable".into())
}
fn read_header(img: &GrayImage) -> Result<Option<Header>> {
    let copies = HEADER_Y.map(|y| read_copy(img, y));
    match copies {
        [Some(a), Some(b)] if a != b => Err("conflicting headers".into()),
        [Some(h), _] | [_, Some(h)] => Header::parse(&h).map(Some),
        _ => Ok(None),
    }
}
// Old v1 names remain readable. Apply the stricter policy only at export.
fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(c as u32,0xad|0x34f|0x61c|0x115f|0x1160|0x17b4..=0x17b5|
    0x180b..=0x180f|0x200b..=0x200f|0x2028..=0x202e|0x2060..=0x206f|0x2800|0x3164|0xfeff|0xffa0|0xfff9..=0xfffb|0xe0000..=0xe007f)
}
pub fn visible_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if invisible(c) {
            out.push_str(&format!("[U+{:04X}]", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}
pub fn safe_output_name(name: &str) -> bool {
    check_name(name).is_ok()
        && !name.starts_with('.')
        && !name.ends_with('.')
        && name.trim() == name
        && !name.chars().any(invisible)
}
fn output_name(name: &str) -> Result<&str> {
    if !safe_output_name(name) {
        return Err("unsafe output name; choose a visible name with --name".into());
    }
    Ok(name)
}
fn check_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name.len() > 255
        || matches!(name, "." | "..")
        || name.contains(['/', '\\', ':'])
        || name.chars().any(char::is_control)
    {
        return Err("invalid file name".into());
    }
    Ok(())
}
fn container(name: &str, data: &[u8]) -> Result<Vec<u8>> {
    check_name(name)?;
    let mut out = Vec::new();
    out.extend((name.len() as u16).to_be_bytes());
    out.extend(name.as_bytes());
    out.extend((data.len() as u64).to_be_bytes());
    out.extend(blake3::hash(data).as_bytes());
    out.extend(data);
    Ok(out)
}
fn unpack(payload: &[u8]) -> Result<(&str, &[u8])> {
    if payload.len() < 43 {
        return Err("truncated container".into());
    }
    let end = 2 + u16::from_be_bytes(payload[..2].try_into()?) as usize;
    if end + 40 > payload.len() {
        return Err("truncated metadata".into());
    }
    let name = std::str::from_utf8(&payload[2..end])?;
    check_name(name)?;
    let data = &payload[end + 40..];
    if payload[end..end + 8] != (data.len() as u64).to_be_bytes()
        || payload[end + 8..end + 40] != *blake3::hash(data).as_bytes()
    {
        return Err("file length or BLAKE3 mismatch".into());
    }
    Ok((name, data))
}
fn plan(len: usize, cap: usize, requested: Option<u8>) -> Result<(usize, usize)> {
    let d = len.div_ceil(cap).max(1);
    let r = requested.unwrap_or(u8::from(d >= 2)) as usize;
    if d + r > 255 {
        return Err(format!("need {d} data and {r} parity sheets; maximum is 255 total").into());
    }
    Ok((d, r))
}

/// Immutable input snapshot used by both the page estimate and PDF generation.
pub struct Prepared {
    name: String,
    bytes: Zeroizing<Vec<u8>>,
    simple: bool,
    pub original_len: usize,
}

pub struct Document {
    pub bytes: Vec<u8>,
    pub pages: usize,
    pub extra: usize,
    pub payload_len: usize,
    pub id: String,
}
impl Document {
    pub fn write(&self, path: &Path) -> Result<()> {
        save(path, &self.bytes)
    }
}

fn simple_layout(module: usize) -> Result<simple::Layout> {
    simple::Layout::new(module)
}
pub fn sheet_capacity(simple: bool, module: usize, parity: usize) -> Result<usize> {
    if simple {
        if parity != 32 {
            return Err("simple requires medium ECC".into());
        }
        Ok(simple_layout(module)?.cap())
    } else {
        validate(module, parity)?;
        let w = 4488 / module;
        let h = 6070 / module;
        Ok((w * h - 49 * axis(w).len() * axis(h).len()) / 2040 * (255 - parity))
    }
}

impl Prepared {
    pub fn read(input: &Path, simple: bool) -> Result<Self> {
        let name = input
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("expected UTF-8 file name")?;
        check_name(name)?;
        let limit = if simple {
            8192 * 255
        } else {
            protection::MAX_SIZE
        };
        let mut data = Zeroizing::new(Vec::new());
        regular(input)?
            .take(limit as u64 + 1)
            .read_to_end(&mut data)?;
        if data.len() > limit {
            return Err(format!("Файл превышает лимит в {limit} байт").into());
        }
        let original_len = data.len();
        let bytes = if simple {
            data
        } else {
            let plain = Zeroizing::new(container(name, &data)?);
            drop(data);
            Zeroizing::new(zstd::stream::encode_all(plain.as_slice(), 19)?)
        };
        let short = if simple {
            simple::short_name(name)
        } else {
            name.to_owned()
        };
        if short != name {
            eprintln!("Name shortened to {}", visible_name(&short));
        }
        Ok(Self {
            name: short,
            bytes,
            simple,
            original_len,
        })
    }
    pub fn filename(&self) -> &str {
        &self.name
    }
    pub fn size(&self, encrypt: bool) -> usize {
        self.bytes.len() + if encrypt { 16 } else { 0 }
    }
    pub fn estimate(
        &self,
        module: usize,
        parity: usize,
        requested: Option<u8>,
        encrypt: bool,
    ) -> Result<(usize, usize)> {
        if self.simple && encrypt {
            return Err("simple has no encryption".into());
        }
        plan(
            self.size(encrypt),
            sheet_capacity(self.simple, module, parity)?,
            requested,
        )
    }
    pub fn render(
        &self,
        module: usize,
        parity: usize,
        requested: Option<u8>,
        password: Option<Password>,
    ) -> Result<Document> {
        let cap = sheet_capacity(self.simple, module, parity)?;
        let (pages, extra) = self.estimate(module, parity, requested, password.is_some())?;
        let mut payload = self.bytes.clone();
        let protection = if self.simple {
            Protection::parse(0, [0; 46])?
        } else {
            Protection::new(password.is_some())?
        };
        let mut id = [0; 16];
        getrandom::fill(&mut id)?;
        if let Some(password) = password {
            protection.seal(&id, &password, &mut payload)?;
        }
        let a = Archive {
            simple_name: self.simple.then(|| self.name.clone()),
            id,
            module,
            parity,
            pages,
            extra,
            protection,
            len: payload.len(),
            hash: *blake3::hash(&payload).as_bytes(),
        };
        payload.resize(cap * pages, 0);
        let pdf = if self.simple {
            simple::document(&a, &payload, simple_layout(module)?)?
        } else {
            print::pdf((0..pages + extra).map(|index| {
                let recovery;
                let block = if index < pages {
                    &payload[index * cap..(index + 1) * cap]
                } else {
                    recovery = parity::encode(&payload, cap, index);
                    &recovery
                };
                let h = Header {
                    archive: a.clone(),
                    index,
                    hash: short_hash(block),
                };
                Ok(h.render(grid(module), block))
            }))?
        };

        Ok(Document {
            bytes: pdf,
            pages,
            extra,
            payload_len: a.len,
            id: hex(&id),
        })
    }
}
pub fn encode_simple(
    input: &Path,
    output: &Path,
    module: &str,
    requested: Option<u8>,
) -> Result<()> {
    let m = match module {
        "1mm" | "1.0mm" => 7,
        "0.7mm" => 6,
        "0.5mm" => 5,
        _ => return Err("simple expects 1.0mm, 0.7mm or 0.5mm".into()),
    };
    let doc = Prepared::read(input, true)?.render(m, 32, requested, None)?;
    doc.write(output)?;
    println!(
        "SIMPLE, UNENCRYPTED, {} bytes, {} data + {} parity, ID {}",
        doc.payload_len, doc.pages, doc.extra, doc.id
    );
    Ok(())
}
pub fn encode(
    input: &Path,
    output: &Path,
    module: usize,
    parity: usize,
    requested: Option<u8>,
    password: Option<Password>,
) -> Result<()> {
    let label = if password.is_some() {
        "ENCRYPTED"
    } else {
        "UNENCRYPTED"
    };
    let prepared = Prepared::read(input, false)?;
    let doc = prepared.render(module, parity, requested, password)?;
    doc.write(output)?;
    println!(
        "{} bytes -> {} payload bytes, {} data + {} parity, {module} dots, ECC {parity}, {label}, ID {}",
        prepared.original_len, doc.payload_len, doc.pages, doc.extra, doc.id
    );
    Ok(())
}

#[derive(Clone)]
pub struct ScanInfo {
    pub id: String,
    identity: Archive,
    block: Option<Zeroizing<Vec<u8>>>,
    damaged: Option<simple::Readout>,
    pub page: usize,
    pub pages: usize,
    pub extra: usize,
    pub encrypted: bool,
    pub simple: bool,
    pub simple_file: Option<(String, usize)>,
    pub corrected: Option<usize>,
}
impl ScanInfo {
    pub fn same_archive(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
    pub fn memory_kib(&self) -> u32 {
        u32::from_be_bytes(self.identity.protection.fields[40..44].try_into().unwrap())
    }
}
pub fn inspect(path: &Path) -> Result<ScanInfo> {
    inspect_source(&path.to_owned())
}

pub trait PageSource: Eq {
    fn cached(&self) -> Option<&ScanInfo> {
        None
    }
    fn image(&self) -> Result<GrayImage>;
    fn label(&self) -> String;
}
impl PageSource for PathBuf {
    fn image(&self) -> Result<GrayImage> {
        scan::load_page(self)
    }
    fn label(&self) -> String {
        self.display().to_string()
    }
}
pub fn inspect_source(source: &impl PageSource) -> Result<ScanInfo> {
    let img = source.image()?;
    let h = header(&img)?;
    Ok(inspect_image(&img, &h))
}
fn inspect_image(img: &GrayImage, h: &Header) -> ScanInfo {
    let a = &h.archive;
    let simple = a.simple_name.is_some();
    let mut damaged = None;
    let valid = if simple {
        let mut read = simple::Layout::new(a.module)
            .expect("validated layout")
            .read(img);
        if short_hash(&read.data) == h.hash {
            Some((read.data, read.corrected))
        } else {
            if !read.suspect.contains(&true) {
                read.suspect.fill(true);
            }
            damaged = Some(read);
            None
        }
    } else {
        h.recover(&scan::extract(img, &grid(a.module))).ok()
    };
    let corrected = valid.as_ref().map(|(_, n)| *n);
    ScanInfo {
        block: valid.map(|(data, _)| Zeroizing::new(data)),
        damaged,
        identity: a.clone(),
        id: hex(&a.id),
        page: h.index + 1,
        pages: a.pages,
        extra: a.extra,
        encrypted: a.protection.encrypted(),
        simple,
        simple_file: a.simple_name.clone().map(|name| (name, a.len)),
        corrected,
    }
}
pub fn info(path: &Path) -> Result<()> {
    let h = header(&scan::load_page(path)?)?;
    let a = h.archive;
    if let Some(name) = &a.simple_name {
        let name = visible_name(name);
        println!(
            "PaperBak v1 SIMPLE, UNENCRYPTED, {name}, {} bytes, page {}/{} ({} data + {} parity), {}, ID {}, BLAKE3 {}",
            a.len,
            h.index + 1,
            a.pages + a.extra,
            a.pages,
            a.extra,
            ["0.5mm", "0.7mm", "1.0mm"][a.module - 5],
            hex(&a.id),
            hex(&a.hash)
        );
        return Ok(());
    }
    println!(
        "PaperBak v1, {}, zstd {}, ID {}, page {}/{} ({} data + {} parity), {} dots, ECC {}, payload {} bytes, BLAKE3 {}",
        a.protection.label(),
        a.protection.flags & 1 != 0,
        hex(&a.id),
        h.index + 1,
        a.pages + a.extra,
        a.pages,
        a.extra,
        a.module,
        a.parity,
        a.len,
        hex(&a.hash)
    );
    Ok(())
}

fn assemble<S: PageSource>(
    scans: &[S],
    out: Option<(&Path, Option<&str>)>,
    limit: usize,
    hints: &[(usize, S)],
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<Vec<u8>> {
    if scans.is_empty() || scans.len() > 1000 {
        return Err("expected 1..1000 scans".into());
    }
    let mut pages = BTreeMap::new();
    let mut archive = None;
    let mut unidentified = Vec::new();
    let mut damaged: BTreeMap<usize, simple::Readout> = BTreeMap::new();
    for (i, (n, path)) in hints.iter().enumerate() {
        if *n == 0 || !scans.contains(path) || hints[..i].iter().any(|(_, p)| p == path) {
            return Err("invalid or duplicate --page N=SCAN".into());
        }
    }
    for path in scans {
        let fresh;
        let info = if let Some(cached) = path.cached() {
            cached
        } else {
            let img = match path.image() {
                Ok(img) => img,
                Err(e) => {
                    eprintln!("{}: {e}", path.label());
                    continue;
                }
            };
            match read_header(&img) {
                Ok(Some(h)) => fresh = inspect_image(&img, &h),
                Ok(None) => {
                    unidentified.push(path);
                    continue;
                }
                Err(e) => {
                    eprintln!("{}: {e}", path.label());
                    continue;
                }
            }
            &fresh
        };
        if archive.get_or_insert_with(|| info.identity.clone()) != &info.identity {
            return Err("scans belong to different archives".into());
        }
        let index = info
            .page
            .checked_sub(1)
            .filter(|&n| n < info.identity.pages + info.identity.extra)
            .ok_or("invalid page number")?;
        if let Some((num, _)) = hints.iter().find(|(_, p)| p == path)
            && *num != index + 1
        {
            return Err("--page conflicts with valid header".into());
        }
        if let (Some(block), Some(errors)) = (&info.block, info.corrected) {
            eprintln!(
                "page {}/{}, corrected {errors} bytes, page hash OK",
                index + 1,
                info.pages + info.extra
            );
            if pages.get(&index).is_none_or(|&(n, _)| errors < n) {
                pages.insert(index, (errors, block.to_vec()));
            }
        } else {
            if let Some(read) = &info.damaged
                && damaged.get(&index).is_none_or(|r| {
                    r.suspect.iter().filter(|&&x| x).count()
                        > read.suspect.iter().filter(|&&x| x).count()
                })
            {
                damaged.insert(index, read.clone());
            }
            eprintln!("page {} failed verification", index + 1);
        }
    }
    let a = archive.ok_or("no valid archive headers")?;
    // Headerless pages are provisional until the complete payload hash matches.
    if hints.iter().any(|(n, _)| *n > a.pages + a.extra) {
        return Err("--page exceeds page count".into());
    }
    let mut provisional = Vec::new();
    let unknown_count = unidentified.len();
    for path in unidentified {
        if pages.len() >= a.pages {
            break;
        }
        let img = path.image()?;
        if a.simple_name.is_some() {
            let hint = hints.iter().find(|(_, p)| p == path).map(|(n, _)| n - 1);
            let absent: Vec<_> = (0..a.pages + a.extra)
                .filter(|j| !pages.contains_key(j))
                .collect();
            let index = match hint {
                Some(i) => i,
                None if absent.len() == 1 && unknown_count == 1 => absent[0],
                None => {
                    eprintln!("{}: missing header, specify --page N=SCAN", path.label());
                    continue;
                }
            };
            if pages.contains_key(&index) {
                continue;
            }
            let read = simple::Layout::new(a.module)?.read(&img);
            if read.suspect.contains(&true) {
                damaged.insert(index, read);
                continue;
            }
            provisional.push(index);
            pages.insert(index, (read.corrected, read.data));
            continue;
        }
        let raw = scan::extract(&img, &grid(a.module));
        for index in 0..a.pages + a.extra {
            if pages.contains_key(&index) {
                continue;
            }
            let trial = Header {
                archive: a.clone(),
                index,
                hash: [0; 16],
            };
            if let Ok((block, count)) = trial.correct_words(&raw) {
                eprintln!(
                    "{}: inferred page {}, corrected {count} bytes; awaiting payload check",
                    path.label(),
                    index + 1
                );
                pages.insert(index, (count, block));
                break;
            }
        }
    }
    if pages.len() < a.pages
        && a.simple_name.is_some()
        && let Some((dir, rename)) = out
    {
        for i in provisional {
            let (corrected, data) = pages.remove(&i).unwrap();
            damaged.insert(
                i,
                simple::Readout {
                    suspect: vec![true; data.len()],
                    data,
                    corrected,
                },
            );
        }
        let mut a = a.clone();
        a.simple_name =
            Some(output_name(rename.unwrap_or(a.simple_name.as_deref().unwrap()))?.to_owned());
        simple::partial(&a, &pages, &damaged, dir)?;
    }
    let restored = parity::restore(&mut pages, a.pages)?;
    for index in restored {
        eprintln!("Recovered data page {} from parity", index + 1);
    }
    let mut payload = Vec::with_capacity(a.len);
    for (_, block) in pages.into_values().take(a.pages) {
        payload.extend(block)
    }
    if payload[a.len..].iter().any(|&v| v != 0) {
        return Err("invalid padding".into());
    }
    payload.truncate(a.len);
    if blake3::hash(&payload).as_bytes() != &a.hash {
        return Err("payload hash mismatch".into());
    }
    if let Some(name) = a.simple_name {
        return container(&name, &payload);
    }
    a.protection.open_limited(&a.id, payload, prompt, limit)
}
pub fn decode(
    scans: &[PathBuf],
    dir: &Path,
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<()> {
    decode_with_pages(scans, dir, &[], prompt)
}
pub fn decode_with_pages(
    scans: &[PathBuf],
    dir: &Path,
    hints: &[(usize, PathBuf)],
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<()> {
    restore_file(scans, dir, hints, prompt).map(|_| ())
}
pub fn restore_file<S: PageSource>(
    scans: &[S],
    dir: &Path,
    hints: &[(usize, S)],
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<PathBuf> {
    restore_named(scans, dir, hints, None, prompt)
}
pub fn restore_named<S: PageSource>(
    scans: &[S],
    dir: &Path,
    hints: &[(usize, S)],
    rename: Option<&str>,
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<PathBuf> {
    let file = Recovered::new(assemble(
        scans,
        Some((dir, rename)),
        protection::MAX_SIZE,
        hints,
        prompt,
    )?)?;
    file.save_as(dir, rename.unwrap_or(file.filename()))
}

/// A verified file, kept in memory until the user chooses a destination.
pub struct Recovered {
    name: zeroize::Zeroizing<String>,
    payload: zeroize::Zeroizing<Vec<u8>>,
    offset: usize,
}

/// Background preview is limited to 128 MiB and never prompts for passwords.
pub fn preview_file<S: PageSource>(scans: &[S]) -> Result<Recovered> {
    Recovered::new(assemble(scans, None, 128 << 20, &[], || {
        Err("password required".into())
    })?)
}
pub fn recover<S: PageSource>(
    scans: &[S],
    hints: &[(usize, S)],
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<Recovered> {
    Recovered::new(assemble(scans, None, protection::MAX_SIZE, hints, prompt)?)
}

impl Recovered {
    fn new(payload: Vec<u8>) -> Result<Self> {
        let payload = zeroize::Zeroizing::new(payload);
        let (name, data) = unpack(&payload)?;
        Ok(Self {
            name: zeroize::Zeroizing::new(name.to_owned()),
            offset: payload.len() - data.len(),
            payload,
        })
    }
    pub fn filename(&self) -> &str {
        &self.name
    }
    pub fn size(&self) -> usize {
        self.payload.len() - self.offset
    }
    pub fn save_to(&self, dir: &Path) -> Result<PathBuf> {
        self.save_as(dir, self.filename())
    }
    pub fn save_as(&self, dir: &Path, name: &str) -> Result<PathBuf> {
        let name = output_name(name)?;
        let data = &self.payload[self.offset..];
        private_dir(dir)?;
        let path = dir.join(name);
        save(&path, data)?;
        Ok(path)
    }
    pub fn compare(&self, original: &Path) -> Result<()> {
        let data = &self.payload[self.offset..];
        let mut reference = regular(original)?;
        if reference.metadata()?.len() != data.len() as u64 {
            return Err("original differs".into());
        }
        let mut buf = Zeroizing::new([0u8; 65536]);
        for chunk in data.chunks(buf.len()) {
            reference.read_exact(&mut buf[..chunk.len()])?;
            if &buf[..chunk.len()] != chunk {
                return Err("original differs".into());
            }
        }
        if reference.read(&mut buf[..1])? != 0 {
            return Err("original differs".into());
        }
        println!("Byte-for-byte match");
        Ok(())
    }
}
pub fn verify(
    scans: &[PathBuf],
    original: &Path,
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<()> {
    verify_with_pages(scans, original, &[], prompt)
}
pub fn verify_with_pages<S: PageSource>(
    scans: &[S],
    original: &Path,
    hints: &[(usize, S)],
    prompt: impl FnOnce() -> Result<Password>,
) -> Result<()> {
    recover(scans, hints, prompt)?.compare(original)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sheet_limits() {
        assert_eq!(plan(100, 100, None).unwrap(), (1, 0));
        assert_eq!(plan(101, 100, None).unwrap(), (2, 1));
        assert_eq!(plan(101, 100, Some(0)).unwrap(), (2, 0));
        assert!(plan(25500, 100, None).is_err());
        assert_eq!(plan(25500, 100, Some(0)).unwrap(), (255, 0));
        assert!(plan(25600, 100, Some(0)).is_err());
    }
    fn fixture(module: usize, parity: usize) -> (Grid, Header, Vec<u8>) {
        let g = grid(module);
        let mut block = container("a", b"abc").unwrap();
        let archive = Archive {
            simple_name: None,
            protection: Protection::parse(0, [0; 46]).unwrap(),
            extra: 0,
            id: std::array::from_fn(|i| i as u8),
            module,
            parity,
            pages: 1,
            len: block.len(),
            hash: *blake3::hash(&block).as_bytes(),
        };
        block.resize(g.words * (255 - parity), 0);
        let h = Header {
            archive,
            index: 0,
            hash: short_hash(&block),
        };
        (g, h, block)
    }
    #[test]
    fn independent_rs_vectors() {
        // Separate polynomial long division over 0x11d, without library tables.
        for (p, expected) in [
            (16, "3d4a1daccc4a4caa43488e7b4f6559c4"),
            (
                32,
                "41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e",
            ),
            (
                64,
                "8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd015626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9",
            ),
        ] {
            let data: Vec<_> = (0..(255 - p) as u8).collect();
            let mut word = Encoder::new(p).encode(&data);
            assert_eq!(hex(word.ecc()), expected);
            for i in 0..p / 2 {
                word[(i * 37 + 254) % 255] ^= 0xad;
            }
            let (decoded, count) = Decoder::new(p).correct_err_count(&word, None).unwrap();
            assert_eq!(decoded.data(), data);
            assert_eq!(count, p / 2);
        }
    }
    #[test]
    fn vector() {
        let (g, h, block) = fixture(5, 32);
        let raw = h.physical(&g, &block);
        let n = g.words * 255;
        let vector = format!(
            "header {}\nmask {}\nstride {}\nphysical {}",
            hex(&h.bytes()),
            hex(&h.mask(32)),
            stride(n),
            blake3::hash(&raw[..n])
        );
        assert_eq!(vector, include_str!("../vectors/protected-v1.txt").trim());
        let mut encoded = h.bytes();
        for i in 0..16 {
            encoded[i * 14] ^= 255
        }
        let fixed = Decoder::new(32).correct(&encoded, None).unwrap();
        assert_eq!(Header::parse(fixed.data()).unwrap(), h);
        assert_eq!(h.recover(&raw[..n]).unwrap(), (block, 0));
    }
    #[test]
    fn corrupt_and_empty() {
        for bytes in [&[][..], &[0; 512], &[255; 512]] {
            let mut data = container("тест", bytes).unwrap();
            assert_eq!(unpack(&data).unwrap(), ("тест", bytes));
            *data.last_mut().unwrap() ^= 1;
            assert!(unpack(&data).is_err());
        }
        for name in ["", "..", "/etc/x", "../a", "a\\x", "a\0"] {
            assert!(container(name, b"").is_err())
        }
        let (g, h, block) = fixture(6, 16);
        let mut raw = h.physical(&g, &block);
        let n = g.words * 255;
        for i in 0..9 {
            raw[i * stride(n) % n] ^= 1
        }
        assert!(h.recover(&raw[..n]).is_err());
    }
    #[test]
    fn dual_header_and_damage() {
        let (g, h, block) = fixture(5, 32);
        let (packed, _) = h.render(g, &block);
        let mut img = GrayImage::from_fn(WIDTH as u32, HEIGHT as u32, |x, y| {
            let p = y as usize * WIDTH + x as usize;
            image::Luma([if packed[p / 8] & (128 >> (p % 8)) == 0 {
                0
            } else {
                255
            }])
        });
        assert_eq!(header(&img).unwrap(), h);
        img.as_mut()[250 * WIDTH..370 * WIDTH].fill(255);
        assert_eq!(header(&img).unwrap(), h);
        for y in 900..980 {
            img.as_mut()[y * WIDTH + 1000..y * WIDTH + 1090].fill(255);
        }
        let raw = scan::extract(&img, &grid(5));
        let (result, count) = h.recover(&raw).unwrap();
        assert_eq!(block, result);
        assert!(count > 0);
        img.as_mut()[6560 * WIDTH..6680 * WIDTH].fill(255);
        assert!(header(&img).is_err());
    }
    #[test]
    #[ignore = "requires original local Epson calibration scans"]
    fn replay_epson() {
        for (m, p, expected) in [(4, 64, 11064), (5, 32, 810), (6, 32, 46)] {
            let (g, h, block) = fixture(m, p);
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../scans/calibration-{m}dots.png"));
            let img = scan::load_page(&path).unwrap();
            let measured = scan::extract(&img, &g);
            let mut raw = h.physical(&g, &block);
            // Transfer the observed error pattern, not the calibration contents.
            for (i, &v) in g
                .cells
                .iter()
                .filter(|&&v| v < 2)
                .take(measured.len() * 8)
                .enumerate()
            {
                let bit = 128 >> (i % 8);
                if (measured[i / 8] & bit != 0) != (v == 1) {
                    raw[i / 8] ^= bit;
                }
            }
            let (decoded, count) = h.recover(&raw[..measured.len()]).unwrap();
            println!("{m} dots, {count} corrected");
            assert_eq!(block, decoded);
            assert_eq!(count, expected);
        }
    }

    #[test]
    fn unordered_pages_and_lost_headers() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "paperbak-{}",
            hex(&getrandom::u64()?.to_be_bytes())
        ));
        fs::create_dir(&dir)?;
        let original = vec![0x5a; 80000];
        let mut payload = container("пример.bin", &original)?;
        let cap = grid(6).words * 191;
        let archive = Archive {
            simple_name: None,
            protection: Protection::parse(0, [0; 46]).unwrap(),
            extra: 0,
            id: [17; 16],
            module: 6,
            parity: 64,
            pages: 2,
            len: payload.len(),
            hash: *blake3::hash(&payload).as_bytes(),
        };
        payload.resize(2 * cap, 0);
        let paths = [dir.join("one.png"), dir.join("two.png")];
        for (index, block) in payload.chunks_exact(cap).enumerate() {
            let h = Header {
                archive: archive.clone(),
                index,
                hash: short_hash(block),
            };
            let (mut packed, _) = h.render(grid(6), block);
            if index == 1 {
                for top in HEADER_Y {
                    for y in top..top + 100 {
                        packed[(y * WIDTH + 1000) / 8..(y * WIDTH + 4000) / 8].fill(255);
                    }
                }
            }
            let mut enc = png::Encoder::new(
                fs::File::create(&paths[index])?,
                WIDTH as u32,
                HEIGHT as u32,
            );
            enc.set_depth(png::BitDepth::One);
            enc.write_header()?.write_image_data(&packed)?;
        }
        let out = dir.join("out");
        assert!(decode(&paths[..1], &out, || panic!()).is_err());
        assert!(!out.exists());
        decode(
            &[paths[1].clone(), paths[0].clone(), paths[0].clone()],
            &out,
            || panic!(),
        )?;
        let file = out.join("пример.bin");
        assert_eq!(fs::read(&file)?, original);
        assert!(save(&file, b"replacement").is_err());
        fs::remove_dir_all(dir)?;
        Ok(())
    }
    #[test]
    fn encrypted_recovery_from_reserve_only() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "paperbak-{}",
            hex(&getrandom::u64()?.to_be_bytes())
        ));
        fs::create_dir(&root)?;
        let input = vec![42; 500_000];
        let plain = container("data.bin", &input)?;
        let mut payload = Zeroizing::new(zstd::stream::encode_all(plain.as_slice(), 19)?);
        let mut protection = Protection::new(true)?;
        // Keep this fixture inexpensive. Production uses the full 1 GiB.
        protection.fields[40..44].copy_from_slice(&64u32.to_be_bytes());
        let id = [22; 16];
        protection.seal(&id, "test phrase", &mut payload)?;
        assert!(payload.len() < 1000);
        let archive = Archive {
            simple_name: None,
            protection,
            extra: 1,
            id,
            module: 5,
            parity: 32,
            pages: 1,
            len: payload.len(),
            hash: *blake3::hash(&payload).as_bytes(),
        };
        let g = grid(5);
        let cap = g.words * 223;
        payload.resize(cap, 0);
        let parity = parity::encode(&payload, cap, 1);
        let h = Header {
            archive,
            index: 1,
            hash: short_hash(&parity),
        };
        let (packed, _) = h.render(g, &parity);
        let path = root.join("reserve.png");
        let mut png = png::Encoder::new(fs::File::create(&path)?, WIDTH as u32, HEIGHT as u32);
        png.set_depth(png::BitDepth::One);
        png.write_header()?.write_image_data(&packed)?;
        let scans = [path];
        let dir = root.join("decoded");
        assert!(decode(&scans, &dir, || Ok(Password::new("wrong".into()))).is_err());
        assert!(!dir.exists());
        decode(&scans, &dir, || Ok(Password::new("test phrase".into())))?;
        assert_eq!(fs::read(dir.join("data.bin"))?, input);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}

#[cfg(test)]
mod export_tests {
    use super::*;
    #[test]
    fn ambiguous_v1_names_are_readable_but_require_rename() -> Result<()> {
        let root = tempfile::tempdir()?;
        for name in [".hidden", "abc\u{202e}txt.exe", "a\u{200b}b", "trailing."] {
            let file = Recovered::new(container(name, b"sample")?)?;
            assert_eq!(file.filename(), name);
            assert!(file.save_to(root.path()).is_err());
            assert!(!root.path().join(name).exists());
            assert!(file.save_as(root.path(), "../outside").is_err());
            assert!(file.save_as(root.path(), "a/b").is_err());
            let dir = tempfile::tempdir()?;
            let path = file.save_as(dir.path(), "safe.bin")?;
            file.compare(&path)?;
            std::fs::write(&path, b"edited")?;
            assert!(file.compare(&path).is_err());
        }
        assert_eq!(visible_name("x\u{202e}.txt"), "x[U+202E].txt");
        Ok(())
    }
}
