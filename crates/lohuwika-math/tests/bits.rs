// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! R3: the same result bits on every system and CPU. A hash over 200000
//! results per function must equal the fixed value below, in every build
//! (also `RUSTFLAGS="-C target-feature=+fma"`). The library has no path
//! that is chosen at runtime, so one call per function covers all code.

const COUNT: usize = 200_000;

/// Fixed pseudo random numbers (splitmix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Mix of small, engine-like and extreme inputs, plus raw bit patterns.
    fn input(&mut self, lo: f64, hi: f64) -> f64 {
        match self.next() % 4 {
            0 => lo + (hi - lo) * self.unit(),
            1 => (lo + (hi - lo) * self.unit()) * 1e-3,
            2 => f64::from_bits(self.next()),
            _ => (2.0 * self.unit() - 1.0) * 1e-12,
        }
    }
}

/// FNV-1a over the 8 bytes of every result.
fn fnv1a(values: &[u64]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in values {
        for byte in v.to_le_bytes() {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// Results as bits; every NaN counts as one value (payloads are not part
/// of the contract).
fn results(seed: u64, lo: f64, hi: f64, f: &dyn Fn(f64, f64) -> f64) -> Vec<u64> {
    let mut rng = Rng(seed);
    (0..COUNT)
        .map(|_| {
            let x = rng.input(lo, hi);
            let y = rng.input(-8.0, 8.0);
            let r = f(x, y);
            if r.is_nan() {
                0x7ff8_0000_0000_0000
            } else {
                r.to_bits()
            }
        })
        .collect()
}

type Case = (&'static str, f64, f64, fn(f64, f64) -> f64, u64);

const CASES: [Case; 11] = [
    (
        "exp",
        -750.0,
        750.0,
        |x, _| lohuwika_math::exp(x),
        0x9be9_db6a_6357_e13c,
    ),
    (
        "ln",
        0.0,
        1e6,
        |x, _| lohuwika_math::ln(x),
        0xa63c_0bca_927a_31ef,
    ),
    (
        "ln_1p",
        -1.0,
        1e3,
        |x, _| lohuwika_math::ln_1p(x),
        0xbc01_1986_7c5b_07a7,
    ),
    (
        "powf",
        0.0,
        100.0,
        lohuwika_math::powf,
        0xa901_466a_54a6_9dd0,
    ),
    (
        "sin",
        -1e6,
        1e6,
        |x, _| lohuwika_math::sin(x),
        0xab12_ff06_2fa6_224d,
    ),
    (
        "cos",
        -1e6,
        1e6,
        |x, _| lohuwika_math::cos(x),
        0xc1ab_a1d5_15a3_48c8,
    ),
    (
        "atan",
        -1e3,
        1e3,
        |x, _| lohuwika_math::atan(x),
        0x8f4b_8bf9_7ee5_b988,
    ),
    (
        "tanh",
        -30.0,
        30.0,
        |x, _| lohuwika_math::tanh(x),
        0x1c60_e68c_11ee_3b81,
    ),
    (
        "sinh",
        -720.0,
        720.0,
        |x, _| lohuwika_math::sinh(x),
        0xf885_12a3_d7f9_8ad2,
    ),
    (
        "cosh",
        -720.0,
        720.0,
        |x, _| lohuwika_math::cosh(x),
        0xd1df_dc8e_90c7_cb90,
    ),
    (
        "cbrt",
        -1e9,
        1e9,
        |x, _| lohuwika_math::cbrt(x),
        0x4a43_30bf_8381_de0d,
    ),
];

#[test]
fn result_bits_hash_to_fixed_values() {
    let mut wrong = Vec::new();
    for (i, (name, lo, hi, f, expected)) in CASES.iter().enumerate() {
        let h = fnv1a(&results(0xb175_0005 + i as u64, *lo, *hi, f));
        if h != *expected {
            wrong.push(format!("{name}: hash {h:#018x}, expected {expected:#018x}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "result bits differ:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn one_changed_bit_changes_the_hash() {
    let (_, lo, hi, f, _) = CASES[0];
    let mut values = results(0xb175_0005, lo, hi, &f);
    let before = fnv1a(&values);
    values[COUNT / 2] ^= 1;
    assert_ne!(fnv1a(&values), before, "hash did not see one changed bit");
}
