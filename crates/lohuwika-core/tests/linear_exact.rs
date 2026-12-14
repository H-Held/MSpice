// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/linear_exact_test.cpp (ctest `linear_exact`): exact-stepper checks against
//! analytic RC and LC responses and a floating-capacitor band-pass against a trapezoid
//! reference. Tolerances are those of the C++ test.
#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for independent reference values, not for engine input
#![allow(clippy::unwrap_used, clippy::needless_range_loop, clippy::float_cmp)]

use lohuwika_core::sim::linear_exact::{ExactStepper, LinearDae};
use lohuwika_core::sim::linear_solver::{LinearBackend, LinearSolver};
use std::f64::consts::PI;

/// Add a conductance `v` between nodes `a` and `b` (-1 = ground) into row-major `g` (n x n).
fn stamp_g(g: &mut [f64], n: usize, a: isize, b: isize, v: f64) {
    if a >= 0 {
        g[a as usize * n + a as usize] += v;
    }
    if b >= 0 {
        g[b as usize * n + b as usize] += v;
    }
    if a >= 0 && b >= 0 {
        g[a as usize * n + b as usize] -= v;
        g[b as usize * n + a as usize] -= v;
    }
}

/// Ideal voltage source `a(+) b(-)` with branch row `k` driven by input column `col`.
fn stamp_v(d: &mut LinearDae, p: usize, a: isize, b: isize, k: usize, col: usize) {
    let n = d.n;
    if a >= 0 {
        d.g[a as usize * n + k] += 1.0;
        d.g[k * n + a as usize] += 1.0;
    }
    if b >= 0 {
        d.g[b as usize * n + k] -= 1.0;
        d.g[k * n + b as usize] -= 1.0;
    }
    d.b[k * p + col] = 1.0;
}

/// Inductor `a-b` with branch current row `k`: `v_a - v_b - L i' = 0`.
fn stamp_l(d: &mut LinearDae, a: isize, b: isize, k: usize, l: f64) {
    let n = d.n;
    if a >= 0 {
        d.g[a as usize * n + k] += 1.0;
        d.g[k * n + a as usize] -= 1.0;
    }
    if b >= 0 {
        d.g[b as usize * n + k] -= 1.0;
        d.g[k * n + b as usize] += 1.0;
    }
    d.c[k * n + k] = l;
}

/// Empty DAE with `n` unknowns and `p` inputs.
fn make(n: usize, p: usize) -> LinearDae {
    LinearDae {
        n,
        g: vec![0.0; n * n],
        c: vec![0.0; n * n],
        b: vec![0.0; n * p],
    }
}

/// Plain trapezoid reference with linear input interpolation and `sub` sub-steps per `h`.
fn trapezoid_ref(
    d: &LinearDae,
    h: f64,
    sub: usize,
    steps: usize,
    u: impl Fn(f64) -> f64,
    mut x: Vec<f64>,
) -> Vec<Vec<f64>> {
    let n = d.n;
    let s = h / sub as f64;
    let mut a = vec![0.0; n * n];
    let mut b = vec![0.0; n * n];
    for i in 0..n * n {
        a[i] = d.c[i] / s + 0.5 * d.g[i];
        b[i] = d.c[i] / s - 0.5 * d.g[i];
    }
    let mut lu = LinearSolver::new();
    lu.factor(&a, n, &vec![true; n * n], LinearBackend::Dense)
        .unwrap();
    let mut out = Vec::new();
    for k in 0..steps {
        let u0 = u(k as f64 * h);
        let u1 = u((k + 1) as f64 * h);
        for j in 0..sub {
            let ua = u0 + (u1 - u0) * j as f64 / sub as f64;
            let ub = u0 + (u1 - u0) * (j + 1) as f64 / sub as f64;
            let mut rhs = vec![0.0; n];
            for i in 0..n {
                for q in 0..n {
                    rhs[i] += b[i * n + q] * x[q];
                }
                rhs[i] += d.b[i] * 0.5 * (ua + ub);
            }
            x = lu.solve(rhs).unwrap();
        }
        out.push(x.clone());
    }
    out
}

#[test]
fn rc_step_response_matches_analytic() {
    let (r, c) = (1e3, 1e-6);
    let tau = r * c;
    // Unknowns: v_in, v_out, i_V.
    let mut d = make(3, 1);
    stamp_g(&mut d.g, 3, 0, 1, 1.0 / r);
    d.c[3 + 1] = c;
    stamp_v(&mut d, 1, 0, -1, 2, 0);
    let st = ExactStepper::new(&d, tau, 16).unwrap();
    let mut x = vec![1.0, 0.0, -1.0 / r];
    let u = [1.0];
    let mut worst: f64 = 0.0;
    for k in 1..=8 {
        st.step(&mut x, &u, &u);
        let reference = 1.0 - (-f64::from(k)).exp();
        worst = worst.max((x[1] - reference).abs() / reference);
    }
    assert!(worst < 1e-9, "rc max relative error {worst:e}");
}

