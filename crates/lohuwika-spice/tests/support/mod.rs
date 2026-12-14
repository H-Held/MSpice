// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Test support: the random sequences of the C++ tests.
//!
//! The C++ tests use `std::mt19937` and `std::uniform_real_distribution<double>` from
//! libstdc++. Both are reproduced here so that the random points are the same.

/// `std::mt19937` (32-bit Mersenne twister, seeded as `std::mt19937(seed)`).
pub struct Mt19937 {
    state: [u32; 624],
    index: usize,
}

impl Mt19937 {
    /// Seed as `std::mt19937(seed)`.
    pub fn new(seed: u32) -> Self {
        let mut state = [0u32; 624];
        state[0] = seed;
        for i in 1..624 {
            let prev = state[i - 1];
            state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        Self { state, index: 624 }
    }

    fn twist(&mut self) {
        for i in 0..624 {
            let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % 624] & 0x7fff_ffff);
            let mut v = self.state[(i + 397) % 624] ^ (y >> 1);
            if y & 1 != 0 {
                v ^= 0x9908_b0df;
            }
            self.state[i] = v;
        }
        self.index = 0;
    }

    /// Next 32-bit output (same as `std::mt19937::operator()`).
    pub fn next_u32(&mut self) -> u32 {
        if self.index >= 624 {
            self.twist();
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }
}

/// `std::uniform_real_distribution<double>(a, b)(rng)` as libstdc++ computes it:
/// `generate_canonical` with 53 bits from two 32-bit draws, then `u * (b - a) + a`.
pub fn uniform_real(rng: &mut Mt19937, a: f64, b: f64) -> f64 {
    let two32 = 4_294_967_296.0_f64;
    let g1 = f64::from(rng.next_u32());
    let g2 = f64::from(rng.next_u32());
    let sum = g1 + g2 * two32;
    let mut u = sum / (two32 * two32);
    if u >= 1.0 {
        u = 1.0 - f64::EPSILON / 2.0;
    }
    u * (b - a) + a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_output_of_default_seed_matches_standard() {
        // std::mt19937 with default seed 5489: the first output is 3499211612.
        let mut rng = Mt19937::new(5489);
        assert_eq!(rng.next_u32(), 3_499_211_612);
    }
}
