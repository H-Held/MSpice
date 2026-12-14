// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/behaviour_grad_test.cpp (ctest `behaviour_gradients`): the exact (dual-number)
//! gradients of generic behavioural model blocks.
//!
//! Every block is built once; each behavioural source must carry a gradient and a reference.
//! At 20 random operating points (std::mt19937 seed 1, controls uniform in [-1, 5]) the
//! gradient is compared with a Richardson-extrapolated central difference (steps h and h/2,
//! h = 1e-4*max(1,|x|)) of the same generic expression evaluated in emulated x87 `long double`
//! ([`LongDouble`], 64-bit significand, as the C++ test). The rounding level matters: with a
//! double-double reference (106 bits) the convergence test accepts points in cancellation
//! regions that the C++ test redraws, and the f64 dual gradient is then compared against a
//! more accurate difference quotient than in C++. A check passes if
//! |g - fd| <= 1e-6*max(|g|,|fd|) + 1e-10*|f|/h, or if |fd| <= 1e-9 and |g| < 1e-12 (off region). Points where the difference quotient is not
//! converged or where f is not finite are redrawn. The returned value must equal the plain
//! function. Tolerances are those of the C++ test.
#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::too_many_lines)]

mod support;

use lohuwika_core::dual::Scalar;
use lohuwika_core::ext::LongDouble;
use lohuwika_core::sim::circuit::{Circuit, Expression};
use support::{uniform_real, Mt19937};

/// Smooth max(x, 0): `0.5*(x + sqrt(x^2 + w^2))`.
fn smax0<S: Scalar>(x: S, w: f64) -> S {
    (x + (x * x + w * w).sqrt()) * 0.5
}

/// Logistic step `0.5*(1 + tanh(x/w))`.
fn step<S: Scalar>(x: S, w: f64) -> S {
    ((x / w).tanh() + 1.0) * 0.5
}

// Block expressions. The operation order follows the C++ lambdas (products of a constant and
// one factor are written factor-first; that is the same IEEE operation).

#[derive(Clone)]
struct ShuntVoltage;
impl Expression for ShuntVoltage {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        (v[0] - v[1] - 1.24) * 1e-3 + 1.24
    }
}

#[derive(Clone)]
struct ShuntCurrent;
impl Expression for ShuntCurrent {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        smax0((v[0] - v[1] - (v[2] - v[1])) * 0.5 + 1e-4, 2e-3) + 1e-6
    }
}

#[derive(Clone)]
struct LdoPass;
impl Expression for LdoPass {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        let d = (v[0] - v[1]) / 0.5;
        (d + (d * d + 1e-12).sqrt()) * 0.5 * step(v[2] - 0.8, 0.05)
    }
}

#[derive(Clone)]
struct Comparator;
impl Expression for Comparator {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        step(v[0] - v[1], 0.01) * 1e-3 * (v[2] - v[3])
    }
}

#[derive(Clone)]
struct LogicOutput;
impl Expression for LogicOutput {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        let vc = smax0(v[1] - v[3], 0.05) + 0.3;
        let target = step(v[0] - (v[1] - v[3]) * 0.5, 0.05) * (v[1] - v[3]);
        (target - (v[2] - v[3])) / (vc.powf(-0.5) * 20.0 + 5.0)
    }
}

#[derive(Clone)]
struct Ota;
impl Expression for Ota {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        ((v[0] - v[1]) / 0.5).tanh() * 2e-4 * step(v[0], 0.1)
    }
}

#[derive(Clone)]
struct Softplus;
impl Expression for Softplus {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        ((v[0] - v[1] - 0.6) / 0.05).exp().ln_1p() * 1e-3
    }
}

#[derive(Clone)]
struct JunctionLaw;
impl Expression for JunctionLaw {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        (((v[0] - v[1]) / 0.5).exp() - 1.0) * 1e-12
    }
}

fn shunt_reference(c: &mut Circuit) {
    c.behavioural_voltage_expr("vi", "a", &["k", "a"], ShuntVoltage)
        .unwrap();
    c.behavioural_current_expr("k", "a", &["ref", "a", "vi"], ShuntCurrent, "")
        .unwrap();
}
fn ldo_pass(c: &mut Circuit) {
    c.behavioural_current_expr("in", "out", &["in", "out", "en"], LdoPass, "")
        .unwrap();
}
fn comparator(c: &mut Circuit) {
    c.behavioural_current_expr("out", "g", &["inp", "inn", "out", "g"], Comparator, "")
        .unwrap();
}
fn logic_output(c: &mut Circuit) {
    c.behavioural_current_expr("vcc", "y", &["a", "vcc", "y", "g"], LogicOutput, "")
        .unwrap();
}
fn ota(c: &mut Circuit) {
    c.behavioural_current_expr("comp", "0", &["ss", "fb"], Ota, "")
        .unwrap();
}
fn junction_laws(c: &mut Circuit) {
    c.behavioural_current_expr("p", "n", &["p", "n"], Softplus, "")
        .unwrap();
    c.behavioural_current_expr("p2", "n", &["p2", "n"], JunctionLaw, "")
        .unwrap();
}

