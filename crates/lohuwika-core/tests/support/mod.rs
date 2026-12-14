// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Test support: the random generators of the C++ tests, reproduced exactly.
//!
//! The C++ tests draw their matrices and circuits from `std::mt19937` and `std::mt19937_64`
//! through `std::uniform_real_distribution`, `std::uniform_int_distribution` and
//! `std::shuffle` (libstdc++). The engines and the distribution algorithms are implemented
//! here so that the Rust tests see the same numbers. Verified against libstdc++ output in
//! `tests/support_rng.rs`.
#![allow(clippy::disallowed_methods)]
// LoHuWiKa#009 R3: std maths only for test inputs and references of this helper, not for engine maths
#![allow(dead_code, clippy::unwrap_used)]

pub mod mna;

/// A 32- or 64-bit Mersenne Twister engine (the libstdc++ `mt19937` / `mt19937_64` sequence).
pub trait Engine {
    /// Width of the engine output in bits (32 or 64).
    const BITS: u32;
    /// Next raw output (32-bit engines return values below 2^32).
    fn next_raw(&mut self) -> u64;
}

/// `std::mt19937`.
#[derive(Debug, Clone)]
pub struct Mt19937 {
    mt: [u32; 624],
    idx: usize,
}

impl Mt19937 {
    /// Seed as `std::mt19937 rng(seed)`.
    #[must_use]
    pub fn new(seed: u32) -> Self {
        let mut mt = [0_u32; 624];
        mt[0] = seed;
        for i in 1..624 {
            let prev = mt[i - 1];
            mt[i] = 1_812_433_253_u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        Self { mt, idx: 624 }
    }

    fn twist(&mut self) {
        const N: usize = 624;
        const M: usize = 397;
        for i in 0..N {
            let y = (self.mt[i] & 0x8000_0000) | (self.mt[(i + 1) % N] & 0x7fff_ffff);
            let mag = if y & 1 == 1 { 0x9908_b0df } else { 0 };
            self.mt[i] = self.mt[(i + M) % N] ^ (y >> 1) ^ mag;
        }
        self.idx = 0;
    }
}

impl Engine for Mt19937 {
    const BITS: u32 = 32;

    fn next_raw(&mut self) -> u64 {
        if self.idx >= 624 {
            self.twist();
        }
        let mut y = self.mt[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        u64::from(y)
    }
}

/// `std::mt19937_64`.
#[derive(Debug, Clone)]
pub struct Mt19937_64 {
    mt: [u64; 312],
    idx: usize,
}

impl Mt19937_64 {
    /// Seed as `std::mt19937_64 rng(seed)`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut mt = [0_u64; 312];
        mt[0] = seed;
        for i in 1..312 {
            let prev = mt[i - 1];
            mt[i] = 6_364_136_223_846_793_005_u64
                .wrapping_mul(prev ^ (prev >> 62))
                .wrapping_add(i as u64);
        }
        Self { mt, idx: 312 }
    }

    fn twist(&mut self) {
        const N: usize = 312;
        const M: usize = 156;
        const UPPER: u64 = 0xFFFF_FFFF_8000_0000;
        const LOWER: u64 = 0x7FFF_FFFF;
        const MATRIX: u64 = 0xB502_6F5A_A966_19E9;
        let mag = |x: u64| if x & 1 == 1 { MATRIX } else { 0 };
        for i in 0..N - M {
            let x = (self.mt[i] & UPPER) | (self.mt[i + 1] & LOWER);
            self.mt[i] = self.mt[i + M] ^ (x >> 1) ^ mag(x);
        }
        for i in N - M..N - 1 {
            let x = (self.mt[i] & UPPER) | (self.mt[i + 1] & LOWER);
            self.mt[i] = self.mt[i + M - N] ^ (x >> 1) ^ mag(x);
        }
        let x = (self.mt[N - 1] & UPPER) | (self.mt[0] & LOWER);
        self.mt[N - 1] = self.mt[M - 1] ^ (x >> 1) ^ mag(x);
        self.idx = 0;
    }
}

impl Engine for Mt19937_64 {
    const BITS: u32 = 64;

