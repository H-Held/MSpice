// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! R2: special values of `rd.md` ("Edge cases and errors"). Zeros and
//! infinities are compared by bits.

use lohuwika_math::{atan, cbrt, cos, cosh, exp, ln, ln_1p, powf, sin, sinh, tanh};

const INF: f64 = f64::INFINITY;
const NAN: f64 = f64::NAN;

fn same_bits(name: &str, got: f64, expected: f64) {
    assert_eq!(
        got.to_bits(),
        expected.to_bits(),
        "{name}: got {got:e} ({:016x}), expected {expected:e} ({:016x})",
        got.to_bits(),
        expected.to_bits()
    );
}

fn is_nan(name: &str, got: f64) {
    assert!(got.is_nan(), "{name}: got {got:e}, expected NaN");
}

type OneArg = (&'static str, fn(f64) -> f64);

const ONE_ARG: [OneArg; 10] = [
    ("exp", exp),
    ("ln", ln),
    ("ln_1p", ln_1p),
    ("sin", sin),
    ("cos", cos),
    ("atan", atan),
    ("tanh", tanh),
    ("sinh", sinh),
    ("cosh", cosh),
    ("cbrt", cbrt),
];

#[test]
fn signed_zero_is_kept() {
    for (name, f) in [
        ("sin", sin as fn(f64) -> f64),
        ("atan", atan),
        ("tanh", tanh),
        ("sinh", sinh),
        ("cbrt", cbrt),
        ("ln_1p", ln_1p),
    ] {
        same_bits(&format!("{name}(-0)"), f(-0.0), -0.0);
        same_bits(&format!("{name}(+0)"), f(0.0), 0.0);
    }
}

#[test]
fn values_at_zero() {
    same_bits("exp(0)", exp(0.0), 1.0);
    same_bits("exp(-0)", exp(-0.0), 1.0);
    same_bits("cos(0)", cos(0.0), 1.0);
    same_bits("cosh(0)", cosh(0.0), 1.0);
    same_bits("ln(1)", ln(1.0), 0.0);
    same_bits("powf(2, 0)", powf(2.0, 0.0), 1.0);
    same_bits("powf(0, 2)", powf(0.0, 2.0), 0.0);
}

#[test]
fn log_of_zero_is_minus_infinity() {
    same_bits("ln(+0)", ln(0.0), -INF);
    same_bits("ln(-0)", ln(-0.0), -INF);
    same_bits("ln_1p(-1)", ln_1p(-1.0), -INF);
}

#[test]
fn exp_limits() {
    same_bits("exp(710)", exp(710.0), INF);
    same_bits("exp(-746)", exp(-746.0), 0.0);
    same_bits("exp(-745)", exp(-745.0), f64::from_bits(1));
    same_bits("exp(inf)", exp(INF), INF);
    same_bits("exp(-inf)", exp(-INF), 0.0);
}

#[test]
fn infinities() {
    same_bits("ln(inf)", ln(INF), INF);
    same_bits("ln_1p(inf)", ln_1p(INF), INF);
    same_bits("atan(inf)", atan(INF), std::f64::consts::FRAC_PI_2);
    same_bits("atan(-inf)", atan(-INF), -std::f64::consts::FRAC_PI_2);
    same_bits("tanh(inf)", tanh(INF), 1.0);
    same_bits("tanh(-inf)", tanh(-INF), -1.0);
    same_bits("sinh(inf)", sinh(INF), INF);
    same_bits("sinh(-inf)", sinh(-INF), -INF);
    same_bits("cosh(-inf)", cosh(-INF), INF);
    same_bits("cbrt(-inf)", cbrt(-INF), -INF);
    same_bits("powf(inf, 2)", powf(INF, 2.0), INF);
    same_bits("powf(2, -inf)", powf(2.0, -INF), 0.0);
}

#[test]
fn invalid_input_gives_nan() {
    is_nan("ln(-1)", ln(-1.0));
    is_nan("ln(-inf)", ln(-INF));
    is_nan("ln_1p(-1.5)", ln_1p(-1.5));
    is_nan("powf(-2, 0.5)", powf(-2.0, 0.5));
    is_nan("sin(inf)", sin(INF));
    is_nan("sin(-inf)", sin(-INF));
    is_nan("cos(inf)", cos(INF));
    is_nan("cos(-inf)", cos(-INF));
}

#[test]
fn nan_input_gives_nan() {
    for (name, f) in ONE_ARG {
        is_nan(&format!("{name}(NaN)"), f(NAN));
        is_nan(&format!("{name}(-NaN)"), f(-NAN));
    }
    is_nan("powf(NaN, 2)", powf(NAN, 2.0));
    is_nan("powf(2, NaN)", powf(2.0, NAN));
    is_nan("powf(NaN, NaN)", powf(NAN, NAN));
}

#[test]
fn pow_nan_exceptions_give_one() {
    same_bits("powf(NaN, 0)", powf(NAN, 0.0), 1.0);
    same_bits("powf(NaN, -0)", powf(NAN, -0.0), 1.0);
    same_bits("powf(1, NaN)", powf(1.0, NAN), 1.0);
}

#[test]
fn negative_base_with_integer_exponent() {
    same_bits("powf(-2, 3)", powf(-2.0, 3.0), -8.0);
    same_bits("powf(-2, -2)", powf(-2.0, -2.0), 0.25);
    same_bits("powf(-0, -1)", powf(-0.0, -1.0), -INF);
}
