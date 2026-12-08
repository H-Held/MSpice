// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Port of `sim/linear_solver.hpp` and `src/sim/linear_solver.cpp`: factor and solve the MNA
//! matrix with partial-pivot dense LU or the fixed-structure [`SparsePlan`].
//!
//! The optional SuiteSparse KLU backend of the C++ engine is not ported. Instead
//! [`LinearBackend::Auto`] uses the own [`SparseLu`] when it pays off ([`SPARSE_N_MIN`],
//! [`SPARSE_DENSITY_MAX`]), else dense LU. [`LinearBackend::Klu`] always uses [`SparseLu`].
//! A bad pivot in a refactor triggers a new analysis; when that fails too, dense LU takes
//! over ([`LinearSolver::sparse_fallbacks`]).

#![allow(clippy::needless_range_loop)] // index loops mirror the C++ loops over several arrays

use crate::error::{invalid, Error, Result};
use crate::sim::sparse_lu::SparseLu;
use crate::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};

/// [`LinearBackend::Auto`] uses [`SparseLu`] from this dimension on. Measured 2026-12-08
/// (MSpice#006, `docs/ARCHITECTURE.md`, "Linear solvers"): below 8 the gain is under 0.2 us
/// per factor, and the golden BJT circuits (n = 6) move by 4.6e-6 relative against dense LU.
pub const SPARSE_N_MIN: usize = 8;

/// [`LinearBackend::Auto`] uses [`SparseLu`] only up to this density (stamped entries /
/// `n^2`). Measured 2026-12-08 on random patterns: up to 0.2 sparse is at most as slow as
/// dense LU for n up to 32; denser patterns fill in and lose (factor 1.4 to 4).
pub const SPARSE_DENSITY_MAX: f64 = 0.2;

/// Linear-solver backend selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinearBackend {
    /// [`SparseLu`] for `n >= SPARSE_N_MIN` and density `<= SPARSE_DENSITY_MAX`, else dense
    /// LU.
    #[default]
    Auto,
    /// Partial-pivot dense LU only.
    Dense,
    /// Always [`SparseLu`] (dense LU only as fallback).
    Klu,
    /// Fixed-structure sparse LU ([`SparsePlan`]); dense LU on repeated pivot failure.
    Plan,
}

/// State of the SparsePlan backend: stamp mask, plan and its slot values.
#[derive(Debug, Clone, Default)]
struct PlanState {
    n: usize,
    mask: Vec<bool>,
    pattern: Pattern,
    index: Vec<usize>,
    gathered: Vec<f64>,
    vals: Vec<f64>,
    plan: Option<SparsePlan>,
    builds: u32,
    fallbacks: u32,
    residual: Vec<f64>,
}

impl PlanState {
    /// Build a plan on the gathered values; `false` (plan cleared) if none can be built.
    fn build(&mut self) -> bool {
        match SparsePlan::build(&self.pattern, &self.gathered) {
            Ok(plan) => {
                self.vals = vec![0.0; plan.slots()];
                self.plan = Some(plan);
                self.builds += 1;
                true
            }
            Err(_) => {
                self.plan = None;
                false
            }
        }
    }

    /// Copy the gathered values into the slot array and factor in place.
    fn refactor(&mut self) -> bool {
        let Some(plan) = &self.plan else { return false };
        self.vals[..self.gathered.len()].copy_from_slice(&self.gathered);
        plan.factor(&mut self.vals)
    }

    /// Solve with iterative refinement against the exact pattern values, accepted when every
    /// component is within about 1e-10 relative (four sweeps at most). `b` holds the solution
    /// on success.
    // The NaN-sensitive negation is intended: a NaN residual must count as not converged.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn solve(&mut self, b: &mut [f64]) -> bool {
        let Some(plan) = &self.plan else { return false };
        let rhs = b.to_vec();
        plan.solve(&self.vals, b);
        self.residual.resize(b.len(), 0.0);
        for _ in 0..4 {
            self.residual.copy_from_slice(&rhs);
            let mut scale = 0.0_f64;
            for x in b.iter() {
                scale = max_f(scale, x.abs());
            }
            for i in 0..self.gathered.len() {
                self.residual[self.pattern.row[i]] -= self.gathered[i] * b[self.pattern.col[i]];
            }
            plan.solve(&self.vals, &mut self.residual);
            let mut converged = scale.is_finite();
            for i in 0..b.len() {
                b[i] += self.residual[i];
                if !(self.residual[i].abs() <= 1e-10 * b[i].abs() + 1e-14 * scale) {
                    converged = false;
                }
            }
            if converged {
                return true;
            }
        }
        false
    }
}

