// SPDX-License-Identifier: MIT
//
// Port of rust-lang/libm 0.2.11 (git cdbf42389e40e15350745cc29e86cd5d93cb2a76),
// files src/math/{sin,cos,k_sin,k_cos,rem_pio2,rem_pio2_large,atan,tanh,sinh,
// cosh,expm1,expo2,log1p,cbrt,scalbn}.rs. LoHuWiKa changes: tests and
// `no_panic` attributes removed; `i!` indexes with bounds checks (no unsafe);
// `k_expo2` merged into `expo2`; no panicking branch in `rem_pio2_large`;
// `force_eval!` drops its value (no exception flags); x86 code for CPUs
// without SSE2 removed;
// `floor` and `fabs` local. The algorithms and constants are unchanged.
// The original copyright notices stay in every file.
//
// Licence of rust-lang/libm (MIT part, full text):
//
//   Copyright (c) 2018 Jorge Aparicio
//
//   Portions of this software are derived from third-party works licensed
//   under terms compatible with the above MIT license:
//
//   * musl libc https://www.musl-libc.org/. This library contains the
//     following copyright:
//
//         Copyright © 2005-2020 Rich Felker, et al.
//
//   The musl libc COPYRIGHT file also includes the following notice relevant
//   to math portions of the library:
//
//   Much of the math library code (src/math/* and src/complex/*) is
//   Copyright © 1993,2004 Sun Microsystems or
//   Copyright © 2003-2011 David Schultz or
//   Copyright © 2003-2009 Steven G. Kargl or
//   Copyright © 2003-2009 Bruce D. Evans or
//   Copyright © 2008 Stephen L. Moshier or
//   Copyright © 2017-2018 Arm Limited
//   and labelled as such in comments in the individual source files. All
//   have been licensed under extremely permissive terms.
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

// Ported code keeps its style and constants as written upstream.
#![allow(clippy::all, clippy::pedantic, unused_parens, non_upper_case_globals)]

/// Array access with bounds check (upstream: `get_unchecked` in release).
macro_rules! i {
    ($array:expr, $index:expr) => {
        $array[$index]
    };
    ($array:expr, $index:expr, = , $rhs:expr) => {
        $array[$index] = $rhs;
    };
    ($array:expr, $index:expr, -= , $rhs:expr) => {
        $array[$index] -= $rhs;
    };
    ($array:expr, $index:expr, += , $rhs:expr) => {
        $array[$index] += $rhs;
    };
    ($array:expr, $index:expr, &= , $rhs:expr) => {
        $array[$index] &= $rhs;
    };
    ($array:expr, $index:expr, == , $rhs:expr) => {
        $array[$index] == $rhs
    };
}

/// Upstream forces evaluation to raise floating-point exception flags.
/// LoHuWiKa does not read the flags, so the value is dropped.
macro_rules! force_eval {
    ($e:expr) => {
        let _ = $e;
    };
}

/// Integer division (upstream: unchecked division in some builds).
macro_rules! div {
    ($a:expr, $b:expr) => {
        $a / $b
    };
}

mod atan;
mod cbrt;
mod cos;
mod cosh;
mod expm1;
mod expo2;
mod k_cos;
mod k_sin;
mod log1p;
mod rem_pio2;
mod rem_pio2_large;
mod scalbn;
mod sin;
mod sinh;
mod tanh;

pub(crate) use atan::atan;
pub(crate) use cbrt::cbrt;
pub(crate) use cos::cos;
pub(crate) use cosh::cosh;
pub(crate) use log1p::log1p;
pub(crate) use sin::sin;
pub(crate) use sinh::sinh;
pub(crate) use tanh::tanh;

use crate::aor::exp;
use expm1::expm1;
use expo2::expo2;
use k_cos::k_cos;
use k_sin::k_sin;
use rem_pio2::rem_pio2;
use rem_pio2_large::rem_pio2_large;
use scalbn::scalbn;

#[inline]
fn fabs(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & (u64::MAX / 2))
}

/// Exact for every input, same bits everywhere (IEEE 754 operation).
#[inline]
fn floor(x: f64) -> f64 {
    x.floor()
}

/// sin of `n * pi/2 + y` from `s = sin(y)`, `c = cos(y)`: quadrant 0: s,
/// 1: c, 2: -s, 3: -c. Sign by bit operation, no branch (LoHuWiKa).
#[inline(always)]
fn quadrant(n: i32, s: f64, c: f64) -> f64 {
    let v = if n & 1 == 0 { s } else { c };
    f64::from_bits(v.to_bits() ^ ((((n as u32) >> 1) & 1) as u64) << 63)
}

#[inline]
fn combine_words(hi: u32, lo: u32) -> f64 {
    f64::from_bits((u64::from(hi) << 32) | u64::from(lo))
}
