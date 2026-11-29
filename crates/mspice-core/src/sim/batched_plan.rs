// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Port of `sim/batched_plan.hpp` and `src/sim/batched_plan.cpp` (feasibility study for the
//! batch benchmark): the operation list of one [`SparsePlan`] applied to `w` matrices with the
//! same pattern at once.
//!
//! Values are stored structure-of-arrays: slot `s` of variant `j` lives at `v[s * w + j]`, the
//! right-hand side at `rhs[r * w + j]`. Each operation is one lane loop over the `w` variants
//! (see [`crate::sim::plan_kernel`]). The arithmetic per variant is the arithmetic of
//! [`SparsePlan::factor`] and [`SparsePlan::solve`]; the C++ scalar/SIMD kernel switch is not
//! ported (the lane loops are plain loops that the compiler vectorises).

#![allow(clippy::needless_range_loop)]
// index loops mirror the C++ loops over several arrays
// The lane kernels use unchecked row access (solver kernel). Index ranges are checked by
// `SparsePlan::build`; `BatchedPlan::new` checks that the rows of each operation are distinct.
#![allow(unsafe_code)]

use crate::error::{invalid, Result};
use crate::sim::plan_kernel::{div_rows, sub_prod_rows};
use crate::sim::sparse_plan::SparsePlan;

/// Batched fixed-structure LU over `w` variants with the operation lists of one plan.
///
/// ```
/// use mspice_core::sim::batched_plan::BatchedPlan;
/// use mspice_core::sim::sparse_plan::{Pattern, SparsePlan};
/// let p = Pattern { n: 2, row: vec![0, 0, 1, 1], col: vec![0, 1, 0, 1] };
/// let plan = SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).unwrap();
/// let batch = BatchedPlan::new(&plan).unwrap();
/// // two variants: [2 1; 1 3] and [4 0; 0 2], slot-major layout v[s * 2 + j]
/// let a0 = [2.0, 4.0]; let a1 = [1.0, 0.0]; let a2 = [1.0, 0.0]; let a3 = [3.0, 2.0];
/// let mut v = vec![0.0; plan.slots() * 2];
/// for (s, row) in [a0, a1, a2, a3].iter().enumerate() {
///     v[s * 2..s * 2 + 2].copy_from_slice(row);
/// }
/// let mut ok = [false; 2];
/// assert_eq!(batch.factor(&mut v, 2, &mut ok).unwrap(), 2);
/// // b0 = [3; 4], b1 = [8; 4]  ->  x0 = [1; 1], x1 = [2; 2]
/// let mut rhs = vec![3.0, 8.0, 4.0, 4.0];
/// batch.solve(&v, 2, &mut rhs).unwrap();
/// assert!((rhs[0] - 1.0).abs() < 1e-12 && (rhs[1] - 2.0).abs() < 1e-12);
/// ```
#[derive(Debug, Clone)]
pub struct BatchedPlan {
    n: usize,
    nnz: usize,
    slots: usize,
    perm_r: Vec<usize>,
    perm_c: Vec<usize>,
    diag: Vec<usize>,
    orig_row_ptr: Vec<usize>,
    build_ratio: Vec<f64>,
    ldiv_ptr: Vec<usize>,
    ldiv: Vec<usize>,
    upd_ptr: Vec<usize>,
    upd: Vec<usize>,
    fwd_ptr: Vec<usize>,
    fwd: Vec<usize>,
    bwd_ptr: Vec<usize>,
    bwd: Vec<usize>,
}