/// Factored linear-system solver (dense LU or SparsePlan).
///
/// ```
/// use mspice_core::sim::linear_solver::{LinearBackend, LinearSolver};
/// // [2 1; 1 3] x = [3; 4]  ->  x = [1; 1]
/// let mut s = LinearSolver::new();
/// s.factor(&[2.0, 1.0, 1.0, 3.0], 2, &[true; 4], LinearBackend::Dense).unwrap();
/// let x = s.solve(vec![3.0, 4.0]).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-12 && (x[1] - 1.0).abs() < 1e-12);
/// ```
#[derive(Debug, Clone, Default)]
pub struct LinearSolver {
    original: Vec<f64>,
    lu: Vec<f64>,
    pivots: Vec<usize>,
    size: usize,
    plan_active: bool,
    plan: PlanState,
    sparse: SparseState,
}

/// State of the [`SparseLu`] backend.
#[derive(Debug, Clone, Default)]
struct SparseState {
    lu: Option<SparseLu>,
    mask: Vec<bool>,
    active: bool,
    analyses: u32,
    fallbacks: u32,
}

/// Whether [`LinearBackend::Auto`] picks [`SparseLu`] for this pattern.
fn sparse_pays_off(n: usize, stamped: &[bool]) -> bool {
    if n < SPARSE_N_MIN {
        return false;
    }
    let count = stamped.iter().filter(|&&s| s).count();
    count as f64 <= SPARSE_DENSITY_MAX * (n * n) as f64
}

/// Whether every entry is finite. A fold without early exit, so the loop vectorises; the
/// result is the same as `iter().all(f64::is_finite)`.
fn all_finite(v: &[f64]) -> bool {
    v.iter().fold(true, |ok, x| ok & x.is_finite())
}

/// `std::max(a, b)` for non-NaN values.
fn max_f(a: f64, b: f64) -> f64 {
    if a < b {
        b
    } else {
        a
    }
}

impl LinearSolver {
    /// Empty solver; call [`factor`](Self::factor) first.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Factor the row-major `n x n` matrix with the given backend.
    ///
    /// `stamped` is the structural mask (`true` = the entry may be nonzero); it is only used
    /// by [`LinearBackend::Plan`].
    ///
    /// # Errors
    /// [`Error::InvalidArgument`] for inconsistent sizes, [`Error::Solver`] for non-finite
    /// coefficients or a singular matrix. A failing call leaves [`matches`](Self::matches)
    /// false.
    pub fn factor(
        &mut self,
        matrix: &[f64],
        n: usize,
        stamped: &[bool],
        backend: LinearBackend,
    ) -> Result<()> {
        if n == 0 || matrix.len() != n * n || stamped.len() != matrix.len() {
            return invalid("invalid MNA matrix dimensions");
        }
        if !all_finite(matrix) {
            return Err(Error::Solver("MNA has NaN or infinite coefficients".into()));
        }
        // Forget the old matrix first: a throwing factorization must never leave `matches`
        // true for a matrix whose LU was not completed.
        self.original.clear();
        self.size = 0;
        self.plan_active = false;
        self.sparse.active = false;
        let use_sparse = match backend {
            LinearBackend::Klu => true,
            LinearBackend::Auto => sparse_pays_off(n, stamped),
            _ => false,
        };
        if use_sparse {
            if self.sparse_factor(matrix, n, stamped) {
                self.sparse.active = true;
                self.original.extend_from_slice(matrix);
                self.size = n;
                return Ok(());
            }
            self.sparse.fallbacks += 1;
        }
        if backend == LinearBackend::Plan {
            if self.plan_factor(matrix, n, stamped) {
                self.plan_active = true;
                self.original.clear();
                self.original.extend_from_slice(matrix);
                self.size = n;
                return Ok(());
            }
            self.plan.fallbacks += 1;
        }
        self.dense_factor(matrix, n)?;
        self.original.clear();
        self.original.extend_from_slice(matrix);
        self.size = n;
        Ok(())
    }

