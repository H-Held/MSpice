// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/dual_test.cpp (ctest `dual_numbers`): `Dual<N>` gradients against central
//! finite differences at 20 points per operation (std::mt19937 seed 1), with the C++ tolerances
//! (relative 1e-7, absolute where the gradient is small).
#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for independent reference values, not for engine input
#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::too_many_lines)]

mod support;

use lohuwika_core::dual::{make_variable, Dual, Scalar};
use std::cell::Cell;
use support::{uniform_real, Mt19937};

thread_local! {
    static FAILURES: Cell<u32> = const { Cell::new(0) };
    static CHECKS: Cell<u32> = const { Cell::new(0) };
}

fn compare(name: &str, x: f64, g: f64, fd: f64) {
    CHECKS.with(|c| c.set(c.get() + 1));
    let err = (g - fd).abs();
    let scale = g.abs().max(1.0);
    if err.is_nan() || err >= 1e-7 * scale {
        FAILURES.with(|c| c.set(c.get() + 1));
        println!("FAIL {name:<14} x={x:.6e} grad={g:.12e} fd={fd:.12e} err={err:.3e}");
    }
}

fn step_h(x: f64) -> f64 {
    1e-6 * x.abs().max(1.0)
}

/// Check a unary function over 20 points from `[lo, hi]`.
fn check1(name: &str, lo: f64, hi: f64, f: impl Fn(f64) -> f64, g: impl Fn(Dual<1>) -> Dual<1>) {
    let mut rng = Mt19937::new(1);
    for _ in 0..20 {
        let x = uniform_real(&mut rng, lo, hi);
        let r = g(make_variable::<1>(x, 0));
        let fx = f(x);
        assert!(
            (r.v - fx).abs() <= 1e-12 * fx.abs().max(1.0),
            "FAIL {name} value mismatch at x={x}"
        );
        let h = step_h(x);
        compare(name, x, r.d[0], (f(x + h) - f(x - h)) / (2.0 * h));
    }
}

/// Check a binary function over 20 points from `[lo0,hi0] x [lo1,hi1]`.
fn check2(
    name: &str,
    (lo0, hi0): (f64, f64),
    (lo1, hi1): (f64, f64),
    f: impl Fn(f64, f64) -> f64,
    g: impl Fn(Dual<2>, Dual<2>) -> Dual<2>,
) {
    let mut rng = Mt19937::new(1);
    for _ in 0..20 {
        let x = uniform_real(&mut rng, lo0, hi0);
        let y = uniform_real(&mut rng, lo1, hi1);
        let r = g(make_variable::<2>(x, 0), make_variable::<2>(y, 1));
        let fx = f(x, y);
        assert!(
            (r.v - fx).abs() <= 1e-12 * fx.abs().max(1.0),
            "FAIL {name} value mismatch at ({x}, {y})"
        );
        let hx = step_h(x);
        let hy = step_h(y);
        compare(
            &format!("{name}/dx"),
            x,
            r.d[0],
            (f(x + hx, y) - f(x - hx, y)) / (2.0 * hx),
        );
        compare(
            &format!("{name}/dy"),
            y,
            r.d[1],
            (f(x, y + hy) - f(x, y - hy)) / (2.0 * hy),
        );
    }
}

/// Local smooth helpers (the C++ templates), written on any `Scalar`.
fn smax0<S: Scalar>(x: S, w: f64) -> S {
    (x + (x * x + w * w).sqrt()) * 0.5
}
fn smin<S: Scalar>(x: S, y: S, w: f64) -> S {
    (x + y - ((x - y) * (x - y) + w * w).sqrt()) * 0.5
}
fn step<S: Scalar>(x: S, w: f64) -> S {
    ((x / w).tanh() + 1.0) * 0.5
}
fn softplus<S: Scalar>(x: S) -> S {
    x.max(S::from(0.0)) + (-x.abs()).exp().ln_1p()
}