impl BatchedPlan {
    /// Copy the operation lists of a built [`SparsePlan`].
    ///
    /// # Errors
    /// [`crate::Error::InvalidArgument`] if the plan has dimension zero, or if an operation
    /// reads and writes the same row (not produced by [`SparsePlan::build`]).
    pub fn new(plan: &SparsePlan) -> Result<Self> {
        let p = plan.raw_parts();
        if p.n == 0 {
            return invalid("BatchedPlan: plan not built");
        }
        let batch = Self {
            n: p.n,
            nnz: p.nnz,
            slots: p.slots,
            perm_r: p.perm_r.to_vec(),
            perm_c: p.perm_c.to_vec(),
            diag: p.diag.to_vec(),
            orig_row_ptr: p.orig_row_ptr.to_vec(),
            build_ratio: p.build_ratio.to_vec(),
            ldiv_ptr: p.ldiv_ptr.to_vec(),
            ldiv: p.ldiv.to_vec(),
            upd_ptr: p.upd_ptr.to_vec(),
            upd: p.upd.to_vec(),
            fwd_ptr: p.fwd_ptr.to_vec(),
            fwd: p.fwd.to_vec(),
            bwd_ptr: p.bwd_ptr.to_vec(),
            bwd: p.bwd.to_vec(),
        };
        batch.check_distinct_rows()?;
        Ok(batch)
    }

    /// The lane kernels write one row while reading others: the written row must differ from
    /// the read rows of the same operation (the index ranges themselves are checked by
    /// [`SparsePlan::build`]).
    fn check_distinct_rows(&self) -> Result<()> {
        let ok_slot = (0..self.n).all(|k| {
            let ldiv = self.ldiv_ptr[k]..self.ldiv_ptr[k + 1];
            let upd = self.upd_ptr[k]..self.upd_ptr[k + 1];
            let fwd = self.fwd_ptr[k]..self.fwd_ptr[k + 1];
            let bwd = self.bwd_ptr[k]..self.bwd_ptr[k + 1];
            self.ldiv[ldiv].iter().all(|&i| i != self.diag[k])
                && self.upd[upd]
                    .chunks_exact(3)
                    .all(|t| t[0] != t[1] && t[0] != t[2])
                && self.fwd[fwd].chunks_exact(2).all(|p| p[1] != k)
                && self.bwd[bwd].chunks_exact(2).all(|p| p[1] != k)
        });
        if ok_slot {
            Ok(())
        } else {
            invalid("BatchedPlan: an operation reads and writes the same row")
        }
    }

    /// Factor `w` matrices in place (layout `v[s * w + j]`).
    ///
    /// The same operations and pivot checks as [`SparsePlan::factor`] run for every variant. A
    /// failing variant does not stop the others; its `ok` flag is `false` and its values are
    /// meaningless. The fill-in slots are cleared here.
    ///
    /// # Errors
    /// [`crate::Error::InvalidArgument`] if `w` is zero or the buffers are too short.
    pub fn factor(&self, v: &mut [f64], w: usize, ok: &mut [bool]) -> Result<usize> {
        if w < 1 || v.len() < self.slots * w || ok.len() < w {
            return invalid("BatchedPlan::factor: bad arguments");
        }
        let mut scale = vec![0.0_f64; self.n * w];
        for f in ok.iter_mut().take(w) {
            *f = true;
        }
        // Row scale and finiteness of the original entries, per variant.
        for r in 0..self.n {
            for s in self.orig_row_ptr[r]..self.orig_row_ptr[r + 1] {
                for j in 0..w {
                    let a = v[s * w + j].abs();
                    let sc = &mut scale[r * w + j];
                    *sc = if a > *sc { a } else { *sc };
                    ok[j] &= a <= f64::MAX;
                }
            }
        }
        for x in &mut v[self.nnz * w..self.slots * w] {
            *x = 0.0;
        }
        for k in 0..self.n {
            let g = SparsePlan::GROWTH_TOL * self.build_ratio[k];
            for j in 0..w {
                // Same acceptance test as SparsePlan::factor(), without branches.
                let a = v[self.diag[k] * w + j].abs();
                let s = scale[self.perm_r[k] * w + j];
                let good = (a <= f64::MAX)
                    & (a != 0.0)
                    & (a >= SparsePlan::ROW_SCALE_TOL * s)
                    & (a >= g * s);
                ok[j] &= good;
            }
            // No safe reference into `v` is used below: the lane kernels write through `p`.
            let p = v.as_mut_ptr();
            for &dst in &self.ldiv[self.ldiv_ptr[k]..self.ldiv_ptr[k + 1]] {
                // SAFETY: the row `dst` is a slot below `slots` (checked by `SparsePlan::build`),
                // it differs from the pivot row `diag[k]` (checked by `new`), and `v` holds
                // `slots * w` values (checked above).
                unsafe { div_rows(p, dst, p.cast_const(), self.diag[k], w) };
            }
            for t in self.upd[self.upd_ptr[k]..self.upd_ptr[k + 1]].chunks_exact(3) {
                // SAFETY: as above; the destination row differs from both source rows (checked
                // by `new`), so the lane slices do not overlap.
                unsafe { sub_prod_rows(p, t[0], p.cast_const(), t[1], p.cast_const(), t[2], w) };
            }
        }
        Ok(ok.iter().take(w).filter(|&&f| f).count())
    }

