// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of `sim/sparse_plan.hpp` and `src/sim/sparse_plan.cpp`: fixed-structure sparse LU as a
//! precomputed operation list.
//!
//! [`SparsePlan::build`] chooses a Markowitz ordering with threshold pivoting on one numeric
//! matrix and computes the symbolic fill once. [`SparsePlan::factor`] and
//! [`SparsePlan::solve`] then only walk flat index arrays. The floating-point operations and
//! their order are those of the C++ code.

#![allow(clippy::needless_range_loop)]
// index loops mirror the C++ loops over several arrays
// The factor loops use unchecked slot accesses (solver kernel). Every index list is checked
// once by `SparsePlan::validate` at build time; see the SAFETY comments of the loops.
#![allow(unsafe_code)]

use crate::error::{invalid, Error, Result};
use crate::sim::plan_kernel::{div_scalar, sub_prod_scalar};
use std::cell::RefCell;

thread_local! {
    // Scratch vectors of factor() and solve() for plans larger than `STACK_SCRATCH`: reused per
    // thread, as the C++ thread_local buffers, so a call does not allocate.
    static FACTOR_SCALE: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static SOLVE_WORK: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
}

/// Largest plan dimension whose scratch vector lives on the stack. Smaller plans do not touch
/// `thread_local!`: on targets without native TLS (x86_64-pc-windows-gnu) every access goes
/// through the OS TLS API and a process-wide atomic counter, which costs more than the factor
/// of a small plan once many threads call it at the same time.
const STACK_SCRATCH: usize = 256;

/// Run `f` on a zeroed scratch slice of `n` entries: on the stack for `n <= STACK_SCRATCH`,
/// otherwise in the thread-local vector `tls`.
fn with_scratch<R>(
    n: usize,
    tls: &'static std::thread::LocalKey<RefCell<Vec<f64>>>,
    f: impl FnOnce(&mut [f64]) -> R,
) -> R {
    if n <= STACK_SCRATCH {
        let mut buf = [0.0; STACK_SCRATCH];
        f(&mut buf[..n])
    } else {
        tls.with(|cell| {
            let mut v = cell.borrow_mut();
            v.clear();
            v.resize(n, 0.0);
            f(&mut v)
        })
    }
}

/// Sparsity pattern of an n x n matrix in coordinate form.
///
/// Entries are sorted by (row, column) and unique. Entry `i` is slot `i` of a [`SparsePlan`]
/// built from this pattern, so callers fill the first `row.len()` slots in pattern order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Pattern {
    /// Matrix dimension.
    pub n: usize,
    /// Row index of each entry.
    pub row: Vec<usize>,
    /// Column index of each entry.
    pub col: Vec<usize>,
}

/// Read a [`Pattern`] from a dense row-major stamp mask (`true` marks a structural entry).
///
/// ```
/// use lohuwika_core::sim::sparse_plan::pattern_from_stamped;
/// let p = pattern_from_stamped(&[true, false, true, true], 2).unwrap();
/// assert_eq!(p.row, vec![0, 1, 1]);
/// assert_eq!(p.col, vec![0, 0, 1]);
/// ```
///
/// # Errors
/// [`Error::InvalidArgument`] when `n` is zero or the mask length is not `n * n`.
pub fn pattern_from_stamped(stamped: &[bool], n: usize) -> Result<Pattern> {
    if n == 0 || stamped.len() != n * n {
        return invalid("pattern_from_stamped: size mismatch");
    }
    let mut p = Pattern {
        n,
        row: Vec::new(),
        col: Vec::new(),
    };
    for r in 0..n {
        for c in 0..n {
            if stamped[r * n + c] {
                p.row.push(r);
                p.col.push(c);
            }
        }
    }
    Ok(p)
}

