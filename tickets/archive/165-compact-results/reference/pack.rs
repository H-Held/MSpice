// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
// Trial only, not part of the build. Reads files of `run --format bin` (LHWKTAB1). Needs `zstd` for the comparison.
// Trial: how small and how fast can result tables be stored? Blocks of 4096 rows, per column:
// prediction, difference of the bit patterns as integers, zigzag, then either "own" packing (one width in
// bits per 32 values) or byte planes + zstd level 1.
use std::{env, fs, time::Instant};
const ROWS: usize = 4096;
// Monotonic integer of a double without its `d` lowest (zero) bits: neighbours differ by 1; -0.0 is -1.
fn key(x: f64, d: u32) -> i64 {
    let b = x.to_bits();
    let m = ((b & (u64::MAX >> 1)) >> d) as i64;
    if b >> 63 == 1 {
        -1 - m
    } else {
        m
    }
}
fn unkey(k: i64, d: u32) -> f64 {
    f64::from_bits(if k < 0 {
        ((-1 - k) as u64) << d | 1 << 63
    } else {
        (k as u64) << d
    })
}
fn zig(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}
fn zag(u: u64) -> i64 {
    (u >> 1) as i64 ^ -((u & 1) as i64)
}
// Keep only `bits` of the mantissa (rounded).
fn round(x: f64, bits: u32) -> f64 {
    if bits >= 52 || !x.is_finite() {
        return x;
    }
    let d = 52 - bits;
    let b = x.to_bits();
    f64::from_bits((b + (1 << (d - 1))) >> d << d)
}
fn predict(t: &[f64], y: &[f64], i: usize) -> f64 {
    if i == 0 {
        return 0.0;
    }
    if i == 1 {
        return y[0];
    }
    let h = t[i - 1] - t[i - 2];
    if h <= 0.0 {
        return y[i - 1];
    }
    let lin = y[i - 1] + (y[i - 1] - y[i - 2]) * ((t[i] - t[i - 1]) / h);
    if i == 2 {
        return lin;
    }
    let h2 = t[i - 2] - t[i - 3];
    if h2 <= 0.0 {
        return lin;
    }
    let dt = t[i] - t[i - 1];
    let dd = ((y[i - 1] - y[i - 2]) / h - (y[i - 2] - y[i - 3]) / h2) / (h + h2);
    lin + dd * dt * (dt + h)
}
fn residuals(t: &[f64], y: &[f64], bits: u32, out: &mut Vec<u64>) {
    out.clear();
    let d = 52 - bits.min(52);
    for i in 0..y.len() {
        let p = key(round(predict(t, y, i), bits), d);
        out.push(zig(key(y[i], d).wrapping_sub(p)));
    }
}
fn restore(t: &[f64], r: &[u64], bits: u32, y: &mut Vec<f64>) {
    y.clear();
    let d = 52 - bits.min(52);
    for i in 0..r.len() {
        let p = key(round(predict(t, y, i), bits), d);
        y.push(unkey(p.wrapping_add(zag(r[i])), d));
    }
}
fn own(r: &[u64], out: &mut Vec<u8>) {
    for g in r.chunks(32) {
        let w = 64 - g.iter().fold(0, |a, b| a | b).leading_zeros();
        out.push(w as u8);
        let (mut acc, mut n) = (0u128, 0u32);
        for &v in g {
            acc |= (v as u128) << n;
            n += w;
            while n >= 8 {
                out.push(acc as u8);
                acc >>= 8;
                n -= 8;
            }
        }
        if n > 0 {
            out.push(acc as u8);
        }
    }
}
fn unown(b: &[u8], at: &mut usize, count: usize, r: &mut Vec<u64>) {
    r.clear();
    while r.len() < count {
        let w = b[*at] as u32;
        *at += 1;
        let m = (count - r.len()).min(32);
        let (mut acc, mut n) = (0u128, 0u32);
        let mask = if w == 64 { u64::MAX } else { (1u64 << w) - 1 };
        for _ in 0..m {
            while n < w {
                acc |= (b[*at] as u128) << n;
                *at += 1;
                n += 8;
            }
            r.push(acc as u64 & mask);
            acc >>= w;
            n -= w;
        }
    }
}
fn main() {
    let mut sums = [0.0f64; 10];
    let mut files = 0.0;
    for f in env::args().skip(1) {
        let raw = fs::read(&f).unwrap();
        let c = u32::from_le_bytes(raw[16..20].try_into().unwrap()) as usize;
        let h = u32::from_le_bytes(raw[20..24].try_into().unwrap()) as usize;
        let v: Vec<f64> = raw[24 + h..]
            .chunks_exact(8)
            .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let total = v.len() * 8;
        let mut line = format!(
            "{:9} {:6.1} MB",
            std::path::Path::new(&f)
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .chars()
                .take(9)
                .collect::<String>(),
            total as f64 / 1e6
        );
        let mut slot = 0;
        for (name, bits) in [("exakt", 52u32), ("32bit", 32), ("f32", 23)] {
            // Values as the file holds them; time always exact.
            let w: Vec<f64> = v
                .iter()
                .enumerate()
                .map(|(i, &x)| if i % c == 0 { x } else { round(x, bits) })
                .collect();
            let start = Instant::now();
            let mut packed = Vec::new();
            let (mut r, mut col) = (Vec::new(), Vec::new());
            let mut t = Vec::new();
            for b in w.chunks(ROWS * c) {
                t.clear();
                t.extend(b.iter().step_by(c));
                let idx: Vec<f64> = (0..t.len()).map(|k| k as f64).collect();
                for j in 0..c {
                    col.clear();
                    col.extend(b[j..].iter().step_by(c));
                    residuals(
                        if j == 0 { &idx } else { &t },
                        &col,
                        if j == 0 { 52 } else { bits },
                        &mut r,
                    );
                    own(&r, &mut packed);
                }
            }
            let pack = start.elapsed().as_secs_f64();
            let start = Instant::now();
            let mut at = 0;
            let mut back = vec![0.0; w.len()];
            let mut y = Vec::new();
            for b in back.chunks_mut(ROWS * c) {
                let n = b.len() / c;
                let idx: Vec<f64> = (0..n).map(|k| k as f64).collect();
                t.clear();
                for j in 0..c {
                    unown(&packed, &mut at, n, &mut r);
                    restore(
                        if j == 0 { &idx } else { &t },
                        &r,
                        if j == 0 { 52 } else { bits },
                        &mut y,
                    );
                    if j == 0 {
                        t.extend_from_slice(&y);
                    }
                    for (k, &x) in y.iter().enumerate() {
                        b[k * c + j] = x;
                    }
                }
            }
            let unpack = start.elapsed().as_secs_f64();
            assert!(
                back.iter().zip(&w).all(|(a, b)| a.to_bits() == b.to_bits()),
                "{f} {name}"
            );
            // Byte planes of the residuals, then zstd.
            let mut z = 0;
            let start = Instant::now();
            for b in w.chunks(ROWS * c) {
                t.clear();
                t.extend(b.iter().step_by(c));
                let idx: Vec<f64> = (0..t.len()).map(|k| k as f64).collect();
                let mut planes = vec![0u8; b.len() * 8];
                let n = b.len() / c;
                for j in 0..c {
                    col.clear();
                    col.extend(b[j..].iter().step_by(c));
                    residuals(
                        if j == 0 { &idx } else { &t },
                        &col,
                        if j == 0 { 52 } else { bits },
                        &mut r,
                    );
                    for p in 0..8 {
                        let o = (j * 8 + p) * n;
                        for (k, x) in r.iter().enumerate() {
                            planes[o + k] = (x >> (8 * p)) as u8;
                        }
                    }
                }
                z += zstd::bulk::compress(&planes, 1).unwrap().len();
            }
            let zt = start.elapsed().as_secs_f64();
            line += &format!(
                " | {name} {:4.1}% {:4.0}/{:4.0} MB/s zstd {:4.1}% {:4.0}",
                100.0 * packed.len() as f64 / total as f64,
                total as f64 / pack / 1e6,
                total as f64 / unpack / 1e6,
                100.0 * z as f64 / total as f64,
                total as f64 / zt / 1e6
            );
            sums[slot] += (packed.len() as f64 / total as f64).ln();
            sums[slot + 1] += (z as f64 / total as f64).ln();
            slot += 2;
        }
        println!("{line}");
        files += 1.0;
    }
    println!("geom. Mittel: exakt {:.1}% zstd {:.1}% | 32bit {:.1}% zstd {:.1}% | f32 {:.1}% zstd {:.1}%", 100.0 * (sums[0] / files).exp(), 100.0 * (sums[1] / files).exp(), 100.0 * (sums[2] / files).exp(), 100.0 * (sums[3] / files).exp(), 100.0 * (sums[4] / files).exp(), 100.0 * (sums[5] / files).exp());
}