    /// Factor with the default dense backend, or with [`LinearBackend::Auto`] when
    /// `prefer_sparse` is set (both are dense LU without KLU).
    ///
    /// # Errors
    /// As [`factor`](Self::factor).
    pub fn factor_prefer(
        &mut self,
        matrix: &[f64],
        n: usize,
        stamped: &[bool],
        prefer_sparse: bool,
    ) -> Result<()> {
        let backend = if prefer_sparse {
            LinearBackend::Auto
        } else {
            LinearBackend::Dense
        };
        self.factor(matrix, n, stamped, backend)
    }

    /// Partial-pivot dense LU into `self.lu` and `self.pivots`.
    fn dense_factor(&mut self, matrix: &[f64], n: usize) -> Result<()> {
        // Reuse the buffer, as the C++ `lu_ = matrix` assignment does.
        self.lu.clear();
        self.lu.extend_from_slice(matrix);
        self.pivots.clear();
        self.pivots.resize(n, 0);
        let lu = &mut self.lu;
        for k in 0..n {
            let mut pivot = k;
            for r in k + 1..n {
                if lu[r * n + k].abs() > lu[pivot * n + k].abs() {
                    pivot = r;
                }
            }
            if !lu[pivot * n + k].is_finite() || lu[pivot * n + k].abs() < 1e-20 {
                return Err(Error::Solver(
                    "MNA singular or ill-conditioned matrix".into(),
                ));
            }
            self.pivots[k] = pivot;
            if pivot != k {
                // Swapping a row with itself changes nothing: skipped.
                for c in 0..n {
                    lu.swap(k * n + c, pivot * n + c);
                }
            }
            // Rows below k are updated; row k and the pivot value are read-only here.
            let (upper, lower) = lu.split_at_mut((k + 1) * n);
            let row_k = &upper[k * n..];
            let pivot_value = row_k[k];
            for row_r in lower.chunks_exact_mut(n) {
                // MNA rows are mostly empty: a zero multiplier would only subtract 0 * finite
                // values, so skipping it gives the same result.
                if row_r[k] == 0.0 {
                    continue;
                }
                let mult = row_r[k] / pivot_value;
                row_r[k] = mult;
                for (x, &u) in row_r[k + 1..].iter_mut().zip(&row_k[k + 1..]) {
                    *x -= mult * u;
                }
            }
        }
        Ok(())
    }

    /// Try [`SparseLu`]: refactor with the known pivot order, else a new analysis.
    /// `false` means: use dense LU.
    fn sparse_factor(&mut self, matrix: &[f64], n: usize, stamped: &[bool]) -> bool {
        let sp = &mut self.sparse;
        if sp.lu.is_none() || sp.mask != stamped {
            match SparseLu::new(n, stamped) {
                Ok(lu) => sp.lu = Some(lu),
                Err(_) => {
                    sp.lu = None;
                    return false;
                }
            }
            sp.mask.clear();
            sp.mask.extend_from_slice(stamped);
        }
        let Some(lu) = sp.lu.as_mut() else {
            return false;
        };
        if lu.analyzed() && lu.refactor(matrix).is_ok() {
            return true;
        }
        sp.analyses += 1;
        lu.analyze(matrix).is_ok()
    }

