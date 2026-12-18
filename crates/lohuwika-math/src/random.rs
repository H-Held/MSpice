// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Random numbers and statistics for tolerance runs (LoHuWiKa#063).
//!
//! Same seed, same numbers on every system: SplitMix64 uses only integer operations, the
//! normal values use [`crate::ln`] and [`crate::cos`] of this crate and `sqrt` (IEEE 754
//! correctly rounded). Not for cryptography.

/// SplitMix64 generator (Steele, Lea, Flood 2014; public domain reference code by
/// S. Vigna). 64 bits of state, period 2^64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Random {
    state: u64,
}

impl Random {
    /// Generator for `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Next 64 random bits.
    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`, a multiple of 2^-53.
    #[allow(clippy::cast_precision_loss, reason = "53 bits fit exactly")]
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    /// Standard normal value (mean 0, σ 1), Box-Muller with one value per call.
    pub fn gauss(&mut self) -> f64 {
        // 1 - u lies in (0, 1]: the logarithm is finite.
        let u = 1.0 - self.uniform();
        let v = self.uniform();
        (-2.0 * crate::ln(u)).sqrt() * crate::cos(2.0 * core::f64::consts::PI * v)
    }
}

/// Mean and sample standard deviation (n - 1) of `values`, summed in order; σ is 0 for one
/// value. `None` for no values.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "counts far below 2^53")]
pub fn mean_sigma(values: &[f64]) -> Option<(f64, f64)> {
    if values.is_empty() {
        return None;
    }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    if values.len() == 1 {
        return Some((mean, 0.0));
    }
    let squares: f64 = values.iter().map(|v| (v - mean) * (v - mean)).sum();
    Some((mean, (squares / (n - 1.0)).sqrt()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers() {
        // First outputs of the SplitMix64 reference code for seed 1234567.
        let mut r = Random::new(1_234_567);
        assert_eq!(r.next_u64(), 6_457_827_717_110_365_317);
        assert_eq!(r.next_u64(), 3_203_168_211_198_807_973);
        let a: Vec<f64> = (0..5).map(|_| Random::new(7).gauss()).collect();
        assert!(a.windows(2).all(|w| w[0].to_bits() == w[1].to_bits()));
        assert_ne!(Random::new(1).next_u64(), Random::new(2).next_u64());
    }

    /// LoHuWiKa#063 C2: the same bits on every system (values from Linux x86-64; Windows CI
    /// runs this test too).
    #[test]
    fn same_bits_everywhere() {
        assert_eq!(
            Random::new(1).uniform().to_bits(),
            4_603_278_352_542_933_067
        );
        let mut r = Random::new(1);
        let g: Vec<u64> = (0..3).map(|_| r.gauss().to_bits()).collect();
        assert_eq!(
            g,
            [
                13_808_471_299_415_458_742,
                13_836_184_107_170_564_029,
                4_590_985_490_673_004_005
            ]
        );
    }

    #[test]
    fn uniform_and_gauss_have_the_right_moments() {
        let mut r = Random::new(42);
        let u: Vec<f64> = (0..100_000).map(|_| r.uniform()).collect();
        assert!(u.iter().all(|x| (0.0..1.0).contains(x)));
        let (m, s) = mean_sigma(&u).expect("values");
        assert!((m - 0.5).abs() < 0.005, "{m}");
        assert!((s - (1.0_f64 / 12.0).sqrt()).abs() < 0.005, "{s}");
        let g: Vec<f64> = (0..100_000).map(|_| r.gauss()).collect();
        let (m, s) = mean_sigma(&g).expect("values");
        assert!(m.abs() < 0.01, "{m}");
        assert!((s - 1.0).abs() < 0.01, "{s}");
    }

    #[test]
    fn mean_sigma_of_few_values() {
        assert_eq!(mean_sigma(&[]), None);
        assert_eq!(mean_sigma(&[3.0]), Some((3.0, 0.0)));
        assert_eq!(mean_sigma(&[1.0, 3.0]), Some((2.0, 2.0_f64.sqrt())));
    }
}