/// Fixed-structure sparse LU as an operation list.
///
/// Built once per pattern; the plan is immutable afterwards and can be shared between
/// threads, each thread owning its value array.
///
/// ```
/// use lohuwika_core::sim::sparse_plan::{Pattern, SparsePlan};
/// // [2 1; 1 3] x = [3; 4]  ->  x = [1; 1]
/// let p = Pattern { n: 2, row: vec![0, 0, 1, 1], col: vec![0, 1, 0, 1] };
/// let values = [2.0, 1.0, 1.0, 3.0];
/// let plan = SparsePlan::build(&p, &values).unwrap();
/// let mut vals = vec![0.0; plan.slots()];
/// vals[..4].copy_from_slice(&values);
/// assert!(plan.factor(&mut vals));
/// let mut x = vec![3.0, 4.0];
/// plan.solve(&vals, &mut x);
/// assert!((x[0] - 1.0).abs() < 1e-12 && (x[1] - 1.0).abs() < 1e-12);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct SparsePlan {
    n: usize,
    nnz: usize,
    slots: usize,
    perm_r: Vec<usize>,
    perm_c: Vec<usize>,
    diag: Vec<usize>,
    build_ratio: Vec<f64>,
    orig_row_ptr: Vec<usize>,
    ldiv_ptr: Vec<usize>,
    ldiv: Vec<usize>,
    upd_ptr: Vec<usize>,
    /// Triples (destination slot, L slot, U slot): `v[dst] -= v[l] * v[u]`.
    upd: Vec<usize>,
    fwd_ptr: Vec<usize>,
    /// Pairs (L slot, source step).
    fwd: Vec<usize>,
    bwd_ptr: Vec<usize>,
    /// Pairs (U slot, source step).
    bwd: Vec<usize>,
    csr_ptr: Vec<usize>,
    csr_col: Vec<usize>,
    csr_slot: Vec<usize>,
}

impl SparsePlan {
    /// Bytes held on the heap (vector lengths), for snapshot sizes (LoHuWiKa#029).
    pub(crate) fn heap_bytes(&self) -> usize {
        use std::mem::size_of_val as b;
        b(&self.perm_r[..])
            + b(&self.perm_c[..])
            + b(&self.diag[..])
            + b(&self.build_ratio[..])
            + b(&self.orig_row_ptr[..])
            + b(&self.ldiv_ptr[..])
            + b(&self.ldiv[..])
            + b(&self.upd_ptr[..])
            + b(&self.upd[..])
            + b(&self.fwd_ptr[..])
            + b(&self.fwd[..])
            + b(&self.bwd_ptr[..])
            + b(&self.bwd[..])
            + b(&self.csr_ptr[..])
            + b(&self.csr_col[..])
            + b(&self.csr_slot[..])
    }

    /// Pivot threshold: a candidate needs |a| >= `PIVOT_THRESHOLD` * max |active column|.
    pub const PIVOT_THRESHOLD: f64 = 1e-3;
    /// `factor` rejects |pivot| < `ROW_SCALE_TOL` * max |original row entry|.
    pub const ROW_SCALE_TOL: f64 = 1e-13;
    /// `factor` rejects pivots that shrank below `GROWTH_TOL` of the build pivot (both
    /// relative to their row scale).
    pub const GROWTH_TOL: f64 = 1e-6;

