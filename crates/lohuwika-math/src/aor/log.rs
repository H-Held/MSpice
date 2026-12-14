// SPDX-License-Identifier: MIT
// Double-precision log(x). Port of math/log.c, ARM Optimized Routines v24.01.
// Copyright (c) 2018-2019, Arm Limited. Licence: see `mod.rs`.

use super::data::{
    LOG_A as A, LOG_B as B, LOG_LN2_HI as LN2_HI, LOG_LN2_LO as LN2_LO, LOG_TAB as T,
    LOG_TAB2 as T2,
};
use super::{asdouble, asuint64, math_invalid};

const TABLE_BITS: u32 = 7;
const N: u64 = 1 << TABLE_BITS;
const OFF: u64 = 0x3fe6_0000_0000_0000;

#[inline]
fn top16(x: f64) -> u32 {
    (asuint64(x) >> 48) as u32
}

/// Natural logarithm, at most 0.52 ulp (upstream bound, N = 128, no FMA).
#[inline]
pub(crate) fn log(x: f64) -> f64 {
    let mut ix = asuint64(x);
    let top = top16(x);
    // LOG_POLY1_ORDER 12.
    const LO: u64 = 0x3fee_0000_0000_0000; // asuint64(1.0 - 0x1p-4)
    const HI: u64 = 0x3ff1_0900_0000_0000; // asuint64(1.0 + 0x1.09p-4)
    if ix.wrapping_sub(LO) < HI - LO {
        // Handle close to 1.0 inputs separately.
        // Fix sign of zero with downward rounding when x==1.
        if ix == asuint64(1.0) {
            return 0.0;
        }
        let r = x - 1.0;
        let r2 = r * r;
        let r3 = r * r2;
        let mut y = r3
            * (B[1]
                + r * B[2]
                + r2 * B[3]
                + r3 * (B[4]
                    + r * B[5]
                    + r2 * B[6]
                    + r3 * (B[7] + r * B[8] + r2 * B[9] + r3 * B[10])));
        // Worst-case error is around 0.507 ULP (N > 64).
        let mut w = r * f64::from_bits(0x41a0_0000_0000_0000); // 0x1p27
        let rhi = r + w - w;
        let rlo = r - rhi;
        w = rhi * rhi * B[0]; // B[0] == -0.5.
        let hi = r + w;
        let mut lo = r - hi + w;
        lo += B[0] * rlo * (rhi + r);
        y += lo;
        y += hi;
        return y;
    }
    if top.wrapping_sub(0x0010) >= 0x7ff0 - 0x0010 {
        // x < 0x1p-1022 or inf or nan.
        if ix.wrapping_mul(2) == 0 {
            return f64::NEG_INFINITY;
        }
        if ix == asuint64(f64::INFINITY) {
            // log(inf) == inf.
            return x;
        }
        if (top & 0x8000) != 0 || (top & 0x7ff0) == 0x7ff0 {
            return math_invalid(x);
        }
        // x is subnormal, normalize it.
        ix = asuint64(x * f64::from_bits(0x4330_0000_0000_0000)); // 0x1p52
        ix = ix.wrapping_sub(52u64 << 52);
    }
    // x = 2^k z; where z is in range [OFF,2*OFF) and exact.
    // The range is split into N subintervals.
    // The ith subinterval contains z and c is near its center.
    let tmp = ix.wrapping_sub(OFF);
    let i = ((tmp >> (52 - TABLE_BITS)) % N) as usize;
    let k = (tmp as i64) >> 52; // arithmetic shift
    let iz = ix.wrapping_sub(tmp & (0xfffu64 << 52));
    let (invc, logc) = T[i];
    let z = asdouble(iz);
    // log(x) = log1p(z/c-1) + log(c) + k*Ln2.
    // r ~= z/c - 1, |r| < 1/(2*N).
    // rounding error: 0x1p-55/N + 0x1p-66.
    let (chi, clo) = T2[i];
    let r = (z - chi - clo) * invc;
    let kd = k as f64;
    // hi + lo = r + log(c) + k*Ln2.
    let w = kd * LN2_HI + logc;
    let hi = w + r;
    let lo = w - hi + r + kd * LN2_LO;
    // log(x) = lo + (log1p(r) - r) + hi.
    let r2 = r * r; // rounding error: 0x1p-54/N^2.
    lo + r2 * A[0] + r * r2 * (A[1] + r * A[2] + r2 * (A[3] + r * A[4])) + hi
}