#[test]
fn lc_tank_matches_analytic() {
    let (rs, rl, l, c) = (100.0, 1e3, 1e-3, 1e-6);
    // Unknowns: v_in, v_t, i_V, i_L.
    let mut d = make(4, 1);
    stamp_g(&mut d.g, 4, 0, 1, 1.0 / rs);
    stamp_g(&mut d.g, 4, 1, -1, 1.0 / rl);
    d.c[4 + 1] = c;
    stamp_v(&mut d, 1, 0, -1, 2, 0);
    stamp_l(&mut d, 1, -1, 3, l);
    let (h, u) = (10e-6, 1.0);
    let st = ExactStepper::new(&d, h, 16).unwrap();
    let mut x = vec![1.0, 0.0, -1.0 / rs, 0.0];
    let alpha = (1.0 / rs + 1.0 / rl) / (2.0 * c);
    let wd = (1.0 / (l * c) - alpha * alpha).sqrt();
    let dv0 = u / rs / c;
    let iinf = u / rs;
    let (mut worst_v, mut worst_i) = (0.0_f64, 0.0_f64);
    for k in 1..=300 {
        st.step(&mut x, &[u], &[u]);
        let t = f64::from(k) * h;
        let e = (-alpha * t).exp();
        let v = dv0 / wd * e * (wd * t).sin();
        let i = iinf * (1.0 - e * ((wd * t).cos() + alpha / wd * (wd * t).sin()));
        worst_v = worst_v.max((x[1] - v).abs());
        worst_i = worst_i.max((x[3] - i).abs());
    }
    assert!(worst_v < 1e-8, "lc tank voltage error {worst_v:e} V");
    assert!(worst_i < 1e-10, "lc tank current error {worst_i:e} A");
}

#[test]
fn floating_capacitor_band_pass_matches_reference() {
    // Vin in 0; Rs in a 10; L1 a m 10m; C1 m out 100n; RL out 0 50.
    // Unknowns: in, a, m, out, i_V, i_L.
    let mut d = make(6, 1);
    stamp_g(&mut d.g, 6, 0, 1, 1.0 / 10.0);
    stamp_g(&mut d.g, 6, 3, -1, 1.0 / 50.0);
    let c = 100e-9;
    d.c[2 * 6 + 2] += c;
    d.c[3 * 6 + 3] += c;
    d.c[2 * 6 + 3] -= c;
    d.c[3 * 6 + 2] -= c;
    stamp_v(&mut d, 1, 0, -1, 4, 0);
    stamp_l(&mut d, 1, 2, 5, 10e-3);
    let fr = 5033.0;
    let h = 1.0 / (fr * 20.0);
    let steps = 200;
    let u = |t: f64| (2.0 * PI * fr * t).sin();
    let st = ExactStepper::new(&d, h, 16).unwrap();
    let x0 = vec![0.0; 6];
    let r1 = trapezoid_ref(&d, h, 1000, steps, u, x0.clone());
    let r2 = trapezoid_ref(&d, h, 2000, steps, u, x0.clone());
    let mut x = x0;
    let (mut err_plain, mut err_rich) = (0.0_f64, 0.0_f64);
    for k in 0..steps {
        let u0 = u(k as f64 * h);
        let u1 = u((k + 1) as f64 * h);
        st.step(&mut x, &[u0], &[u1]);
        for i in 0..4 {
            let rich = (4.0 * r2[k][i] - r1[k][i]) / 3.0;
            err_plain = err_plain.max((x[i] - r1[k][i]).abs());
            err_rich = err_rich.max((x[i] - rich).abs());
        }
    }
    assert!(err_plain < 1e-6, "vs trapezoid h/1000: {err_plain:e} V");
    // Richardson floor ~7e-9 V is reference round-off (400k sub-steps).
    assert!(err_rich < 2e-8, "vs Richardson: {err_rich:e} V");
}

#[test]
fn inconsistent_dimensions_are_rejected() {
    let d = LinearDae {
        n: 2,
        g: vec![1.0; 4],
        c: vec![1.0; 3],
        b: vec![0.0; 2],
    };
    let err = ExactStepper::new(&d, 1e-6, 4).unwrap_err();
    assert_eq!(err.message(), "LinearDae: inconsistent dimensions");
    let ok = LinearDae {
        n: 1,
        g: vec![1.0],
        c: vec![1.0],
        b: vec![0.0],
    };
    assert_eq!(
        ExactStepper::new(&ok, 0.0, 4).unwrap_err().message(),
        "ExactStepper: h must be positive"
    );
    assert_eq!(
        ExactStepper::new(&ok, f64::NAN, 4).unwrap_err().message(),
        "ExactStepper: h must be positive"
    );
    assert_eq!(
        ExactStepper::new(&ok, 1e-6, 61).unwrap_err().message(),
        "ExactStepper: doublings out of range"
    );
}