    /// Choose the ordering and the symbolic fill on one numeric matrix.
    ///
    /// Markowitz cost `(r-1)(c-1)` among entries with `|a| >= 1e-3 * max|active column|`;
    /// diagonal candidates are searched first (Sparse 1.3 style), off-diagonal pivots only
    /// when none qualifies. Ties: larger `|a|/max|column|`, then the smallest `(row, col)`.
    ///
    /// # Errors
    /// [`Error::InvalidArgument`] for a bad pattern (unsorted, duplicate or out-of-range
    /// entries), [`Error::Solver`] for non-finite values or when no acceptable pivot exists.
    pub fn build(pattern: &Pattern, values: &[f64]) -> Result<Self> {
        let n = pattern.n;
        let nnz = pattern.row.len();
        if n == 0 || pattern.col.len() != nnz || nnz == 0 || values.len() < nnz {
            return invalid("SparsePlan: invalid pattern");
        }
        for i in 0..nnz {
            let (r, c) = (pattern.row[i], pattern.col[i]);
            if r >= n || c >= n {
                return invalid("SparsePlan: index out of range");
            }
            if i > 0 && (pattern.row[i - 1], pattern.col[i - 1]) >= (r, c) {
                return invalid("SparsePlan: pattern not sorted/unique");
            }
            if !values[i].is_finite() {
                return Err(Error::Solver("SparsePlan: non-finite value".into()));
            }
        }
        let mut p = SparsePlan {
            n,
            nnz,
            slots: 0,
            perm_r: vec![0; n],
            perm_c: vec![0; n],
            diag: vec![0; n],
            build_ratio: vec![0.0; n],
            orig_row_ptr: vec![0; n + 1],
            ldiv_ptr: Vec::new(),
            ldiv: Vec::new(),
            upd_ptr: Vec::new(),
            upd: Vec::new(),
            fwd_ptr: Vec::new(),
            fwd: Vec::new(),
            bwd_ptr: Vec::new(),
            bwd: Vec::new(),
            csr_ptr: Vec::new(),
            csr_col: Vec::new(),
            csr_slot: Vec::new(),
        };
        // Dense work tables exist only during build; n is a few hundred for MNA systems.
        let at = |r: usize, c: usize| r * n + c;
        let mut id: Vec<Option<usize>> = vec![None; n * n];
        let mut val = vec![0.0_f64; n * n];
        let mut rows: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut cols: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut rcnt = vec![0_i64; n];
        let mut ccnt = vec![0_i64; n];
        let mut scale = vec![0.0_f64; n];
        for i in 0..nnz {
            let (r, c) = (pattern.row[i], pattern.col[i]);
            id[at(r, c)] = Some(i);
            val[at(r, c)] = values[i];
            rows[r].push(c);
            cols[c].push(r);
            rcnt[r] += 1;
            ccnt[c] += 1;
            scale[r] = max_f(scale[r], values[i].abs());
            p.orig_row_ptr[r + 1] = i + 1;
        }
        // Rows without entries keep the previous end offset.
        for r in 0..n {
            p.orig_row_ptr[r + 1] = p.orig_row_ptr[r + 1].max(p.orig_row_ptr[r]);
        }
        let mut slots = nnz;
        let mut act_r = vec![true; n];
        let mut act_c = vec![true; n];
        let mut ldiv: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut upd: Vec<Vec<usize>> = vec![Vec::new(); n];
        // Raw L entries (row, slot, step) and U entries (col, slot) per step; mapped to
        // solve-order source steps once the full ordering is known.
        let mut l_raw: Vec<(usize, usize, usize)> = Vec::new();
        let mut u_raw: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
        let mut lrows: Vec<usize> = Vec::new();
        let mut ucols: Vec<usize> = Vec::new();

        for k in 0..n {
            // Markowitz search with threshold pivoting: the diagonal candidates first, the
            // off-diagonal pivots only if no diagonal entry passes the threshold.
            let mut best = i64::MAX;
            let mut best_rel = 0.0_f64;
            let (mut br, mut bc) = (-1_i64, -1_i64);
            for pass in 0..2 {
                if br >= 0 {
                    break;
                }
                for c in 0..n {
                    if !act_c[c] || (pass == 0 && !act_r[c]) {
                        continue;
                    }
                    let mut cmax = 0.0_f64;
                    for &r in &cols[c] {
                        if act_r[r] {
                            cmax = max_f(cmax, val[at(r, c)].abs());
                        }
                    }
                    if cmax == 0.0 {
                        continue;
                    }
                    let thr = Self::PIVOT_THRESHOLD * cmax;
                    for &r in &cols[c] {
                        if !act_r[r] || (pass == 0 && r != c) {
                            continue;
                        }
                        let a = val[at(r, c)].abs();
                        if a == 0.0 || a < thr {
                            continue;
                        }
                        let cost = (rcnt[r] - 1) * (ccnt[c] - 1);
                        let rel = a / cmax;
                        let (ri, ci) = (r as i64, c as i64);
                        if cost < best
                            || (cost == best
                                && (rel > best_rel || (rel == best_rel && (ri, ci) < (br, bc))))
                        {
                            best = cost;
                            best_rel = rel;
                            br = ri;
                            bc = ci;
                        }
                    }
                }
            }
            if br < 0 {
                return Err(Error::Solver(
                    "SparsePlan: singular matrix, no acceptable pivot".into(),
                ));
            }
            let (br, bc) = (br as usize, bc as usize);
            let piv = val[at(br, bc)];
            p.perm_r[k] = br;
            p.perm_c[k] = bc;
            p.diag[k] = id[at(br, bc)].unwrap_or(0);
            p.build_ratio[k] = if scale[br] > 0.0 {
                piv.abs() / scale[br]
            } else {
                0.0
            };
            lrows.clear();
            ucols.clear();
            for &r in &cols[bc] {
                if act_r[r] && r != br {
                    lrows.push(r);
                }
            }
            for &c in &rows[br] {
                if act_c[c] && c != bc {
                    ucols.push(c);
                }
            }
            lrows.sort_unstable();
            ucols.sort_unstable();
            for &c in &ucols {
                u_raw[k].push((c, id[at(br, c)].unwrap_or(0)));
            }
            for &r in &lrows {
                let ls = id[at(r, bc)].unwrap_or(0);
                let m = val[at(r, bc)] / piv;
                val[at(r, bc)] = m;
                ldiv[k].push(ls);
                l_raw.push((r, ls, k));
                for &c in &ucols {
                    let dst = match id[at(r, c)] {
                        Some(d) => d,
                        None => {
                            // Symbolic fill-in, kept even if it cancels numerically.
                            let d = slots;
                            slots += 1;
                            id[at(r, c)] = Some(d);
                            rows[r].push(c);
                            cols[c].push(r);
                            rcnt[r] += 1;
                            ccnt[c] += 1;
                            d
                        }
                    };
                    let u_slot = id[at(br, c)].unwrap_or(0);
                    val[at(r, c)] -= m * val[at(br, c)];
                    upd[k].extend_from_slice(&[dst, ls, u_slot]);
                }
            }
            act_r[br] = false;
            act_c[bc] = false;
            for &c in &ucols {
                ccnt[c] -= 1;
            }
            for &r in &lrows {
                rcnt[r] -= 1;
            }
        }
        p.slots = slots;
        let (ldiv_ptr, ldiv_flat) = flatten(&ldiv);
        p.ldiv_ptr = ldiv_ptr;
        p.ldiv = ldiv_flat;
        let (upd_ptr, upd_flat) = flatten(&upd);
        p.upd_ptr = upd_ptr;
        p.upd = upd_flat;

        let mut step_r = vec![0_usize; n];
        let mut step_c = vec![0_usize; n];
        for k in 0..n {
            step_r[p.perm_r[k]] = k;
            step_c[p.perm_c[k]] = k;
        }
        let mut fwd: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut bwd: Vec<Vec<usize>> = vec![Vec::new(); n];
        for &(r, s, k) in &l_raw {
            // L(step_r[r], k) with k < step_r[r].
            fwd[step_r[r]].extend_from_slice(&[s, k]);
        }
        for k in 0..n {
            for &(c, s) in &u_raw[k] {
                // U(k, step_c[c]) with step_c[c] > k.
                bwd[k].extend_from_slice(&[s, step_c[c]]);
            }
        }
        let (fwd_ptr, fwd_flat) = flatten(&fwd);
        p.fwd_ptr = fwd_ptr;
        p.fwd = fwd_flat;
        let (bwd_ptr, bwd_flat) = flatten(&bwd);
        p.bwd_ptr = bwd_ptr;
        p.bwd = bwd_flat;

        p.csr_ptr = vec![0; n + 1];
        for r in 0..n {
            for c in 0..n {
                if let Some(s) = id[at(r, c)] {
                    p.csr_col.push(c);
                    p.csr_slot.push(s);
                }
            }
            p.csr_ptr[r + 1] = p.csr_col.len();
        }
        p.validate()?;
        Ok(p)
    }

