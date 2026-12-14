// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! C ABI of `lohuwika-math` for the C++ golden generator (LoHuWiKa#009 R4). Exports
//! `lohuwika_math_<name>`; `gen/math_override.cpp` maps the C library names (`exp`, `log`,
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
            lohuwika_math::$f(x)
        }
    )*};
}

export1! {
    lohuwika_math_exp => exp,
    lohuwika_math_log => ln,
    lohuwika_math_log1p => ln_1p,
    lohuwika_math_sin => sin,
    lohuwika_math_cos => cos,
    lohuwika_math_atan => atan,
    lohuwika_math_tanh => tanh,
    lohuwika_math_sinh => sinh,
    lohuwika_math_cosh => cosh,
    lohuwika_math_cbrt => cbrt,
}

/// `pow(x, y)`.
#[no_mangle]
pub extern "C" fn lohuwika_math_pow(x: f64, y: f64) -> f64 {
    lohuwika_math::powf(x, y)
}