    fn next_raw(&mut self) -> u64 {
        if self.idx >= 312 {
            self.twist();
        }
        let mut x = self.mt[self.idx];
        self.idx += 1;
        x ^= (x >> 29) & 0x5555_5555_5555_5555;
        x ^= (x << 17) & 0x71D6_7FFF_EDA6_0000;
        x ^= (x << 37) & 0xFFF7_EEE0_0000_0000;
        x ^= x >> 43;
        x
    }
}

/// `std::generate_canonical<double, 53>` of libstdc++ for the engine `rng`.
fn canonical53<E: Engine>(rng: &mut E) -> f64 {
    // libstdc++ accumulates k engine draws in long double (exact here: at most 64 bits) and
    // divides by 2^(BITS*k), then rounds to double.
    let k = if E::BITS == 32 { 2 } else { 1 };
    let mut sum: u64 = 0;
    let mut shift = 0_u32;
    for _ in 0..k {
        sum |= rng.next_raw() << shift;
        shift += E::BITS;
    }
    let mut ret = sum as f64 / 2f64.powi(64);
    if ret >= 1.0 {
        ret = 1.0 - f64::EPSILON / 2.0;
    }
    ret
}

/// `std::uniform_real_distribution<double>(a, b)(rng)` as in libstdc++: `x * (b - a) + a`.
pub fn uniform_real<E: Engine>(rng: &mut E, a: f64, b: f64) -> f64 {
    canonical53(rng) * (b - a) + a
}

/// `std::uniform_int_distribution<T>(a, b)(rng)` as in libstdc++ (downscaling by division).
pub fn uniform_int<E: Engine>(rng: &mut E, a: i64, b: i64) -> i64 {
    let urngmax: u64 = if E::BITS == 32 {
        u64::from(u32::MAX)
    } else {
        u64::MAX
    };
    let urngrange = urngmax;
    let urange = (b - a) as u64;
    let mut ret: u64;
    if urngrange > urange {
        let uerange = urange + 1;
        let scaling = urngrange / uerange;
        let past = uerange * scaling;
        loop {
            ret = rng.next_raw();
            if ret < past {
                break;
            }
        }
        ret /= scaling;
    } else {
        ret = rng.next_raw();
    }
    (ret as i64).wrapping_add(a)
}

/// `std::shuffle(first, last, rng)` as in libstdc++ 16 (GCC 16.2, `bits/stl_algo.h`).
///
/// When the engine range is large compared with the length (the usual case), libstdc++ draws
/// two positions from one uniform integer in [0, b0*b1) with b0 = i+1 and b1 = i+2
/// (`__gen_two_uniform_ints`); otherwise it swaps i with uniform(0, i) for i in 1..n.
pub fn shuffle<T, E: Engine>(v: &mut [T], rng: &mut E) {
    let n = v.len();
    if n == 0 {
        return;
    }
    let urngrange: u64 = if E::BITS == 32 {
        u64::from(u32::MAX)
    } else {
        u64::MAX
    };
    let urange = n as u64;
    if urngrange / urange >= urange {
        let mut i = 1;
        if n % 2 == 0 {
            // uniform_int_distribution<ud>{0, 1}
            let d = uniform_int(rng, 0, 1) as usize;
            v.swap(i, d);
            i += 1;
        }
        while i != n {
            let swap_range = (i as u64) + 1;
            let x = uniform_int(rng, 0, (swap_range * (swap_range + 1)) as i64 - 1) as u64;
            let first = (x / (swap_range + 1)) as usize;
            let second = (x % (swap_range + 1)) as usize;
            v.swap(i, first);
            i += 1;
            v.swap(i, second);
            i += 1;
        }
        return;
    }
    for i in 1..n {
        let j = uniform_int(rng, 0, i as i64) as usize;
        v.swap(i, j);
    }
}