    /// Check the index lists that the unchecked loops of [`factor`](Self::factor) and
    /// [`solve`](Self::solve) rely on: slot indices below `slots`, row and column indices
    /// below `n`, the triples and pairs complete, and the pointer lists monotone.
    fn validate(&self) -> Result<()> {
        fn pointers_ok(ptr: &[usize], n: usize, len: usize) -> bool {
            ptr.len() == n + 1
                && ptr[0] == 0
                && ptr[n] == len
                && ptr.windows(2).all(|w| w[0] <= w[1])
        }
        let (n, s) = (self.n, self.slots);
        let ok = self.diag.len() == n
            && self.perm_r.len() == n
            && self.perm_c.len() == n
            && self.diag.iter().all(|&d| d < s)
            && self.perm_r.iter().all(|&r| r < n)
            && self.perm_c.iter().all(|&c| c < n)
            && pointers_ok(&self.ldiv_ptr, n, self.ldiv.len())
            && self.ldiv.iter().all(|&i| i < s)
            && pointers_ok(&self.upd_ptr, n, self.upd.len())
            && self.upd.len() % 3 == 0
            && self.upd.iter().all(|&i| i < s)
            && pointers_ok(&self.fwd_ptr, n, self.fwd.len())
            && self.fwd.len() % 2 == 0
            && self.fwd.chunks_exact(2).all(|c| c[0] < s && c[1] < n)
            && pointers_ok(&self.bwd_ptr, n, self.bwd.len())
            && self.bwd.len() % 2 == 0
            && self.bwd.chunks_exact(2).all(|c| c[0] < s && c[1] < n)
            && self.upd_ptr.iter().all(|&p| p % 3 == 0)
            && self.fwd_ptr.iter().all(|&p| p % 2 == 0)
            && self.bwd_ptr.iter().all(|&p| p % 2 == 0);
        if ok {
            Ok(())
        } else {
            invalid("SparsePlan: index lists out of range")
        }
    }

