// SPDX-License-Identifier: MIT
// Double-precision e^x. Port of math/exp.c, ARM Optimized Routines v24.01.
// Copyright (c) 2018-2019, Arm Limited. Licence: see `mod.rs`.

use super::data::{
    EXP_C2 as C2, EXP_C3 as C3, EXP_C4 as C4, EXP_C5 as C5, EXP_INV_LN2_N as INV_LN2_N,
    EXP_NEG_LN2_HI_N as NEG_LN2_HI_N, EXP_NEG_LN2_LO_N as NEG_LN2_LO_N, EXP_SHIFT as SHIFT,
    EXP_TAB as T,
};
use super::{asdouble, asuint64, math_oflow, math_uflow, top12};

pub(crate) const TABLE_BITS: u32 = 7;
const N: u64 = 1 << TABLE_BITS;

/// Results that may overflow or underflow: `scale * (1 + tmp)` without
/// intermediate rounding. `sbits` holds scale with an exponent that may have
/// overflowed into the sign bit; `ki` is the k of the argument reduction.
#[cold]
#[inline(never)]
pub(crate) fn specialcase(tmp: f64, sbits: u64, ki: u64) -> f64 {
    if ki & 0x8000_0000 == 0 {
        // k > 0, the exponent of scale might have overflowed by <= 460.
        let sbits = sbits.wrapping_sub(1009u64 << 52);
        let scale = asdouble(sbits);
        return f64::from_bits(0x7f00_0000_0000_0000) * (scale + scale * tmp); // 0x1p1009
    }
    // k < 0, need special care in the subnormal range.
    let sbits = sbits.wrapping_add(1022u64 << 52);
    // Note: sbits is signed scale.
    let scale = asdouble(sbits);
    let mut y = scale + scale * tmp;
    if y.abs() < 1.0 {
        // Round y to the right precision before scaling it into the subnormal
        // range to avoid double rounding.
        let one = if y < 0.0 { -1.0 } else { 1.0 };
        let mut lo = scale - y + scale * tmp;
        let hi = one + y;
        lo = one - hi + y + lo;
        y = (hi + lo) - one;
        // Fix the sign of 0.
        if y == 0.0 {
            y = asdouble(sbits & 0x8000_0000_0000_0000);
        }
    }
    f64::from_bits(0x0010_0000_0000_0000) * y // 0x1p-1022
}

/// Computes `sign * exp(x + xtail)` where `|xtail| < 2^-8/N` and
/// `|xtail| <= |x|`. `sign_bias` is `SIGN_BIAS` or 0 and sets the sign.
#[inline(always)]
pub(crate) fn exp_inline(x: f64, xtail: f64, sign_bias: u32) -> f64 {
    let mut abstop = top12(x) & 0x7ff;
    if abstop.wrapping_sub(top12(f64::from_bits(0x3c90_0000_0000_0000)))
        >= top12(512.0).wrapping_sub(top12(f64::from_bits(0x3c90_0000_0000_0000)))
    {
        if abstop.wrapping_sub(top12(f64::from_bits(0x3c90_0000_0000_0000))) >= 0x8000_0000 {
            // Avoid spurious underflow for tiny x. Note: 0 is common input.
            let one = 1.0 + x;
            return if sign_bias != 0 { -one } else { one };
        }
        if abstop >= top12(1024.0) {
            if asuint64(x) == asuint64(f64::NEG_INFINITY) {
                return if sign_bias != 0 { -0.0 } else { 0.0 };
            }
            if abstop >= top12(f64::INFINITY) {
                return 1.0 + x;
            }
            if asuint64(x) >> 63 != 0 {
                return math_uflow(sign_bias);
            }
            return math_oflow(sign_bias);
        }
        // Large x is special cased below.
        abstop = 0;
    }
    // exp(x) = 2^(k/N) * exp(r), with exp(r) in [2^(-1/2N),2^(1/2N)].
    // x = ln2/N*k + r, with int k and r in [-ln2/2N, ln2/2N].
    let z = INV_LN2_N * x;
    // z - kd is in [-1, 1] in non-nearest rounding modes.
    let mut kd = z + SHIFT;
    let ki = asuint64(kd);
    kd -= SHIFT;
    let mut r = x + kd * NEG_LN2_HI_N + kd * NEG_LN2_LO_N;
    // The code assumes 2^-200 < |xtail| < 2^-8/N.
    r += xtail;
    // 2^(k/N) ~= scale * (1 + tail).
    let idx = (2 * (ki % N)) as usize;
    let top = ki.wrapping_add(u64::from(sign_bias)) << (52 - TABLE_BITS);
    let tail = asdouble(T[idx]);
    // This is only a valid scale when -1023*N < k < 1024*N.
    let sbits = T[idx + 1].wrapping_add(top);
    // exp(x) = 2^(k/N) * exp(r) ~= scale + scale * (tail + exp(r) - 1).
    let r2 = r * r;
    // Without fma the worst case error is 0.25/N ulp larger.
    // Worst case error is less than 0.5+1.11/N+(abs poly error * 2^53) ulp.
    let tmp = tail + r + r2 * (C2 + r * C3) + r2 * r2 * (C4 + r * C5);
    if abstop == 0 {
        return specialcase(tmp, sbits, ki);
    }
    let scale = asdouble(sbits);
    // Note: tmp == 0 or |tmp| > 2^-200 and scale > 2^-739, so there is no
    // spurious underflow here even without fma.
    scale + scale * tmp
}

/// e^x, at most 0.511 ulp (upstream bound without FMA).
#[inline]
pub(crate) fn exp(x: f64) -> f64 {
    exp_inline(x, 0.0, 0)
}