#[test]
fn dual_gradients_match_finite_differences() {
    // Arithmetic Dual (x) Dual.
    check2("add", (-5.0, 5.0), (-5.0, 5.0), |a, b| a + b, |a, b| a + b);
    check2("sub", (-5.0, 5.0), (-5.0, 5.0), |a, b| a - b, |a, b| a - b);
    check2("mul", (-5.0, 5.0), (-5.0, 5.0), |a, b| a * b, |a, b| a * b);
    check2("div", (-5.0, 5.0), (0.5, 5.0), |a, b| a / b, |a, b| a / b);
    // Arithmetic Dual (x) double, both orders.
    check1("add_d", -5.0, 5.0, |a| a + 2.5, |a| a + 2.5);
    check1("d_add", -5.0, 5.0, |a| 2.5 + a, |a| 2.5 + a);
    check1("sub_d", -5.0, 5.0, |a| a - 2.5, |a| a - 2.5);
    check1("d_sub", -5.0, 5.0, |a| 2.5 - a, |a| 2.5 - a);
    check1("mul_d", -5.0, 5.0, |a| a * 2.5, |a| a * 2.5);
    check1("d_mul", -5.0, 5.0, |a| 2.5 * a, |a| 2.5 * a);
    check1("div_d", -5.0, 5.0, |a| a / 2.5, |a| a / 2.5);
    check1("d_div", 0.5, 5.0, |a| 2.5 / a, |a| 2.5 / a);
    check1("neg", -5.0, 5.0, |a| -a, |a| -a);
    // Compound assignment.
    check2(
        "compound",
        (-3.0, 3.0),
        (0.5, 3.0),
        |a, b| {
            let mut r = a;
            r += b;
            r *= a;
            r -= b;
            r /= b;
            r
        },
        |a, b| {
            let mut r = a;
            r += b;
            r *= a;
            r -= b;
            r /= b;
            r
        },
    );
    // Elementary functions.
    check1("exp", -5.0, 5.0, |a| a.exp(), |a| a.exp());
    check1("log", 0.1, 10.0, |a| a.ln(), |a| a.ln());
    check1("log1p", -0.9, 10.0, |a| a.ln_1p(), |a| a.ln_1p());
    check1("tanh", -3.0, 3.0, |a| a.tanh(), |a| a.tanh());
    check1("sqrt", 0.1, 10.0, |a| a.sqrt(), |a| a.sqrt());
    check1("pow_d", 0.1, 5.0, |a| a.powf(2.7), |a| a.powf(2.7));
    check1("pow_int", -3.0, 3.0, |a| a.powf(3.0), |a| a.powf(3.0));
    check2(
        "pow_dual",
        (0.2, 4.0),
        (-2.0, 2.0),
        |a, b| a.powf(b),
        |a, b| a.pow(b),
    );
    check1("abs", -5.0, 5.0, |a| a.abs(), |a| a.abs());
    // Smooth functions and piecewise constants.
    check1("sin", -5.0, 5.0, |a| a.sin(), |a| a.sin());
    check1("cos", -5.0, 5.0, |a| a.cos(), |a| a.cos());
    check1("atan", -5.0, 5.0, |a| a.atan(), |a| a.atan());
    check1("sinh", -3.0, 3.0, |a| a.sinh(), |a| a.sinh());
    check1("cosh", -3.0, 3.0, |a| a.cosh(), |a| a.cosh());
    check1("floor", 0.1, 0.9, |a| a.floor(), |a| a.floor());
    check1("ceil", 0.1, 0.9, |a| a.ceil(), |a| a.ceil());
    // Branch selection via value.
    check2(
        "min",
        (-5.0, 5.0),
        (-5.0, 5.0),
        |a, b| a.min(b),
        |a, b| a.min(b),
    );
    check2(
        "max",
        (-5.0, 5.0),
        (-5.0, 5.0),
        |a, b| a.max(b),
        |a, b| a.max(b),
    );
    check1(
        "min_d",
        -5.0,
        5.0,
        |a| a.min(0.7),
        |a| a.min(Dual::from(0.7)),
    );
    check1(
        "max_d",
        -5.0,
        5.0,
        |a| a.max(0.7),
        |a| a.max(Dual::from(0.7)),
    );
    check1(
        "clamp",
        -5.0,
        5.0,
        |a| a.clamp(-2.0, 2.0),
        |a| a.clamp(Dual::from(-2.0), Dual::from(2.0)),
    );
    check2(
        "clamp_dual",
        (-5.0, 5.0),
        (0.5, 4.0),
        |a, b| a.clamp(-b, b),
        |a, b| a.clamp(-b, b),
    );
    // Smooth model helpers.
    check1("step", -1.0, 1.0, |a| step(a, 0.2), |a| step(a, 0.2));
    check1(
        "step_w05",
        -2.0,
        2.0,
        |a| step(a - 0.3, 0.5),
        |a| step(a - 0.3, 0.5),
    );
    check1("smax0", -2.0, 2.0, |a| smax0(a, 0.1), |a| smax0(a, 0.1));
    check1("smax0_w1", -5.0, 5.0, |a| smax0(a, 1.0), |a| smax0(a, 1.0));
    check2(
        "smin",
        (-2.0, 2.0),
        (-2.0, 2.0),
        |a, b| smin(a, b, 0.1),
        |a, b| smin(a, b, 0.1),
    );
    check1("softplus", -5.0, 5.0, softplus, softplus);
    check1(
        "softplus50",
        -0.2,
        0.2,
        |a| softplus(50.0 * (0.1 - a)) / 50.0,
        |a| softplus((a * -1.0 + 0.1) * 50.0) / 50.0,
    );
    // Mixed expression as used by behavioural models (current-limit fold-back).
    let foldback = |a: f64, b: f64| 0.4 * b / (b + smax0(a - b, 0.2)) + step(a, 0.3) * softplus(b);
    check2("foldback", (-1.0, 3.0), (0.5, 2.0), foldback, |a, b| {
        b * 0.4 / (b + smax0(a - b, 0.2)) + step(a, 0.3) * softplus(b)
    });
    let fails = FAILURES.with(Cell::get);
    let checks = CHECKS.with(Cell::get);
    println!("dual_numbers: {checks} checks, {fails} failures");
    assert_eq!(fails, 0);
    assert!(checks > 0);
}

#[test]
fn dual_comparisons_use_value_only() {
    let a = make_variable::<1>(1.0, 0);
    let b = Dual::<1>::constant(2.0);
    assert!(a < b);
    assert!(b > a);
    assert!(a <= b);
    assert!(b >= a);
    assert_ne!(a, b);
    assert_eq!(a, a);
    assert!(a < 1.5);
    assert!(a <= 1.0);
    assert_eq!(a.value(), 1.0);
}