    /// Factor in place. `vals` has `slots()` entries; the first `nnz()` hold the matrix in
    /// pattern order, the fill-in slots are cleared here.
    ///
    /// Returns `false` if a pivot is not finite, below `ROW_SCALE_TOL` times its row scale,
    /// or shrank below `GROWTH_TOL` times its build-time size. The caller then rebuilds the
    /// plan or falls back to dense LU.
    ///
    /// # Panics
    /// Panics if `vals.len() < self.slots()`; this is a programming error, not user input.
    #[must_use]
    pub fn factor(&self, vals: &mut [f64]) -> bool {
        with_scratch(self.n, &FACTOR_SCALE, |scale| self.factor_with(vals, scale))
    }

    /// `scale` has `n` entries, all zero.
    fn factor_with(&self, vals: &mut [f64], scale: &mut [f64]) -> bool {
        let v = &mut vals[..self.slots];
        for r in 0..self.n {
            for s in self.orig_row_ptr[r]..self.orig_row_ptr[r + 1] {
                if !v[s].is_finite() {
                    return false;
                }
                scale[r] = max_f(scale[r], v[s].abs());
            }
        }
        for x in &mut v[self.nnz..self.slots] {
            *x = 0.0;
        }
        for k in 0..self.n {
            let piv = v[self.diag[k]];
            let a = piv.abs();
            let s = scale[self.perm_r[k]];
            if !piv.is_finite()
                || a == 0.0
                || a < Self::ROW_SCALE_TOL * s
                || a < Self::GROWTH_TOL * self.build_ratio[k] * s
            {
                return false;
            }
            for &dst in &self.ldiv[self.ldiv_ptr[k]..self.ldiv_ptr[k + 1]] {
                // SAFETY: `ldiv` entries are slots below `slots` (checked by `validate`), and
                // `v` has `slots` entries (sliced at the top of this function).
                unsafe { div_scalar(v, dst, piv) };
            }
            for t in self.upd[self.upd_ptr[k]..self.upd_ptr[k + 1]].chunks_exact(3) {
                // SAFETY: `upd` entries are slots below `slots` (checked by `validate`, which
                // also checks that each step owns whole triples), and `v` has `slots` entries.
                unsafe { sub_prod_scalar(v, t[0], t[1], t[2]) };
            }
        }
        true
    }

