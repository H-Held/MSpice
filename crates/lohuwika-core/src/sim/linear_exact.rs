// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of `sim/linear_exact.hpp` and `src/sim/linear_exact.cpp`: near-exact fixed-step
//! propagator for linear MNA systems `C x' + G x = B u(t)` with piecewise-linear inputs.

#![allow(clippy::needless_range_loop)] // index loops mirror the C++ loops over several arrays

use crate::error::{invalid, Result};
use crate::sim::linear_solver::{LinearBackend, LinearSolver};

/// Linear MNA system `C x' + G x = B u(t)` with dense row-major matrices.
///
/// `G` and `C` are `n x n`, `B` is `n x p` with `p = B.len() / n`. `C` may be singular
/// (algebraic rows).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LinearDae {
    /// Number of unknowns.
    pub n: usize,
    /// Conductance matrix, `n * n` row-major.
    pub g: Vec<f64>,
    /// Storage matrix, `n * n` row-major.
    pub c: Vec<f64>,
    /// Input matrix, `n * p` row-major.
    pub b: Vec<f64>,
}

/// Near-exact fixed-step propagator for a [`LinearDae`] with piecewise-linear input.
///
/// Builds the affine trapezoid map `x1 = M x0 + P u0 + Q u1` for the sub-step `h / 2^m` and
/// squares it `m` times, so one call of [`step`](Self::step) advances by `h` with the error
/// of a trapezoid run at `h / 2^m`. The input is linear between `u0` (start) and `u1` (end).
///
/// ```
/// use lohuwika_core::sim::linear_exact::{ExactStepper, LinearDae};
/// // x' = -x, x(0) = 1: one step of h = 0.1 reproduces exp(-0.1) to 1e-9.
/// let dae = LinearDae { n: 1, g: vec![1.0], c: vec![1.0], b: vec![0.0] };
/// let st = ExactStepper::new(&dae, 0.1, 16).unwrap();
/// let mut x = [1.0];
/// st.step(&mut x, &[0.0], &[0.0]);
/// assert!((x[0] - (-0.1_f64).exp()).abs() < 1e-9);
/// ```
#[derive(Debug, Clone)]
pub struct ExactStepper {
    n: usize,
    p: usize,
    h: f64,
    m: Vec<f64>,
    pm: Vec<f64>,
    q: Vec<f64>,
}

/// Dense product of row-major `a` (`r x k`) and `b` (`k x c`).
fn matmul(a: &[f64], b: &[f64], r: usize, k: usize, c: usize) -> Vec<f64> {
    let mut out = vec![0.0_f64; r * c];
    for i in 0..r {
        for l in 0..k {
            let ail = a[i * k + l];
            if ail == 0.0 {
                continue;
            }
            for j in 0..c {
                out[i * c + j] += ail * b[l * c + j];
            }
        }
    }
    out
}

/// Solve `A X = R` column by column for row-major `R` (`n x c`) with a factored `A`.
fn solve_columns(lu: &mut LinearSolver, rhs: &[f64], n: usize, c: usize) -> Result<Vec<f64>> {
    let mut out = vec![0.0_f64; n * c];
    for j in 0..c {
        let col: Vec<f64> = (0..n).map(|i| rhs[i * c + j]).collect();
        let x = lu.solve(col)?;
        for i in 0..n {
            out[i * c + j] = x[i];
        }
    }
    Ok(out)
}

impl ExactStepper {
    /// Precompute the step map for step size `h` with `doublings` squarings.
    ///
    /// # Errors
    /// [`crate::Error::InvalidArgument`] for inconsistent dimensions, `h <= 0` or non-finite
    /// `h`, or `doublings` outside `0..=60`. Singular sub-step matrices are reported by the
    /// solver.
    pub fn new(dae: &LinearDae, h: f64, doublings: u32) -> Result<Self> {
        let n = dae.n;
        let nn = n * n;
        if n == 0 || dae.g.len() != nn || dae.c.len() != nn || dae.b.len() % n != 0 {
            return invalid("LinearDae: inconsistent dimensions");
        }
        if h.is_nan() || h <= 0.0 || !h.is_finite() {
            return invalid("ExactStepper: h must be positive");
        }
        if doublings > 60 {
            return invalid("ExactStepper: doublings out of range");
        }
        let p = dae.b.len() / n;
        let s = h * lohuwika_math::powi(0.5_f64, doublings as i32);
        // Sub-step trapezoid: (C/s + G/2) x1 = (C/s - G/2) x0 + B (u0 + u1) / 2.
        let mut a = vec![0.0_f64; nn];
        let mut rhs = vec![0.0_f64; nn];
        for i in 0..nn {
            a[i] = dae.c[i] / s + 0.5 * dae.g[i];
            rhs[i] = dae.c[i] / s - 0.5 * dae.g[i];
        }
        let mut lu = LinearSolver::new();
        lu.factor(&a, n, &vec![true; nn], LinearBackend::Dense)?;
        let mut m = solve_columns(&mut lu, &rhs, n, n)?;
        let halfb: Vec<f64> = dae.b.iter().map(|v| v * 0.5).collect();
        let mut pm = solve_columns(&mut lu, &halfb, n, p)?;
        let mut q = pm.clone();
        // Two equal halves with linear input (u_mid = (u0 + u1) / 2):
        // M' = M^2, P' = M P + R, Q' = R + Q with R = (M Q + P) / 2.
        for _ in 0..doublings {
            let mq = matmul(&m, &q, n, n, p);
            let mp = matmul(&m, &pm, n, n, p);
            let r: Vec<f64> = mq.iter().zip(&pm).map(|(a, b)| 0.5 * (a + b)).collect();
            for i in 0..r.len() {
                pm[i] = mp[i] + r[i];
                q[i] += r[i];
            }
            m = matmul(&m, &m, n, n, n);
        }
        Ok(Self { n, p, h, m, pm, q })
    }

    /// Advance `x` (length `n`) by `h`; `u0` and `u1` (length `p`) are the inputs at the start
    /// and the end of the step.
    ///
    /// # Panics
    /// Panics if the slices are shorter than `size()` or `inputs()`; a programming error.
    pub fn step(&self, x: &mut [f64], u0: &[f64], u1: &[f64]) {
        let mut out = vec![0.0_f64; self.n];
        for (i, o) in out.iter_mut().enumerate() {
            let mut acc = 0.0_f64;
            for j in 0..self.n {
                acc += self.m[i * self.n + j] * x[j];
            }
            for j in 0..self.p {
                acc += self.pm[i * self.p + j] * u0[j] + self.q[i * self.p + j] * u1[j];
            }
            *o = acc;
        }
        x[..self.n].copy_from_slice(&out);
    }

    /// Number of unknowns `n`.
    #[must_use]
    pub fn size(&self) -> usize {
        self.n
    }

    /// Number of inputs `p`.
    #[must_use]
    pub fn inputs(&self) -> usize {
        self.p
    }

    /// Step size `h` covered by one [`step`](Self::step) call.
    #[must_use]
    pub fn step_size(&self) -> f64 {
        self.h
    }

    /// State transition matrix `M` (`n x n`, row-major).
    #[must_use]
    pub fn transition(&self) -> &[f64] {
        &self.m
    }
}