    /// Solve `A_j x_j = b_j` for all `w` variants after [`factor`](Self::factor).
    ///
    /// `rhs` holds `n * w` entries `rhs[r * w + j]`: `b` on entry, `x` on exit.
    ///
    /// # Errors
    /// [`crate::Error::InvalidArgument`] if `w` is zero or the buffers are too short.
    pub fn solve(&self, v: &[f64], w: usize, rhs: &mut [f64]) -> Result<()> {
        if w < 1 || v.len() < self.slots * w || rhs.len() < self.n * w {
            return invalid("BatchedPlan::solve: bad arguments");
        }
        let mut work = vec![0.0_f64; self.n * w];

        let vp = v.as_ptr();
        for k in 0..self.n {
            // L z = P b, unit diagonal.
            for j in 0..w {
                work[k * w + j] = rhs[self.perm_r[k] * w + j];
            }
            let wp = work.as_mut_ptr();
            for pr in self.fwd[self.fwd_ptr[k]..self.fwd_ptr[k + 1]].chunks_exact(2) {
                // SAFETY: `work` (row `k`) is written and the source row `pr[1]` is read from the
                // same buffer; they differ (checked by `new`). `v` is another buffer and its row
                // index `pr[0]` is below `slots` (checked by `SparsePlan::build`).
                unsafe { sub_prod_rows(wp, k, vp, pr[0], wp.cast_const(), pr[1], w) };
            }
        }
        for k in (0..self.n).rev() {
            // U y = z.
            let wp = work.as_mut_ptr();
            for pr in self.bwd[self.bwd_ptr[k]..self.bwd_ptr[k + 1]].chunks_exact(2) {
                // SAFETY: as in the forward sweep (source rows differ from `k`, checked by `new`;
                // the factor row is in the other buffer).
                unsafe { sub_prod_rows(wp, k, vp, pr[0], wp.cast_const(), pr[1], w) };
            }
            // SAFETY: the pivot row `diag[k]` of `v` is below `slots` and `work` row `k` is
            // written; they are different buffers.
            unsafe { div_rows(work.as_mut_ptr(), k, vp, self.diag[k], w) };
        }
        for k in 0..self.n {
            for j in 0..w {
                rhs[self.perm_c[k] * w + j] = work[k * w + j];
            }
        }
        Ok(())
    }

    /// Number of slots per variant including fill-in.
    #[must_use]
    pub fn slots(&self) -> usize {
        self.slots
    }

    /// Number of original pattern entries per variant.
    #[must_use]
    pub fn nnz(&self) -> usize {
        self.nnz
    }

    /// Matrix dimension.
    #[must_use]
    pub fn size(&self) -> usize {
        self.n
    }

    /// Multiply-subtract updates per variant and factor.
    #[must_use]
    pub fn update_count(&self) -> usize {
        self.upd.len() / 3
    }

    /// Divisions by a pivot per variant and factor.
    #[must_use]
    pub fn division_count(&self) -> usize {
        self.ldiv.len()
    }

    /// Multiply-subtract operations per variant and solve (L and U together).
    #[must_use]
    pub fn solve_mac_count(&self) -> usize {
        (self.fwd.len() + self.bwd.len()) / 2
    }
}