    /// Solve `A x = b` with the slots of a successful [`factor`](Self::factor).
    ///
    /// `rhs` holds `b` on entry and `x` on exit (`n` entries).
    ///
    /// # Panics
    /// Panics if the slice lengths do not match the plan; a programming error.
    pub fn solve(&self, vals: &[f64], rhs: &mut [f64]) {
        with_scratch(self.n, &SOLVE_WORK, |w| self.solve_with(vals, rhs, w));
    }

    /// `w` has `n` entries, all zero.
    fn solve_with(&self, vals: &[f64], rhs: &mut [f64], w: &mut [f64]) {
        let v = &vals[..self.slots];
        for k in 0..self.n {
            // L z = P b, unit diagonal.
            let mut x = rhs[self.perm_r[k]];
            for p in self.fwd[self.fwd_ptr[k]..self.fwd_ptr[k + 1]].chunks_exact(2) {
                // SAFETY: `p[0]` is a slot below `slots` and `p[1]` a step below `n` (checked by
                // `validate`); `v` has `slots` entries and `w` has `n`.
                let prod = unsafe { *v.get_unchecked(p[0]) * *w.get_unchecked(p[1]) };
                x -= prod;
            }
            w[k] = x;
        }
        for k in (0..self.n).rev() {
            // U y = z.
            let mut x = w[k];
            for p in self.bwd[self.bwd_ptr[k]..self.bwd_ptr[k + 1]].chunks_exact(2) {
                // SAFETY: as in the forward sweep (checked by `validate`).
                let prod = unsafe { *v.get_unchecked(p[0]) * *w.get_unchecked(p[1]) };
                x -= prod;
            }
            w[k] = x / v[self.diag[k]];
        }
        for k in 0..self.n {
            rhs[self.perm_c[k]] = w[k];
        }
    }

    /// Slot of matrix entry (r, c) including fill-in, or `None` if it is not in the filled
    /// pattern.
    #[must_use]
    pub fn slot(&self, r: usize, c: usize) -> Option<usize> {
        if r >= self.n || c >= self.n {
            return None;
        }
        let cols = &self.csr_col[self.csr_ptr[r]..self.csr_ptr[r + 1]];
        cols.binary_search(&c)
            .ok()
            .map(|i| self.csr_slot[self.csr_ptr[r] + i])
    }

    /// Number of slots including fill-in.
    #[must_use]
    pub fn slots(&self) -> usize {
        self.slots
    }

    /// Number of original pattern entries (slots `0..nnz()`).
    #[must_use]
    pub fn nnz(&self) -> usize {
        self.nnz
    }

    /// Matrix dimension.
    #[must_use]
    pub fn size(&self) -> usize {
        self.n
    }

    /// Number of multiply-subtract updates per `factor` (cost measure).
    #[must_use]
    pub fn update_count(&self) -> usize {
        self.upd.len() / 3
    }

    /// FNV-1a hash over pattern, ordering and operation lists (cache key). The values hashed
    /// are the same as the C++ hash (each integer as 8 little-endian bytes).
    #[must_use]
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 1_469_598_103_934_665_603;
        for x in [self.n, self.nnz, self.slots] {
            fnv_mix(&mut h, std::iter::once(x));
        }
        for list in [
            &self.csr_ptr,
            &self.csr_col,
            &self.csr_slot,
            &self.perm_r,
            &self.perm_c,
            &self.diag,
            &self.ldiv_ptr,
            &self.ldiv,
            &self.upd_ptr,
            &self.upd,
            &self.fwd_ptr,
            &self.fwd,
            &self.bwd_ptr,
            &self.bwd,
        ] {
            fnv_mix(&mut h, list.iter().copied());
        }
        h
    }

    /// Borrowed view of the operation lists (crate-internal, used by the batched kernel).
    pub(crate) fn raw_parts(&self) -> PlanParts<'_> {
        PlanParts {
            ldiv_ptr: &self.ldiv_ptr,
            ldiv: &self.ldiv,
            upd_ptr: &self.upd_ptr,
            upd: &self.upd,
            diag: &self.diag,
            perm_r: &self.perm_r,
            perm_c: &self.perm_c,
            fwd_ptr: &self.fwd_ptr,
            fwd: &self.fwd,
            bwd_ptr: &self.bwd_ptr,
            bwd: &self.bwd,
            build_ratio: &self.build_ratio,
            orig_row_ptr: &self.orig_row_ptr,
            n: self.n,
            nnz: self.nnz,
            slots: self.slots,
        }
    }
}