    /// Try the SparsePlan backend (build or rebuild as needed). `false` means: use dense LU.
    fn plan_factor(&mut self, matrix: &[f64], n: usize, stamped: &[bool]) -> bool {
        let p = &mut self.plan;
        if p.n != n || p.mask != stamped {
            p.plan = None;
            p.n = n;
            p.mask = stamped.to_vec();
            match pattern_from_stamped(stamped, n) {
                Ok(pattern) => p.pattern = pattern,
                Err(_) => return false,
            }
            p.index = p
                .pattern
                .row
                .iter()
                .zip(&p.pattern.col)
                .map(|(&r, &c)| r * n + c)
                .collect();
        }
        p.gathered.clear();
        p.gathered.extend(p.index.iter().map(|&i| matrix[i]));
        if p.plan.is_none() && !p.build() {
            return false;
        }
        if p.refactor() {
            return true;
        }
        // Pivot too small or grown away from the build-time ordering: re-order once on the
        // current values before giving this matrix to dense LU.
        p.build() && p.refactor()
    }

    /// Solve `A x = b` with the factors of the last successful [`factor`](Self::factor).
    ///
    /// # Errors
    /// [`Error::InvalidArgument`] when the right-hand side has the wrong length,
    /// [`Error::Solver`] when the result is not finite.
    pub fn solve(&mut self, b: Vec<f64>) -> Result<Vec<f64>> {
        if b.len() != self.size {
            return invalid("incorrect RHS size");
        }
        let mut b = b;
        if self.sparse.active {
            if let Some(lu) = self.sparse.lu.as_mut() {
                lu.solve(&mut b);
                if !all_finite(&b) {
                    return Err(Error::Solver("non-finite MNA result".into()));
                }
                return Ok(b);
            }
        }
        if self.plan_active {
            let mut x = b.clone();
            if self.plan.solve(&mut x) {
                return Ok(x);
            }
            // Inaccurate plan factors: re-order once on this matrix, else go dense.
            if self.plan.build() && self.plan.refactor() {
                x = b.clone();
                if self.plan.solve(&mut x) {
                    return Ok(x);
                }
            }
            self.plan.fallbacks += 1;
            self.plan_active = false;
            let matrix = std::mem::take(&mut self.original);
            let n = self.size;
            self.size = 0;
            self.dense_factor(&matrix, n)?;
            self.original = matrix;
            self.size = n;
        }
        let n = self.size;
        // Apply the complete final row permutation BEFORE forward substitution.
        for k in 0..n {
            b.swap(k, self.pivots[k]);
        }
        for k in 0..n {
            for r in k + 1..n {
                b[r] -= self.lu[r * n + k] * b[k];
            }
        }
        let mut x = vec![0.0_f64; n];
        for r in (0..n).rev() {
            let mut v = b[r];
            for c in r + 1..n {
                v -= self.lu[r * n + c] * x[c];
            }
            x[r] = v / self.lu[r * n + r];
            if !x[r].is_finite() {
                return Err(Error::Solver("non-finite MNA result".into()));
            }
        }
        Ok(x)
    }

    /// Whether the current factors were computed for exactly this matrix.
    #[must_use]
    pub fn matches(&self, matrix: &[f64], n: usize) -> bool {
        n == self.size && !self.original.is_empty() && matrix == self.original.as_slice()
    }

    /// [`SparseLu`] analyses: new pattern or bad pivot.
    #[must_use]
    pub fn symbolic_analyses(&self) -> u32 {
        self.sparse.analyses
    }

    /// Whether the current factors use [`SparseLu`].
    #[must_use]
    pub fn using_sparse(&self) -> bool {
        self.sparse.active
    }

    /// Matrices [`SparseLu`] could not factor and for which dense LU took over.
    #[must_use]
    pub fn sparse_fallbacks(&self) -> u32 {
        self.sparse.fallbacks
    }

    /// Whether the current factors use the fixed-structure [`SparsePlan`].
    #[must_use]
    pub fn using_plan(&self) -> bool {
        self.plan_active
    }

    /// Number of [`SparsePlan`] builds (first use, pattern changes, pivot rebuilds).
    #[must_use]
    pub fn plan_builds(&self) -> u32 {
        self.plan.builds
    }

    /// Matrices the plan could not factor and for which dense LU took over.
    #[must_use]
    pub fn plan_fallbacks(&self) -> u32 {
        self.plan.fallbacks
    }
}
