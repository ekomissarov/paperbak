//! Systematic inter-page erasure code. Row i >= D has coefficients
//! 1 / (i XOR j) for data columns j in 0..D, over GF(256).
use super::Result;
use std::collections::BTreeMap;

fn mul(mut a: u8, mut b: u8) -> u8 {
    let mut v = 0;
    while b != 0 {
        if b & 1 != 0 {
            v ^= a
        }
        a = (a << 1) ^ if a & 128 != 0 { 0x1d } else { 0 };
        b >>= 1;
    }
    v
}
fn inverse(x: u8) -> u8 {
    debug_assert_ne!(x, 0);
    let mut v = x;
    for _ in 0..6 {
        v = mul(mul(v, v), x);
    }
    mul(v, v)
}
fn coefficient(i: usize, j: usize) -> u8 {
    inverse((i ^ j) as u8)
}
fn table(k: u8) -> [u8; 256] {
    std::array::from_fn(|v| mul(k, v as u8))
}
fn add_scaled(dst: &mut [u8], src: &[u8], k: u8) {
    let t = table(k);
    for (a, &b) in dst.iter_mut().zip(src) {
        *a ^= t[b as usize];
    }
}
pub fn encode(data: &[u8], cap: usize, index: usize) -> Vec<u8> {
    let mut out = vec![0; cap];
    for (j, block) in data.chunks_exact(cap).enumerate() {
        add_scaled(&mut out, block, coefficient(index, j));
    }
    out
}

pub type Pages = BTreeMap<usize, (usize, Vec<u8>)>;

pub fn restore(pages: &mut Pages, d: usize) -> Result<Vec<usize>> {
    let missing: Vec<_> = (0..d).filter(|j| !pages.contains_key(j)).collect();
    let n = missing.len();
    if n == 0 {
        return Ok(missing);
    }
    if pages.len() < d {
        return Err(format!(
            "missing data pages {:?}; need {} more distinct valid scan(s)",
            missing.iter().map(|i| i + 1).collect::<Vec<_>>(),
            d - pages.len()
        )
        .into());
    }
    // Remove known contributions. Solve only for absent data columns.
    let mut rows = Vec::with_capacity(n);
    for (&i, (_, parity)) in pages.range(d..).take(n) {
        let mut rhs = parity.clone();
        for (&j, (_, known)) in pages.range(..d) {
            add_scaled(&mut rhs, known, coefficient(i, j));
        }
        let coeff: Vec<_> = missing.iter().map(|&j| coefficient(i, j)).collect();
        rows.push((coeff, rhs));
    }
    // Every leading square submatrix of a Cauchy matrix is invertible.
    for col in 0..n {
        let (before, rest) = rows.split_at_mut(col);
        let (pivot, after) = rest.split_first_mut().unwrap();
        if pivot.0[col] == 0 {
            return Err("singular parity matrix".into());
        }
        let t = table(inverse(pivot.0[col]));
        for v in pivot.0.iter_mut().chain(&mut pivot.1) {
            *v = t[*v as usize];
        }
        for (coeff, rhs) in before.iter_mut().chain(after) {
            let k = coeff[col];
            add_scaled(coeff, &pivot.0, k);
            add_scaled(rhs, &pivot.1, k);
        }
    }
    for (&j, (_, block)) in missing.iter().zip(rows) {
        pages.insert(j, (0, block));
    }
    Ok(missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_subsets() {
        for v in 1..=255 {
            assert_eq!(mul(v, inverse(v)), 1);
        }
        assert_eq!(mul(128, 2), 0x1d);
        for d in 1..=5 {
            let cap = 127;
            let data: Vec<_> = (0..cap * d).map(|i| (i * 73 + i / 3) as u8).collect();
            let mut blocks: Vec<_> = data.chunks_exact(cap).map(|x| x.to_vec()).collect();
            for i in d..d + 3 {
                blocks.push(encode(&data, cap, i));
            }
            for mask in 0..1usize << blocks.len() {
                let mut pages: Pages = blocks
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| mask & (1 << j) != 0)
                    .map(|(j, b)| (j, (0, b.clone())))
                    .collect();
                let enough = pages.len() >= d;
                assert_eq!(restore(&mut pages, d).is_ok(), enough);
                if enough {
                    for i in 0..d {
                        assert_eq!(pages[&i].1, blocks[i]);
                    }
                }
            }
        }
    }
}