/// Borrowed view of the operation lists, for the batched kernel.
pub(crate) struct PlanParts<'a> {
    pub ldiv_ptr: &'a [usize],
    pub ldiv: &'a [usize],
    pub upd_ptr: &'a [usize],
    pub upd: &'a [usize],
    pub diag: &'a [usize],
    pub perm_r: &'a [usize],
    pub perm_c: &'a [usize],
    pub fwd_ptr: &'a [usize],
    pub fwd: &'a [usize],
    pub bwd_ptr: &'a [usize],
    pub bwd: &'a [usize],
    pub build_ratio: &'a [f64],
    pub orig_row_ptr: &'a [usize],
    pub n: usize,
    pub nnz: usize,
    pub slots: usize,
}

/// `std::max(a, b)` for the non-NaN values used here: returns `b` only if `a < b`.
fn max_f(a: f64, b: f64) -> f64 {
    if a < b {
        b
    } else {
        a
    }
}

/// Flatten per-step lists into an offset array (`len + 1` entries) and one flat array.
fn flatten(lists: &[Vec<usize>]) -> (Vec<usize>, Vec<usize>) {
    let mut ptr = Vec::with_capacity(lists.len() + 1);
    let mut flat = Vec::new();
    ptr.push(0);
    for l in lists {
        flat.extend_from_slice(l);
        ptr.push(flat.len());
    }
    (ptr, flat)
}

/// Mix integers into an FNV-1a 64-bit hash, each as 8 bytes (two's complement, as C++).
fn fnv_mix(h: &mut u64, values: impl Iterator<Item = usize>) {
    for x in values {
        let u = x as i64 as u64;
        for b in 0..8 {
            *h ^= (u >> (8 * b)) & 0xff;
            *h = h.wrapping_mul(1_099_511_628_211);
        }
    }
}

#[cfg(test)]
mod validate_tests {
    use super::{Pattern, SparsePlan};
    use crate::sim::batched_plan::BatchedPlan;

    /// 2x2 full pattern with a diagonal-dominant matrix.
    fn plan() -> SparsePlan {
        let p = Pattern {
            n: 2,
            row: vec![0, 0, 1, 1],
            col: vec![0, 1, 0, 1],
        };
        SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).expect("plan builds")
    }

    #[test]
    fn a_built_plan_passes_validation() {
        assert!(plan().validate().is_ok());
    }

    #[test]
    fn slot_index_out_of_range_is_rejected() {
        let mut p = plan();
        let slots = p.slots;
        let first = p.upd.first_mut().expect("plan has updates");
        *first = slots;
        let err = p.validate().expect_err("out-of-range slot");
        assert_eq!(err.to_string(), "SparsePlan: index lists out of range");
    }

    #[test]
    fn incomplete_update_triple_is_rejected() {
        let mut p = plan();
        p.upd.push(0);
        let err = p.validate().expect_err("incomplete triple");
        assert_eq!(err.to_string(), "SparsePlan: index lists out of range");
    }

    #[test]
    fn batched_plan_rejects_a_division_by_its_own_row() {
        let mut p = plan();
        // Make the division target equal to the pivot slot of step 0 (an invalid operation).
        let pivot = p.diag[0];
        if let Some(first) = p.ldiv.first_mut() {
            *first = pivot;
        } else {
            p.ldiv.push(pivot);
            p.ldiv_ptr[1] = 1;
            for ptr in p.ldiv_ptr.iter_mut().skip(2) {
                *ptr = 1;
            }
        }
        let err = BatchedPlan::new(&p).expect_err("same row read and written");
        assert_eq!(
            err.to_string(),
            "BatchedPlan: an operation reads and writes the same row"
        );
    }
}
