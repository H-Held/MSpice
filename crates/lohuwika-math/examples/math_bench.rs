// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! R5: time of every `lohuwika-math` function against `std`.
//!
//! Output, one line per function:
//! `<name> std <ns> ns lib <ns> ns factor <lib/std>`.
//! Exit 1 with `too slow: <name> <factor>` if a factor is over 1.70.
//!
//! Method: 4096 fixed inputs per function in the range the engine uses,
//! 9 rounds, `std` and library alternate in every round, each timing covers
//! 2^21 calls. Reported time: median of the rounds, ns per call.
//!
//! `LOHUWIKA_BENCH_SLOW_EXP=<n>`: the library `exp` is called n times per
//! input (negative check C10 without changing the library). Without the
//! variable the plain library function is timed.

#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: the benchmark compares with std on purpose
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const INPUTS: usize = 4096;
const ROUNDS: usize = 9;
const CALLS: usize = 1 << 21;
/// R5: Henry, decision 2026-12-08-005 (was 1.15). FMA-free code for the same bits on every
/// CPU; measured up to 1.53 (`powf`, i7-9850H Linux) and 1.57 (`sin`, Ryzen 5 5600
/// Windows). Whole circuits stay guarded by LoHuWiKa#009 R9.
const LIMIT: f64 = 1.70;

type F1 = fn(f64) -> f64;
type F2 = fn(f64, f64) -> f64;

enum Kind {
    One(F1, F1),
    Two(F2, F2),
}

struct Case {
    name: &'static str,
    kind: Kind,
    lo: f64,
    hi: f64,
    /// Range of the second argument of `powf`.
    y_lo: f64,
    y_hi: f64,
}

/// Fixed pseudo random numbers (splitmix64).
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

static SLOW_EXP: AtomicUsize = AtomicUsize::new(1);

/// Library `exp`, repeated `LOHUWIKA_BENCH_SLOW_EXP` times (check C10 only).
fn slow_exp(x: f64) -> f64 {
    let mut r = 0.0;
    for _ in 0..SLOW_EXP.load(Ordering::Relaxed) {
        r = lohuwika_math::exp(black_box(x));
    }
    r
}

fn time1(f: F1, xs: &[f64]) -> f64 {
    let reps = CALLS / xs.len();
    let start = Instant::now();
    let mut acc = 0.0;
    for _ in 0..reps {
        for &x in xs {
            acc += f(black_box(x));
        }
    }
    let t = start.elapsed().as_secs_f64();
    black_box(acc);
    t * 1e9 / (reps * xs.len()) as f64
}

fn time2(f: F2, xs: &[f64], ys: &[f64]) -> f64 {
    let reps = CALLS / xs.len();
    let start = Instant::now();
    let mut acc = 0.0;
    for _ in 0..reps {
        for (&x, &y) in xs.iter().zip(ys) {
            acc += f(black_box(x), black_box(y));
        }
    }
    let t = start.elapsed().as_secs_f64();
    black_box(acc);
    t * 1e9 / (reps * xs.len()) as f64
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn cases(lib_exp: F1) -> Vec<Case> {
    let one = |name, s: F1, l: F1, lo, hi| Case {
        name,
        kind: Kind::One(s, l),
        lo,
        hi,
        y_lo: 0.0,
        y_hi: 0.0,
    };
    vec![
        one("exp", f64::exp, lib_exp, -40.0, 40.0),
        one("ln", f64::ln, lohuwika_math::ln, 1e-6, 1e6),
        one("ln_1p", f64::ln_1p, lohuwika_math::ln_1p, -0.5, 10.0),
        Case {
            name: "powf",
            kind: Kind::Two(f64::powf, lohuwika_math::powf),
            lo: 1e-3,
            hi: 100.0,
            y_lo: -4.0,
            y_hi: 4.0,
        },
        one("sin", f64::sin, lohuwika_math::sin, -10.0, 10.0),
        one("cos", f64::cos, lohuwika_math::cos, -10.0, 10.0),
        one("atan", f64::atan, lohuwika_math::atan, -10.0, 10.0),
        one("tanh", f64::tanh, lohuwika_math::tanh, -5.0, 5.0),
        one("sinh", f64::sinh, lohuwika_math::sinh, -5.0, 5.0),
        one("cosh", f64::cosh, lohuwika_math::cosh, -5.0, 5.0),
        one("cbrt", f64::cbrt, lohuwika_math::cbrt, -1e3, 1e3),
    ]
}

fn main() {
    let lib_exp: F1 = match std::env::var("LOHUWIKA_BENCH_SLOW_EXP") {
        Ok(v) => {
            SLOW_EXP.store(v.parse().unwrap_or(1), Ordering::Relaxed);
            slow_exp
        }
        Err(_) => lohuwika_math::exp,
    };
    let mut rng = Rng(0x5eed_0005);
    let mut too_slow = Vec::new();
    for case in cases(lib_exp) {
        let xs: Vec<f64> = (0..INPUTS)
            .map(|_| case.lo + (case.hi - case.lo) * rng.unit())
            .collect();
        let ys: Vec<f64> = (0..INPUTS)
            .map(|_| case.y_lo + (case.y_hi - case.y_lo) * rng.unit())
            .collect();
        let mut t_std = Vec::with_capacity(ROUNDS);
        let mut t_lib = Vec::with_capacity(ROUNDS);
        for _ in 0..ROUNDS {
            match case.kind {
                Kind::One(s, l) => {
                    t_std.push(time1(s, &xs));
                    t_lib.push(time1(l, &xs));
                }
                Kind::Two(s, l) => {
                    t_std.push(time2(s, &xs, &ys));
                    t_lib.push(time2(l, &xs, &ys));
                }
            }
        }
        let s = median(t_std);
        let l = median(t_lib);
        let factor = l / s;
        println!(
            "{:<6} std {:>7.3} ns lib {:>7.3} ns factor {:.3}",
            case.name, s, l, factor
        );
        if factor > LIMIT {
            too_slow.push((case.name, factor));
        }
    }
    for (name, factor) in &too_slow {
        println!("too slow: {name} {factor:.3}");
    }
    if !too_slow.is_empty() {
        std::process::exit(1);
    }
}
