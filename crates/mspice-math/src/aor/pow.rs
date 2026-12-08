// SPDX-License-Identifier: MIT
// Double-precision x^y. Port of math/pow.c, ARM Optimized Routines v24.01.
// Copyright (c) 2018-2020, Arm Limited. Licence: see `mod.rs`.

use super::data::{POW_A as A, POW_LN2_HI as LN2_HI, POW_LN2_LO as LN2_LO, POW_TAB as T};
use super::exp::{exp_inline, TABLE_BITS as EXP_TABLE_BITS};
use super::{asdouble, asuint64, math_invalid, math_oflow, math_uflow, top12};

const TABLE_BITS: u32 = 7;
const N: u64 = 1 << TABLE_BITS;
const OFF: u64 = 0x3fe6_9555_0000_0000;
const SIGN_BIAS: u32 = 0x800 << EXP_TABLE_BITS;

/// Computes `y + tail = log(x)` where the rounded result is y and tail has
/// about 15 bits more precision. `ix` is the bit representation of x,
/// normalized in the subnormal range using the sign bit for the exponent.
#[inline(always)]
fn log_inline(ix: u64) -> (f64, f64) {
    // x = 2^k z; where z is in range [OFF,2*OFF) and exact.
    let tmp = ix.wrapping_sub(OFF);
    let i = ((tmp >> (52 - TABLE_BITS)) % N) as usize;
    let k = (tmp as i64) >> 52; // arithmetic shift
    let iz = ix.wrapping_sub(tmp & (0xfffu64 << 52));
    let z = asdouble(iz);
    let kd = k as f64;
    // log(x) = k*Ln2 + log(c) + log1p(z/c-1).
    let (invc, logc, logctail) = T[i];
    // Split z such that rhi, rlo and rhi*rhi are exact and |rlo| <= |r|.
    let zhi = asdouble(iz.wrapping_add(1u64 << 31) & (u64::MAX << 32));
    let zlo = z - zhi;
    let rhi = zhi * invc - 1.0;
    let rlo = zlo * invc;
    let r = rhi + rlo;
    // k*Ln2 + log(c) + r.
    let t1 = kd * LN2_HI + logc;
    let t2 = t1 + r;
    let lo1 = kd * LN2_LO + logctail;
    let lo2 = t1 - t2 + r;
    // Evaluation is optimized assuming superscalar pipelined execution.
    let ar = A[0] * r; // A[0] = -0.5.
    let ar2 = r * ar;
    let ar3 = r * ar2;
    // k*Ln2 + log(c) + r + A[0]*r*r.
    let arhi = A[0] * rhi;
    let arhi2 = rhi * arhi;
    let hi = t2 + arhi2;
    let lo3 = rlo * (ar + arhi);
    let lo4 = t2 - hi + arhi2;
    // p = log1p(r) - r - A[0]*r*r.
    let p = ar3 * (A[1] + r * A[2] + ar2 * (A[3] + r * A[4] + ar2 * (A[5] + r * A[6])));
    let lo = lo1 + lo2 + lo3 + lo4 + p;
    let y = hi + lo;
    (y, hi - y + lo)
}

/// Returns 0 if not int, 1 if odd int, 2 if even int. The argument is the
/// bit representation of a non-zero finite floating-point value.
#[inline]
fn checkint(iy: u64) -> i32 {
    let e = (iy >> 52 & 0x7ff) as i32;
    if e < 0x3ff {
        return 0;
    }
    if e > 0x3ff + 52 {
        return 2;
    }
    if iy & ((1u64 << (0x3ff + 52 - e)) - 1) != 0 {
        return 0;
    }
    if iy & (1u64 << (0x3ff + 52 - e)) != 0 {
        return 1;
    }
    2
}

/// Returns true if input is the bit representation of 0, infinity or nan.
#[inline]
fn zeroinfnan(i: u64) -> bool {
    i.wrapping_mul(2).wrapping_sub(1) >= (2 * asuint64(f64::INFINITY)).wrapping_sub(1)
}

/// x^y, at most 0.52 ulp (upstream bound without FMA: 0.54).
#[inline]
pub(crate) fn pow(x: f64, y: f64) -> f64 {
    let mut sign_bias: u32 = 0;
    let mut ix = asuint64(x);
    let iy = asuint64(y);
    let mut topx = top12(x);
    let topy = top12(y);
    if topx.wrapping_sub(0x001) >= 0x7ff - 0x001
        || (topy & 0x7ff).wrapping_sub(0x3be) >= 0x43e - 0x3be
    {
        // Note: if |y| > 1075 * ln2 * 2^53 ~= 0x1.749p62 then pow(x,y) = inf/0
        // and if |y| < 2^-54 / 1075 ~= 0x1.e7b6p-65 then pow(x,y) = +-1.
        // Special cases: (x < 0x1p-126 or inf or nan) or
        // (|y| < 0x1p-65 or |y| >= 0x1p63 or nan).
        if zeroinfnan(iy) {
            if iy.wrapping_mul(2) == 0 {
                return 1.0;
            }
            if ix == asuint64(1.0) {
                return 1.0;
            }
            if ix.wrapping_mul(2) > 2 * asuint64(f64::INFINITY)
                || iy.wrapping_mul(2) > 2 * asuint64(f64::INFINITY)
            {
                return x + y;
            }
            if ix.wrapping_mul(2) == 2 * asuint64(1.0) {
                return 1.0;
            }
            if (ix.wrapping_mul(2) < 2 * asuint64(1.0)) == (iy >> 63 == 0) {
                return 0.0; // |x|<1 && y==inf or |x|>1 && y==-inf.
            }
            return y * y;
        }
        if zeroinfnan(ix) {
            let mut x2 = x * x;
            if ix >> 63 != 0 && checkint(iy) == 1 {
                x2 = -x2;
            }
            return if iy >> 63 != 0 { 1.0 / x2 } else { x2 };
        }
        // Here x and y are non-zero finite.
        if ix >> 63 != 0 {
            // Finite x < 0.
            let yint = checkint(iy);
            if yint == 0 {
                return math_invalid(x);
            }
            if yint == 1 {
                sign_bias = SIGN_BIAS;
            }
            ix &= 0x7fff_ffff_ffff_ffff;
            topx &= 0x7ff;
        }
        if (topy & 0x7ff).wrapping_sub(0x3be) >= 0x43e - 0x3be {
            // Note: sign_bias == 0 here because y is not odd.
            if ix == asuint64(1.0) {
                return 1.0;
            }
            if (topy & 0x7ff) < 0x3be {
                // |y| < 2^-65, x^y ~= 1 + y*log(x).
                return if ix > asuint64(1.0) { 1.0 + y } else { 1.0 - y };
            }
            return if (ix > asuint64(1.0)) == (topy < 0x800) {
                math_oflow(0)
            } else {
                math_uflow(0)
            };
        }
        if topx == 0 {
            // Normalize subnormal x so exponent becomes negative.
            ix = asuint64(x * f64::from_bits(0x4330_0000_0000_0000)); // 0x1p52
            ix &= 0x7fff_ffff_ffff_ffff;
            ix = ix.wrapping_sub(52u64 << 52);
        }
    }
    let (hi, lo) = log_inline(ix);
    let yhi = asdouble(iy & (u64::MAX << 27));
    let ylo = y - yhi;
    let lhi = asdouble(asuint64(hi) & (u64::MAX << 27));
    let llo = hi - lhi + lo;
    let ehi = yhi * lhi;
    let elo = ylo * lhi + y * llo; // |elo| < |ehi| * 2^-25.
    exp_inline(ehi, elo, sign_bias)
}
