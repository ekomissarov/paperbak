//! PaperBak archive and optical calibration.
mod storage;
pub use storage::{private_dir, regular};
mod parity;
mod protection;
pub use protection::Password;
mod archive;
pub use archive::{
    Document, PageSource, Prepared, Recovered, ScanInfo, decode, decode_with_pages, encode,
    encode_simple, info, inspect, inspect_source, preview_file, recover, restore_file,
    restore_named, safe_output_name, sheet_capacity, verify, verify_with_pages, visible_name,
};
mod print;
mod scan;
pub use print::generate;
pub use scan::{Measurement, analyze, calibration, rectify};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const WIDTH: usize = 4960;
const HEIGHT: usize = 7016;
const EDGE: usize = 236;
const CORNER: usize = 165;
const CENTER: f64 = 318.5;
const SEED: u64 = 0x5042414b00000001;
// The old five positions must keep their meaning for existing scans.
const LEGACY_QUICK: usize = 0;
const QUICK: usize = 1;
const IDS: [usize; 6] = [LEGACY_QUICK, 3, 4, 5, 6, QUICK];
const TARGETS: [usize; 4] = [QUICK, 4, 5, 6];

struct Grid {
    x: usize,
    y: usize,
    m: usize,
    w: usize,
    h: usize,
    xs: Vec<usize>,
    ys: Vec<usize>,
    // 0/1 for data, 2/3 for sync marks. Low bit denotes ink.
    cells: Vec<u8>,
    words: usize,
}

fn ring(x: usize, y: usize) -> bool {
    x.abs_diff(3).max(y.abs_diff(3)) != 2
}
fn axis(n: usize) -> Vec<usize> {
    (0..=(n - 7).div_ceil(64))
        .map(|i| (64 * i).min(n - 7))
        .collect()
}

fn grids(id: usize) -> Vec<Grid> {
    let count = match id {
        QUICK => 3,
        LEGACY_QUICK => 4,
        _ => 1,
    };
    let mut out = Vec::new();
    for row in 0..count {
        for col in 0..count {
            let m = match id {
                QUICK => 4 + (row + col) % 3,
                LEGACY_QUICK => 3 + (row + col) % 4,
                _ => id,
            };
            let (x, y, w, h) = if id == QUICK {
                (269 + col * 1496, 552 + row * 2020, 1430 / m, 1890 / m)
            } else if id == LEGACY_QUICK {
                // Equal-size fields, with room for labels and a white gutter.
                (256 + col * 1122, 552 + row * 1516, 1040 / m, 1400 / m)
            } else {
                (236, 472, 4488 / m, 6070 / m)
            };
            let (xs, ys) = (axis(w), axis(h));
            let mut cells = vec![0; w * h];
            for &a in &xs {
                for &b in &ys {
                    for j in 0..7 {
                        for i in 0..7 {
                            cells[(b + j) * w + a + i] = 2 + u8::from(ring(i, j));
                        }
                    }
                }
            }
            // SplitMix64 simulates a masked stream. No archive or key material.
            let mut state = SEED ^ ((id * 256 + row * 4 + col) as u64);
            let mut bits = 0u64;
            let mut n = 0usize;
            for v in &mut cells {
                if *v == 0 {
                    if n.is_multiple_of(64) {
                        state = state.wrapping_add(0x9e3779b97f4a7c15);
                        let mut z = state;
                        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
                        bits = z ^ (z >> 31);
                    }
                    *v = (bits >> 63) as u8;
                    bits <<= 1;
                    n += 1;
                }
            }
            out.push(Grid {
                x,
                y,
                m,
                w,
                h,
                xs,
                ys,
                cells,
                words: n / 2040,
            });
        }
    }
    out
}

fn stride(n: usize) -> usize {
    let mut s = n * 6_180_339_887 / 10_000_000_000;
    loop {
        let (mut a, mut b) = (s, n);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        if a == 1 {
            return s;
        }
        s += 1;
    }
}

const HEADER_Y: [usize; 2] = [256, 6570];
const HEADER_X: usize = 1098;
fn header_edge(i: usize) -> usize {
    (i * 1500 + 63) / 127
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry() {
        for (id, b) in [(3, 1463), (4, 822), (5, 526), (6, 365)] {
            let g = grids(id).pop().unwrap();
            assert_eq!(g.words, b);
            let n = b * 255;
            let s = stride(n);
            let mut seen = vec![false; n];
            for i in 0..n {
                assert!(!seen[i * s % n]);
                seen[i * s % n] = true;
            }
        }
        let quick = grids(QUICK);
        assert_eq!(quick.len(), 9);
        for m in [4, 5, 6] {
            assert_eq!(quick.iter().filter(|g| g.m == m).count(), 3);
        }
        for g in quick {
            for axis in [&g.xs, &g.ys] {
                assert!(axis.windows(2).all(|p| p[1] - p[0] >= 7));
            }
        }
    }
}
pub fn phrase(n: u8) -> Result<Password> {
    if !(5..=32).contains(&n) {
        return Err("expected 5 to 32 words".into());
    }
    let words: Vec<_> = include_str!("../eff_large_wordlist.txt")
        .lines()
        .map(|l| l.split_once('\t').unwrap().1)
        .collect();
    let mut pass = Password::new(String::with_capacity(32 * n as usize));
    for i in 0..n {
        if i > 0 {
            pass.push(' ');
        }
        // Rejection sampling avoids modulo bias.
        let v = loop {
            let v = getrandom::u32()?;
            if v < u32::MAX - u32::MAX % words.len() as u32 {
                break v;
            }
        };
        pass.push_str(words[v as usize % words.len()]);
    }
    Ok(pass)
}
#[test]
fn word_list() {
    let words: std::collections::HashSet<_> = include_str!("../eff_large_wordlist.txt")
        .lines()
        .map(|l| l.split_once('\t').unwrap().1)
        .collect();
    assert_eq!(words.len(), 7776);
    let password = phrase(5).unwrap();
    assert_eq!(password.split_whitespace().count(), 5);
    assert!(password.split_whitespace().all(|s| words.contains(s)));
}