/// One source under test: plain value, exact gradient, double-double reference.
trait Source {
    fn controls(&self) -> usize;
    fn value(&self, x: &[f64]) -> Option<f64>;
    fn gradient(&self, x: &[f64], g: &mut [f64]) -> Option<f64>;
    fn reference(&self, x: &[LongDouble]) -> Option<LongDouble>;
}

impl Source for lohuwika_core::sim::circuit::BehaviouralEval<'_> {
    fn controls(&self) -> usize {
        self.controls()
    }
    fn value(&self, x: &[f64]) -> Option<f64> {
        self.value(x)
    }
    fn gradient(&self, x: &[f64], g: &mut [f64]) -> Option<f64> {
        self.gradient(x, g)
    }
    fn reference(&self, x: &[LongDouble]) -> Option<LongDouble> {
        self.reference(x)
    }
}

/// Central difference of the reference along component `k` with step `h`.
fn central(s: &dyn Source, x: &[f64], k: usize, h: LongDouble) -> LongDouble {
    let mut xl: Vec<LongDouble> = x.iter().map(|&v| LongDouble::from(v)).collect();
    let keep = xl[k];
    xl[k] = keep + h;
    let up = s.reference(&xl).unwrap();
    xl[k] = keep - h;
    let down = s.reference(&xl).unwrap();
    (up - down) / (h * 2.0)
}

/// Richardson extrapolation of the central difference with steps h and h/2.
fn richardson(s: &dyn Source, x: &[f64], k: usize, h: f64) -> f64 {
    let h = LongDouble::from(h);
    ((central(s, x, k, h / 2.0) * 4.0 - central(s, x, k, h)) / 3.0).to_f64()
}

/// Check every source of one model; returns the failure messages.
fn check_sources(name: &str, sources: &[Option<&dyn Source>]) -> Vec<String> {
    const MEASURABLE: f64 = 1e-9; // |fd| above which the relative check applies
    const OFF_LIMIT: f64 = 1e-12; // |g| bound where the reference is not measurable
    let mut rng = Mt19937::new(1);
    let mut failures = Vec::new();
    for (si, s) in sources.iter().enumerate() {
        let Some(s) = *s else {
            failures.push(format!(
                "FAIL {name} source {si}: no exact gradient or reference"
            ));
            continue;
        };
        let n = s.controls();
        let (mut accepted, mut draws, mut n_rel, mut n_off) = (0, 0, 0, 0);
        let mut small_rel = 0.0_f64;
        let mut x = vec![0.0; n];
        let mut grad = vec![0.0; n];
        while accepted < 20 && draws < 5000 {
            draws += 1;
            for xi in &mut x {
                *xi = uniform_real(&mut rng, -1.0, 5.0);
            }
            let f = s.value(&x).unwrap();
            if !f.is_finite() {
                continue;
            }
            let fg = s.gradient(&x, &mut grad).unwrap();
            if (fg - f).abs() > 1e-12 * f.abs().max(1.0) {
                failures.push(format!(
                    "FAIL {name} source {si}: value {fg:.17e} vs {f:.17e}"
                ));
                break;
            }
            let mut resolvable = true;
            let mut fd = vec![0.0; n];
            let mut tol = vec![0.0; n];
            for k in 0..n {
                if !resolvable {
                    break;
                }
                let h = 1e-4 * x[k].abs().max(1.0);
                let d1 = richardson(s, &x, k, h);
                let d2 = richardson(s, &x, k, h / 4.0);
                tol[k] = 1e-6 * grad[k].abs().max(d2.abs()) + 1e-10 * f.abs() / h;
                let conv_tol = 1e-6 * d1.abs().max(d2.abs()) + 1e-10 * f.abs() / h;
                resolvable = d1.is_finite() && d2.is_finite() && (d1 - d2).abs() <= conv_tol;
                fd[k] = d2;
            }
            if !resolvable {
                continue;
            }
            accepted += 1;
            for k in 0..n {
                let err = (grad[k] - fd[k]).abs();
                let rel_ok = err <= tol[k];
                let off_ok = fd[k].abs() <= MEASURABLE && grad[k].abs() < OFF_LIMIT;
                if fd[k].abs() <= MEASURABLE && grad[k].abs() >= OFF_LIMIT {
                    small_rel = small_rel.max(err / grad[k].abs().max(fd[k].abs()));
                }
                if rel_ok {
                    n_rel += 1;
                } else if off_ok {
                    n_off += 1;
                } else {
                    failures.push(format!(
                        "FAIL {name} source {si} control {k}: dual {:.12e} fd {:.12e}",
                        grad[k], fd[k]
                    ));
                }
            }
        }
        if accepted < 20 {
            failures.push(format!(
                "FAIL {name} source {si}: only {accepted} resolvable points in {draws} draws"
            ));
        }
        println!(
            "  {name} source {si}: {n_rel} relative, {n_off} off-region checks; \
             max rel. error at |fd| <= 1e-9: {small_rel:.3e}"
        );
    }
    println!(
        "{name}: {} sources checked, {} failures",
        sources.len(),
        failures.len()
    );
    failures
}

