// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of `sim/linear_solver.hpp` and `src/sim/linear_solver.cpp`: factor and solve the MNA
//! matrix with partial-pivot dense LU, the own sparse LU ([`SparseLu`]) or the fixed-structure
//! [`SparsePlan`].
//!
//! The optional SuiteSparse KLU backend of the C++ engine is not ported. Instead
//! [`LinearBackend::Auto`] uses the own [`SparseLu`] when it pays off ([`SPARSE_N_MIN`],
//! [`SPARSE_DENSITY_MAX`]), else dense LU. [`LinearBackend::Klu`] always uses [`SparseLu`].
//! A bad pivot in a refactor triggers a new analysis; when that fails too, dense LU takes
//! over ([`LinearSolver::sparse_fallbacks`]).

#![allow(clippy::needless_range_loop)] // index loops mirror the C++ loops over several arrays

use crate::error::{invalid, Error, Result};
use crate::sim::sparse_lu::{singular, SparseLu, PIVOT_MIN};
use crate::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};

/// [`LinearBackend::Auto`] uses [`SparseLu`] from this dimension on. Measured 2026-12-08
/// (LoHuWiKa#006, `docs/ARCHITECTURE.md`, "Linear solvers"): below 8 the gain is under 0.2 us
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
    /// component is within about 1e-10 relative (four sweeps at most). `b` holds `rhs` on
    /// entry and the solution on success.
    // The NaN-sensitive negation is intended: a NaN residual must count as not converged.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn solve(&mut self, rhs: &[f64], b: &mut [f64]) -> bool {
        let Some(plan) = &self.plan else { return false };
        plan.solve(&self.vals, b);
        self.residual.resize(b.len(), 0.0);
        for _ in 0..4 {
            self.residual.copy_from_slice(rhs);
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

/// Factored linear-system solver (dense LU, `SparseLu` or `SparsePlan`).
///
/// ```
/// use lohuwika_core::sim::linear_solver::{LinearBackend, LinearSolver};
/// // [2 1; 1 3] x = [3; 4]  ->  x = [1; 1]
/// let mut s = LinearSolver::new();
/// s.factor(&[2.0, 1.0, 1.0, 3.0], 2, &[true; 4], LinearBackend::Dense).unwrap();
/// let x = s.solve(vec![3.0, 4.0]).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-12 && (x[1] - 1.0).abs() < 1e-12);
/// ```
#[derive(Debug, Clone, Default)]
pub struct LinearSolver {
    /// The factored matrix, sparse: ascending positions and their values. Every position not
    /// listed holds `+0.0`. No second `n x n` copy per factorization; a dense rebuild has the
    /// exact bits (`-0.0` included).
    original_index: Vec<usize>,
    original_value: Vec<f64>,
    /// `original_*` describe the matrix of the last successful factorization.
    has_original: bool,
    /// Right-hand side kept for the plan retries in [`solve`](Self::solve).
    rhs: Vec<f64>,
    lu: Vec<f64>,
    pivots: Vec<usize>,
    size: usize,
    plan_active: bool,
    plan: PlanState,
    sparse: SparseState,
}

/// Structure of a matrix: full mask, or the ascending positions of its stamped entries.
#[derive(Clone, Copy)]
enum Stamps<'a> {
    Mask(&'a [bool]),
    Entries(&'a [usize]),
}

/// State of the [`SparseLu`] backend.
#[derive(Debug, Clone, Default)]
struct SparseState {
    lu: Option<SparseLu>,
    /// Structure `lu` was made for; the one not used is empty.
    mask: Vec<bool>,
    at: Vec<usize>,
    active: bool,
    analyses: u32,
    fallbacks: u32,
}

impl SparseState {
    /// Try [`SparseLu`]: refactor with the known pivot order, else a new analysis. `matrix`:
    /// the full matrix with a mask, the values of the entries otherwise. `false` means: use
    /// dense LU.
    fn factor(&mut self, matrix: &[f64], n: usize, stamps: Stamps<'_>) -> bool {
        let (mask, at): (&[bool], &[usize]) = match stamps {
            Stamps::Mask(mask) => (mask, &[]),
            Stamps::Entries(at) => (&[], at),
        };
        let same = self.lu.as_ref().is_some_and(|lu| lu.size() == n);
        if !same || self.at != at || self.mask != mask {
            let made = match stamps {
                Stamps::Mask(mask) => SparseLu::new(n, mask),
                Stamps::Entries(at) => SparseLu::from_entries(n, at),
            };
            self.lu = made.ok();
            self.mask.clear();
            self.mask.extend_from_slice(mask);
            self.at.clear();
            self.at.extend_from_slice(at);
        }
        let Some(lu) = self.lu.as_mut() else {
            return false;
        };
        if lu.analyzed() && lu.refactor(matrix).is_ok() {
            return true;
        }
        self.analyses += 1;
        lu.analyze(matrix).is_ok()
    }
}

/// Whether [`LinearBackend::Auto`] picks [`SparseLu`] for `count` stamped entries.
fn sparse_pays_off(n: usize, count: usize) -> bool {
    if n < SPARSE_N_MIN {
        return false;
    }
    count as f64 <= SPARSE_DENSITY_MAX * (n * n) as f64
}

/// Whether every entry is finite. A fold without early exit, so the loop vectorises; the
/// result is the same as `iter().all(f64::is_finite)`.
fn all_finite(v: &[f64]) -> bool {
    v.iter().fold(true, |ok, x| ok & x.is_finite())
}

/// Whether every entry `== 0.0`. A fold without early exit, so the loop vectorises.
fn all_zero(v: &[f64]) -> bool {
    v.iter().fold(true, |ok, &x| ok & (x == 0.0))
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
    /// `stamped` is the structural mask (`true` = the entry may be nonzero): it decides
    /// [`LinearBackend::Auto`] and is the pattern of `SparseLu` and `SparsePlan`; the sparse
    /// backends ignore entries outside it.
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
        self.factor_impl(matrix, n, stamped, backend)
    }

    /// As [`factor`](Self::factor) for the matrix with `values` at the ascending positions
    /// `at` (all stamped) and `+0.0` everywhere else. Costs `O(nnz)` apart from the
    /// factorization itself.
    pub(crate) fn factor_entries(
        &mut self,
        values: &[f64],
        at: &[usize],
        n: usize,
        backend: LinearBackend,
    ) -> Result<()> {
        if n == 0 || values.len() != at.len() || at.last().is_some_and(|&i| i >= n * n) {
            return invalid("invalid MNA matrix dimensions");
        }
        if backend == LinearBackend::Plan {
            // The plan gathers from the full matrix.
            let mut matrix = vec![0.0; n * n];
            let mut stamped = vec![false; n * n];
            for (&i, &v) in at.iter().zip(values) {
                matrix[i] = v;
                stamped[i] = true;
            }
            return self.factor_impl(&matrix, n, &stamped, backend);
        }
        debug_assert!(
            at.windows(2).all(|w| w[0] < w[1]),
            "positions must be strictly ascending"
        );
        if !all_finite(values) {
            return Err(Error::Solver("MNA has NaN or infinite coefficients".into()));
        }
        self.forget();
        self.original_index.clear();
        self.original_index.extend_from_slice(at);
        self.original_value.clear();
        self.original_value.extend_from_slice(values);
        let use_sparse = backend == LinearBackend::Klu
            || (backend == LinearBackend::Auto && sparse_pays_off(n, at.len()));
        if use_sparse {
            if self.sparse.factor(values, n, Stamps::Entries(at)) {
                self.sparse.active = true;
                self.keep(n);
                return Ok(());
            }
            self.sparse.fallbacks += 1;
        }
        self.dense_from_original(n)
    }

    /// [`factor_entries`](Self::factor_entries) from the full matrix.
    #[cfg(test)]
    fn factor_sparse(
        &mut self,
        matrix: &[f64],
        n: usize,
        _stamped: &[bool],
        backend: LinearBackend,
        nonzero: &[usize],
    ) -> Result<()> {
        let values: Vec<f64> = nonzero.iter().map(|&i| matrix[i]).collect();
        self.factor_entries(&values, nonzero, n, backend)
    }

    fn factor_impl(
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
        self.forget();
        let use_sparse = match backend {
            LinearBackend::Klu => true,
            LinearBackend::Auto => sparse_pays_off(n, stamped.iter().filter(|&&s| s).count()),
            _ => false,
        };
        if use_sparse {
            if self.sparse.factor(matrix, n, Stamps::Mask(stamped)) {
                self.sparse.active = true;
                self.capture_original(matrix);
                self.keep(n);
                return Ok(());
            }
            self.sparse.fallbacks += 1;
        }
        if backend == LinearBackend::Plan {
            if self.plan_factor(matrix, n, stamped) {
                self.plan_active = true;
                self.capture_original(matrix);
                self.keep(n);
                return Ok(());
            }
            self.plan.fallbacks += 1;
        }
        self.capture_original(matrix);
        self.dense_from_original(n)
    }

    /// Forget the old matrix first: a throwing factorization must never leave `matches`
    /// true for a matrix whose LU was not completed.
    fn forget(&mut self) {
        self.has_original = false;
        self.size = 0;
        self.plan_active = false;
        self.sparse.active = false;
    }

    /// Mark the factorization of the captured `n`-by-`n` matrix as complete.
    fn keep(&mut self, n: usize) {
        self.has_original = true;
        self.size = n;
    }

    /// Dense LU of the captured original matrix (the fallback of every backend).
    fn dense_from_original(&mut self, n: usize) -> Result<()> {
        self.restore_lu(n);
        self.dense_factor(n)?;
        self.keep(n);
        Ok(())
    }

    /// Factor with the default dense backend, or with [`LinearBackend::Auto`] when
    /// `prefer_sparse` is set ([`SparseLu`] when it pays off, else dense LU).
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

    /// Store `matrix` sparsely as the factored matrix: every entry whose bits are not `+0.0`.
    fn capture_original(&mut self, matrix: &[f64]) {
        self.original_index.clear();
        self.original_value.clear();
        for (i, &v) in matrix.iter().enumerate() {
            if v.to_bits() != 0 {
                self.original_index.push(i);
                self.original_value.push(v);
            }
        }
    }

    /// `lu` = the stored matrix, bit for bit (as the C++ `lu_ = matrix`).
    fn restore_lu(&mut self, n: usize) {
        self.lu.resize(n * n, 0.0);
        // Row by row: short `memset` calls instead of one long `rep stosb`. Same speed;
        // valgrind counts `rep stosb` per byte, the limits of LoHuWiKa#007 are callgrind counts.
        // A branch per entry (write only non-zero entries) was 12 % slower in wall time.
        for row in self.lu.chunks_exact_mut(n) {
            row.fill(0.0);
        }
        for (&i, &v) in self.original_index.iter().zip(&self.original_value) {
            self.lu[i] = v;
        }
    }

    /// Partial-pivot dense LU of `self.lu` in place, pivots into `self.pivots`.
    fn dense_factor(&mut self, n: usize) -> Result<()> {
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
            if !lu[pivot * n + k].is_finite() || lu[pivot * n + k].abs() < PIVOT_MIN {
                return singular();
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
        let mut b = b;
        self.solve_in_place(&mut b)?;
        Ok(b)
    }

    /// As [`solve`](Self::solve), but `b` is overwritten with the solution: no allocation.
    /// On error `b` holds no valid result.
    pub(crate) fn solve_in_place(&mut self, b: &mut [f64]) -> Result<()> {
        if b.len() != self.size {
            return invalid("incorrect RHS size");
        }
        // `active` is set only after a successful sparse factorization, so `lu` is `Some`.
        if self.sparse.active {
            if let Some(lu) = self.sparse.lu.as_mut() {
                lu.solve(b);
                if !all_finite(b) {
                    return Err(Error::Solver("non-finite MNA result".into()));
                }
                return Ok(());
            }
        }
        if self.plan_active {
            self.rhs.clear();
            self.rhs.extend_from_slice(b);
            if self.plan.solve(&self.rhs, b) {
                return Ok(());
            }
            // Inaccurate plan factors: re-order once on this matrix, else go dense.
            if self.plan.build() && self.plan.refactor() {
                b.copy_from_slice(&self.rhs);
                if self.plan.solve(&self.rhs, b) {
                    return Ok(());
                }
            }
            b.copy_from_slice(&self.rhs);
            self.plan.fallbacks += 1;
            self.plan_active = false;
            let n = self.size;
            self.size = 0;
            self.has_original = false;
            self.dense_from_original(n)?;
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
        // Back substitution in place: x[c] for c > r is already in b[c].
        for r in (0..n).rev() {
            let mut v = b[r];
            for c in r + 1..n {
                v -= self.lu[r * n + c] * b[c];
            }
            b[r] = v / self.lu[r * n + r];
            if !b[r].is_finite() {
                return Err(Error::Solver("non-finite MNA result".into()));
            }
        }
        Ok(())
    }

    /// Whether the current factors were computed for exactly this matrix.
    #[must_use]
    pub fn matches(&self, matrix: &[f64], n: usize) -> bool {
        if n != self.size || !self.has_original || matrix.len() != n * n {
            return false;
        }
        // Same as `matrix == original` element by element: stored entries compare with `==`,
        // all others must be zero (`-0.0 == 0.0`, NaN never matches).
        let mut start = 0;
        for (&i, &v) in self.original_index.iter().zip(&self.original_value) {
            if !all_zero(&matrix[start..i]) || matrix[i] != v {
                return false;
            }
            start = i + 1;
        }
        all_zero(&matrix[start..])
    }

    /// As [`matches`](Self::matches) for the matrix of
    /// [`factor_entries`](Self::factor_entries).
    pub(crate) fn matches_entries(&self, values: &[f64], at: &[usize], n: usize) -> bool {
        if n != self.size || !self.has_original || values.len() != at.len() {
            return false;
        }
        if at == self.original_index {
            return values
                .iter()
                .zip(&self.original_value)
                .fold(true, |ok, (a, b)| ok & (a == b));
        }
        let mut matrix = vec![0.0; n * n];
        for (&i, &v) in at.iter().zip(values) {
            matrix[i] = v;
        }
        self.matches(&matrix, n)
    }

    /// [`matches_entries`](Self::matches_entries) from the full matrix.
    #[cfg(test)]
    fn matches_sparse(&self, matrix: &[f64], n: usize, nonzero: &[usize]) -> bool {
        if matrix.len() != n * n || n != self.size {
            return false;
        }
        let values: Vec<f64> = nonzero.iter().map(|&i| matrix[i]).collect();
        self.matches_entries(&values, nonzero, n)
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

    /// Bytes held on the heap (vector lengths, factors included), for snapshot sizes
    /// (LoHuWiKa#029).
    pub(crate) fn heap_bytes(&self) -> usize {
        use std::mem::size_of_val as b;
        let p = &self.plan;
        let s = &self.sparse;
        b(&self.original_index[..])
            + b(&self.original_value[..])
            + b(&self.rhs[..])
            + b(&self.lu[..])
            + b(&self.pivots[..])
            + b(&p.mask[..])
            + b(&p.pattern.row[..])
            + b(&p.pattern.col[..])
            + b(&p.index[..])
            + b(&p.gathered[..])
            + b(&p.vals[..])
            + p.plan.as_ref().map_or(0, SparsePlan::heap_bytes)
            + b(&p.residual[..])
            + s.lu.as_ref().map_or(0, SparseLu::heap_bytes)
            + b(&s.mask[..])
            + b(&s.at[..])
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// 4 x 4 MNA-like matrix with an empty entry, a `-0.0` entry and a row swap.
    fn matrix() -> (Vec<f64>, Vec<bool>, Vec<usize>) {
        #[rustfmt::skip]
        let a: Vec<f64> = vec![
            1e-3, 2.0, 0.0, -0.0,
            3.0, 1.0, -1.0, 0.0,
            0.0, -1.0, 4.0, 1.0,
            0.0, 0.0, 1.0, 2.5,
        ];
        let stamped: Vec<bool> = a.iter().map(|v| v.to_bits() != 0).collect();
        let nonzero = (0..a.len()).filter(|&i| stamped[i]).collect();
        (a, stamped, nonzero)
    }

    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    const RHS: [f64; 4] = [1.0, -2.0, 0.5, 3.0];

    fn dense_solution() -> Vec<f64> {
        let (a, stamped, _) = matrix();
        let mut s = LinearSolver::new();
        s.factor(&a, 4, &stamped, LinearBackend::Dense).unwrap();
        s.solve(RHS.to_vec()).unwrap()
    }

    #[test]
    fn solve_in_place_equals_solve() {
        let (a, stamped, _) = matrix();
        let mut s = LinearSolver::new();
        s.factor(&a, 4, &stamped, LinearBackend::Dense).unwrap();
        let mut b = RHS.to_vec();
        s.solve_in_place(&mut b).unwrap();
        assert_eq!(bits(&b), bits(&dense_solution()));
    }

    #[test]
    fn factor_sparse_equals_factor() {
        let (a, stamped, nonzero) = matrix();
        let mut s = LinearSolver::new();
        // A previous, denser LU must not leak into the next factorization.
        s.factor(&[1.0; 16], 4, &[true; 16], LinearBackend::Dense)
            .unwrap_err();
        s.factor(
            &[
                2.0, 1.0, 0.5, 0.25, 1.0, 3.0, 1.0, 0.5, 0.5, 1.0, 4.0, 1.0, 0.25, 0.5, 1.0, 5.0,
            ],
            4,
            &[true; 16],
            LinearBackend::Dense,
        )
        .unwrap();
        s.factor_sparse(&a, 4, &stamped, LinearBackend::Dense, &nonzero)
            .unwrap();
        assert_eq!(
            bits(&s.solve(RHS.to_vec()).unwrap()),
            bits(&dense_solution())
        );
        assert!(s.matches(&a, 4));
        assert!(s.matches_sparse(&a, 4, &nonzero));
    }

    #[test]
    fn matches_sparse_agrees_with_dense_compare() {
        let (a, stamped, nonzero) = matrix();
        let mut s = LinearSolver::new();
        s.factor_sparse(&a, 4, &stamped, LinearBackend::Dense, &nonzero)
            .unwrap();
        // `-0.0 == 0.0`, as the dense slice compare of Base.
        let mut signed = a.clone();
        signed[3] = 0.0;
        assert!(s.matches(&signed, 4));
        assert!(s.matches_sparse(&signed, 4, &nonzero));
        // Changed value at a stored position.
        let mut changed = a.clone();
        changed[5] = 1.5;
        assert!(!s.matches(&changed, 4));
        assert!(!s.matches_sparse(&changed, 4, &nonzero));
        // New position (list grew): zero there still matches, a value does not.
        let mut grown: Vec<usize> = nonzero.clone();
        grown.push(2);
        grown.sort_unstable();
        assert!(s.matches_sparse(&a, 4, &grown));
        let mut extra = a.clone();
        extra[2] = 1.0;
        assert!(!s.matches(&extra, 4));
        assert!(!s.matches_sparse(&extra, 4, &grown));
        // NaN never matches.
        let mut nan = a.clone();
        nan[0] = f64::NAN;
        assert!(!s.matches_sparse(&nan, 4, &nonzero));
        // Wrong size never matches.
        assert!(!s.matches_sparse(&a[..9], 3, &nonzero));
    }

    #[test]
    fn plan_failure_in_solve_falls_back_to_dense_bits() {
        let (a, stamped, nonzero) = matrix();
        let mut s = LinearSolver::new();
        s.factor_sparse(&a, 4, &stamped, LinearBackend::Plan, &nonzero)
            .unwrap();
        assert!(s.using_plan());
        let fallbacks = s.plan_fallbacks();
        // Inaccurate plan: refinement cannot converge and a rebuild fails (non-finite values).
        s.plan.gathered.iter_mut().for_each(|v| *v = f64::NAN);
        let x = s.solve(RHS.to_vec()).unwrap();
        assert_eq!(bits(&x), bits(&dense_solution()));
        assert!(!s.using_plan());
        assert_eq!(s.plan_fallbacks(), fallbacks + 1);
        assert!(s.matches_sparse(&a, 4, &nonzero));
    }

    #[test]
    fn failing_sparse_factor_reports_and_does_not_match() {
        let singular = vec![1.0, 1.0, 1.0, 1.0];
        let all = [0, 1, 2, 3];
        let mut s = LinearSolver::new();
        s.factor_sparse(
            &[2.0, 0.0, 0.0, 2.0],
            2,
            &[true; 4],
            LinearBackend::Dense,
            &[0, 3],
        )
        .unwrap();
        let err = s
            .factor_sparse(&singular, 2, &[true; 4], LinearBackend::Dense, &all)
            .unwrap_err();
        assert_eq!(err.message(), "MNA singular or ill-conditioned matrix");
        assert!(!s.matches_sparse(&singular, 2, &all));
        assert!(!s.matches_sparse(&[2.0, 0.0, 0.0, 2.0], 2, &[0, 3]));
        let mut b = vec![1.0, 2.0];
        let err = s.solve_in_place(&mut b).unwrap_err();
        assert_eq!(err.message(), "incorrect RHS size");
        assert_eq!(b, vec![1.0, 2.0]);
        let err = s
            .factor_sparse(
                &[1.0, f64::NAN, 0.0, 1.0],
                2,
                &[true; 4],
                LinearBackend::Dense,
                &all,
            )
            .unwrap_err();
        assert_eq!(err.message(), "MNA has NaN or infinite coefficients");
    }

    #[test]
    fn wrong_rhs_size_in_place_is_rejected() {
        let (a, stamped, nonzero) = matrix();
        let mut s = LinearSolver::new();
        s.factor_sparse(&a, 4, &stamped, LinearBackend::Dense, &nonzero)
            .unwrap();
        let mut b = vec![1.0; 3];
        let err = s.solve_in_place(&mut b).unwrap_err();
        assert_eq!(err.message(), "incorrect RHS size");
        assert_eq!(b, vec![1.0; 3]);
        assert!(s.matches(&a, 4));
    }
}
