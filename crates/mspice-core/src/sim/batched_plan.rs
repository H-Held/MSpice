// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Port of `sim/batched_plan.hpp` and `src/sim/batched_plan.cpp` (feasibility study for the
//! batch benchmark): the operation list of one [`SparsePlan`] applied to `w` matrices with the
//! same pattern at once.
//!
//! Values are stored structure-of-arrays: slot `s` of variant `j` lives at `v[s * w + j]`, the
//! right-hand side at `rhs[r * w + j]`. Each operation becomes one loop over the `w` variants.
//! The arithmetic per variant is the arithmetic of [`SparsePlan::factor`] and
//! [`SparsePlan::solve`]. The C++ scalar/SIMD kernel switch is not ported: the Rust loops are
//! the same loops, and the compiler may vectorise them without changing the result.

#![allow(clippy::needless_range_loop)] // index loops mirror the C++ loops over several arrays

use crate::error::{invalid, Result};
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
    /// [`crate::Error::InvalidArgument`] if the plan has dimension zero.
    pub fn new(plan: &SparsePlan) -> Result<Self> {
        let p = plan.raw_parts();
        if p.n == 0 {
            return invalid("BatchedPlan: plan not built");
        }
        Ok(Self {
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
        })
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
            for i in self.ldiv_ptr[k]..self.ldiv_ptr[k + 1] {
                for j in 0..w {
                    let piv = v[self.diag[k] * w + j];
                    v[self.ldiv[i] * w + j] /= piv;
                }
            }
            for i in (self.upd_ptr[k]..self.upd_ptr[k + 1]).step_by(3) {
                for j in 0..w {
                    let prod = v[self.upd[i + 1] * w + j] * v[self.upd[i + 2] * w + j];
                    v[self.upd[i] * w + j] -= prod;
                }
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
        for k in 0..self.n {
            // L z = P b, unit diagonal.
            for j in 0..w {
                work[k * w + j] = rhs[self.perm_r[k] * w + j];
            }
            for i in (self.fwd_ptr[k]..self.fwd_ptr[k + 1]).step_by(2) {
                for j in 0..w {
                    let prod = v[self.fwd[i] * w + j] * work[self.fwd[i + 1] * w + j];
                    work[k * w + j] -= prod;
                }
            }
        }
        for k in (0..self.n).rev() {
            // U y = z.
            for i in (self.bwd_ptr[k]..self.bwd_ptr[k + 1]).step_by(2) {
                for j in 0..w {
                    let prod = v[self.bwd[i] * w + j] * work[self.bwd[i + 1] * w + j];
                    work[k * w + j] -= prod;
                }
            }
            for j in 0..w {
                work[k * w + j] /= v[self.diag[k] * w + j];
            }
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
