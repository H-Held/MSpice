// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#009 R2: `lohuwika_math::powi` gives the same bits on every system. A hash over 200000
//! results must equal the fixed value below (CI runs it on Windows and Linux). `f64::powi`
//! did not: its Windows GNU build (libgcc `__powidf2`) gave hash `0x69d17dc2117d31e2` for the
//! variable exponent case under Wine, Linux `0xfae5b658876e013a`, so `powi` moved here.

const COUNT: usize = 200_000;

/// Fixed pseudo random numbers (splitmix64), same generator as `lohuwika-math/tests/bits.rs`.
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

    /// Mix of engine-like, small, extreme and raw bit pattern inputs.
    fn input(&mut self) -> f64 {
        match self.next() % 4 {
            0 => (2.0 * self.unit() - 1.0) * 10.0,
            1 => (2.0 * self.unit() - 1.0) * 1e-3,
            2 => f64::from_bits(self.next()),
            _ => 2.0 * self.unit() + 0.5,
        }
    }
}

/// FNV-1a over the 8 bytes of every result; every NaN counts as one value.
fn fnv1a(values: impl Iterator<Item = f64>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in values {
        let bits = if v.is_nan() {
            0x7ff8_0000_0000_0000
        } else {
            v.to_bits()
        };
        for byte in bits.to_le_bytes() {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

fn hash(f: &dyn Fn(&mut Rng) -> f64) -> u64 {
    let mut rng = Rng(0x0009_5eed);
    fnv1a((0..COUNT).map(|_| f(&mut rng)))
}

#[test]
fn variable_exponent_has_fixed_bits() {
    let h = hash(&|rng| {
        let x = rng.input();
        // Exponents -1100 to 1100: covers overflow, underflow and subnormal results.
        let n = (rng.next() % 2201) as i32 - 1100;
        lohuwika_math::powi(std::hint::black_box(x), std::hint::black_box(n))
    });
    assert_eq!(
        h, 0xfae5_b658_876e_013a,
        "powi variable exponent hash {h:#018x}"
    );
}

#[test]
fn constant_exponent_has_fixed_bits() {
    let h = hash(&|rng| {
        let x = std::hint::black_box(rng.input());
        lohuwika_math::powi(x, 2) + lohuwika_math::powi(x, 3)
            - lohuwika_math::powi(x, -1) * lohuwika_math::powi(x, 5)
            + lohuwika_math::powi(x, -7)
    });
    assert_eq!(
        h, 0xcb7e_d3a8_9364_d6ed,
        "powi constant exponent hash {h:#018x}"
    );
}

#[test]
fn powers_of_two_used_by_the_engine_are_exact() {
    // `ext.rs` (2^a) and `linear_exact.rs` (0.5^n): exact powers of two for |n| <= 1023.
    // Below that `powi` computes 1 / 2^-n, which overflows to infinity (2^-1074 gives 0),
    // like `std`.
    for n in -1023..=1023 {
        let expected = if n >= -1022 {
            f64::from_bits(((n + 1023) as u64) << 52)
        } else {
            f64::from_bits(1u64 << (n + 1074))
        };
        assert_eq!(
            lohuwika_math::powi(2.0, n).to_bits(),
            expected.to_bits(),
            "2^{n}"
        );
        assert_eq!(
            lohuwika_math::powi(0.5, -n).to_bits(),
            expected.to_bits(),
            "0.5^{}",
            -n
        );
    }
}
