// SPDX-License-Identifier: MIT
//
// Port of ARM Optimized Routines v24.01 (tag v24.01), files math/exp.c,
// math/log.c, math/pow.c and their data files, to Rust. Configuration: no
// FMA (`HAVE_FAST_FMA` 0), no `TOINT_INTRINSICS`, round to nearest
// (`WANT_ROUNDING` 1), no errno and no exception flags. LoHuWiKa changes: the
// FMA branches are removed, so the result bits do not depend on the CPU.
// Upstream licence: "MIT OR Apache-2.0 WITH LLVM-exception"; LoHuWiKa uses it
// under MIT. Full text:
//
//   MIT License
//
//   Copyright (c) 1999-2022, Arm Limited.
//
//   Permission is hereby granted, free of charge, to any person obtaining a
//   copy of this software and associated documentation files (the
//   "Software"), to deal in the Software without restriction, including
//   without limitation the rights to use, copy, modify, merge, publish,
//   distribute, sublicense, and/or sell copies of the Software, and to permit
//   persons to whom the Software is furnished to do so, subject to the
//   following conditions:
//
//   The above copyright notice and this permission notice shall be included
//   in all copies or substantial portions of the Software.
//
//   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//   OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
//   MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN
//   NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
//   DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
//   OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE
//   USE OR OTHER DEALINGS IN THE SOFTWARE.

// Ported code keeps the upstream names, casts and constants.
#![allow(clippy::all, clippy::pedantic)]

mod data;
mod exp;
mod log;
mod pow;

pub(crate) use exp::exp;
pub(crate) use log::log;
pub(crate) use pow::pow;

#[inline]
fn asuint64(x: f64) -> u64 {
    x.to_bits()
}

#[inline]
fn asdouble(i: u64) -> f64 {
    f64::from_bits(i)
}

/// Top 12 bits of a double (sign and exponent bits).
#[inline]
fn top12(x: f64) -> u32 {
    (asuint64(x) >> 52) as u32
}

/// Overflow result with the given sign (upstream `__math_oflow`).
#[inline]
fn math_oflow(sign: u32) -> f64 {
    if sign != 0 {
        f64::NEG_INFINITY
    } else {
        f64::INFINITY
    }
}

/// Underflow result with the given sign (upstream `__math_uflow`).
#[inline]
fn math_uflow(sign: u32) -> f64 {
    if sign != 0 {
        -0.0
    } else {
        0.0
    }
}

/// Invalid input (upstream `__math_invalid`): NaN.
#[inline]
fn math_invalid(x: f64) -> f64 {
    (x - x) / (x - x)
}