/// Builder of one model block.
type Build = fn(&mut Circuit);

/// Build a model and check all its behavioural sources.
fn check_model(name: &str, build: Build) -> Vec<String> {
    let mut c = Circuit::new();
    build(&mut c);
    let infos = c.behavioural_sources();
    let evals: Vec<_> = (0..infos.len())
        .map(|i| c.behavioural_eval(i).unwrap())
        .collect();
    let sources: Vec<Option<&dyn Source>> = evals
        .iter()
        .zip(&infos)
        .map(|(e, info)| {
            let complete =
                info.has_gradient && e.reference(&vec![0.0.into(); e.controls()]).is_some();
            complete.then_some(e as &dyn Source)
        })
        .collect();
    check_sources(name, &sources)
}

#[test]
fn behaviour_gradients() {
    let mut failures = Vec::new();
    let models: [(&str, Build); 6] = [
        ("shunt_reference", shunt_reference),
        ("ldo_pass", ldo_pass),
        ("comparator", comparator),
        ("logic_output", logic_output),
        ("ota", ota),
        ("junction_laws", junction_laws),
    ];
    for (name, build) in models {
        failures.extend(check_model(name, build));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A closure source without gradient and reference is reported, not skipped.
#[test]
fn source_without_gradient_is_reported() {
    let failures = check_model("plain", |c| {
        c.behavioural_current("a", "0", &["a"], Box::new(|v: &[f64]| 2.0 * v[0]), "")
            .unwrap();
    });
    assert_eq!(
        failures,
        vec!["FAIL plain source 0: no exact gradient or reference".to_string()]
    );
}

/// x^2 with a wrong derivative (2x + 1e-3): every point fails the comparison.
struct WrongGradient;
impl Source for WrongGradient {
    fn controls(&self) -> usize {
        1
    }
    fn value(&self, x: &[f64]) -> Option<f64> {
        Some(x[0] * x[0])
    }
    fn gradient(&self, x: &[f64], g: &mut [f64]) -> Option<f64> {
        g[0] = 2.0 * x[0] + 1e-3;
        Some(x[0] * x[0])
    }
    fn reference(&self, x: &[LongDouble]) -> Option<LongDouble> {
        Some(x[0] * x[0])
    }
}

#[test]
fn wrong_gradient_is_detected() {
    let failures = check_sources("wrong", &[Some(&WrongGradient)]);
    assert_eq!(failures.len(), 20, "{failures:?}");
    assert!(failures
        .iter()
        .all(|m| m.starts_with("FAIL wrong source 0 control 0: dual ")));
    // First draw of mt19937(1) in [-1, 5]: x = 4.983608849..., 2x + 1e-3 vs 2x.
    assert_eq!(
        failures[0],
        "FAIL wrong source 0 control 0: dual 9.967217698763e0 fd 9.966217698763e0"
    );
}

/// The evaluator API: out-of-range index, short slices and missing reference give `None`.
#[test]
fn behavioural_eval_rejects_bad_access() {
    let mut c = Circuit::new();
    ota(&mut c);
    c.behavioural_current("x", "0", &["x"], Box::new(|v: &[f64]| v[0]), "")
        .unwrap();
    assert!(c.behavioural_eval(2).is_none());
    let e = c.behavioural_eval(0).unwrap();
    assert_eq!(e.controls(), 2);
    assert!(e.value(&[1.0]).is_none());
    assert!(e.gradient(&[1.0, 0.0], &mut [0.0]).is_none());
    assert!(e.reference(&[LongDouble::from(1.0)]).is_none());
    let x = [1.0, 0.2];
    let mut g = [0.0; 2];
    assert_eq!(e.gradient(&x, &mut g), e.value(&x));
    let plain = c.behavioural_eval(1).unwrap();
    assert_eq!(plain.value(&[3.0]), Some(3.0));
    assert!(plain.gradient(&[3.0], &mut [0.0]).is_none());
    assert!(plain.reference(&[LongDouble::from(3.0)]).is_none());
}
