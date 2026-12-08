// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! C ABI of `mspice-math` for the C++ golden generator (MSpice#009 R4). Exports
//! `mspice_math_<name>`; `gen/math_override.cpp` maps the C library names (`exp`, `log`,
//! ...) to them at link time, so the C++ engine of `759ab38` uses the same maths as the Rust
//! engine without a change of its sources.
//!
//! C ABI module (AGENTS.md): `#[no_mangle]` is the only reason for `unsafe_code` here; the
//! functions contain no `unsafe` operation.
#![allow(unsafe_code)]

macro_rules! export1 {
    ($($c:ident => $f:ident),* $(,)?) => {$(
        #[no_mangle]
        pub extern "C" fn $c(x: f64) -> f64 {
            mspice_math::$f(x)
        }
    )*};
}

export1! {
    mspice_math_exp => exp,
    mspice_math_log => ln,
    mspice_math_log1p => ln_1p,
    mspice_math_sin => sin,
    mspice_math_cos => cos,
    mspice_math_atan => atan,
    mspice_math_tanh => tanh,
    mspice_math_sinh => sinh,
    mspice_math_cosh => cosh,
    mspice_math_cbrt => cbrt,
}

/// `pow(x, y)`.
#[no_mangle]
pub extern "C" fn mspice_math_pow(x: f64, y: f64) -> f64 {
    mspice_math::powf(x, y)
}
