// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Unchecked inner loops of the fixed-structure LU kernels ([`SparsePlan`] and
//! [`BatchedPlan`]), the only `unsafe` code of the solver.
//!
//! The index lists of a plan are checked once, when the plan is built: every slot and row
//! index is in range, and in the lane-wise kernels the row written by an operation differs
//! from the rows it reads (see `validate_*` in the plan modules). The functions here rely on
//! those checks to skip bounds checks in the innermost loops. The arithmetic is the plain
//! arithmetic of the checked loops, so the results are the same bit for bit.
//!
//! [`SparsePlan`]: super::sparse_plan::SparsePlan
//! [`BatchedPlan`]: super::batched_plan::BatchedPlan

#![allow(unsafe_code)]

/// `v[dst] -= v[a] * v[b]` on one scalar slot.
///
/// # Safety
/// `dst`, `a` and `b` are less than `v.len()`. (Reading `a` and `b` before writing `dst` makes
/// the same slot allowed for `dst` and an operand.)
#[inline]
pub(crate) unsafe fn sub_prod_scalar(v: &mut [f64], dst: usize, a: usize, b: usize) {
    debug_assert!(dst < v.len() && a < v.len() && b < v.len());
    let p = v.as_mut_ptr();
    // SAFETY: the indices are in range (caller contract, checked in debug builds above).
    let prod = *p.add(a) * *p.add(b);
    *p.add(dst) -= prod;
}

/// `v[dst] /= piv` on one scalar slot.
///
/// # Safety
/// `dst < v.len()`.
#[inline]
pub(crate) unsafe fn div_scalar(v: &mut [f64], dst: usize, piv: f64) {
    debug_assert!(dst < v.len());
    let p = v.as_mut_ptr();
    // SAFETY: the index is in range (caller contract).
    *p.add(dst) /= piv;
}

/// Lane-wise `dst[j] -= a[j] * b[j]` for `j < w`, with row `r` of a buffer at `base + r * w`.
///
/// # Safety
/// For every row index used, `(row + 1) * w` is at most the length of the buffer it
/// addresses. When `dst_p` and `a_p` (or `b_p`) address the same allocation, `dst != a`
/// (`dst != b`), so the written row does not overlap a read row; reads of a shared row are
/// allowed.
#[inline]
pub(crate) unsafe fn sub_prod_rows(
    dst_p: *mut f64,
    dst: usize,
    a_p: *const f64,
    a: usize,
    b_p: *const f64,
    b: usize,
    w: usize,
) {
    // SAFETY: the rows are in range and, per the contract, the written row does not overlap
    // the rows read through the same allocation.
    if w == 1 {
        // One lane: the scalar operation, without slices.
        let prod = *a_p.add(a) * *b_p.add(b);
        *dst_p.add(dst) -= prod;
        return;
    }
    let d = std::slice::from_raw_parts_mut(dst_p.add(dst * w), w);
    let x = std::slice::from_raw_parts(a_p.add(a * w), w);
    let y = std::slice::from_raw_parts(b_p.add(b * w), w);
    // Each lane is independent, so the grouping of lanes does not change any result. On x86_64
    // eight lanes per step in SSE2 registers (measured faster than the auto-vectorised loop,
    // see engine-golden/BENCHMARK.md); elsewhere four lanes per step in plain code.
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::{_mm_loadu_pd, _mm_mul_pd, _mm_storeu_pd, _mm_sub_pd};
        let (dp, xp, yp) = (d.as_mut_ptr(), x.as_ptr(), y.as_ptr());
        let mut j = 0;
        while j + 8 <= w {
            // SSE2 is part of the x86_64 baseline. Separate multiply and subtract (no FMA), so
            // every lane is rounded exactly as `o -= s * t`.
            let p0 = _mm_mul_pd(_mm_loadu_pd(xp.add(j)), _mm_loadu_pd(yp.add(j)));
            let p1 = _mm_mul_pd(_mm_loadu_pd(xp.add(j + 2)), _mm_loadu_pd(yp.add(j + 2)));
            let p2 = _mm_mul_pd(_mm_loadu_pd(xp.add(j + 4)), _mm_loadu_pd(yp.add(j + 4)));
            let p3 = _mm_mul_pd(_mm_loadu_pd(xp.add(j + 6)), _mm_loadu_pd(yp.add(j + 6)));
            _mm_storeu_pd(dp.add(j), _mm_sub_pd(_mm_loadu_pd(dp.add(j)), p0));
            _mm_storeu_pd(dp.add(j + 2), _mm_sub_pd(_mm_loadu_pd(dp.add(j + 2)), p1));
            _mm_storeu_pd(dp.add(j + 4), _mm_sub_pd(_mm_loadu_pd(dp.add(j + 4)), p2));
            _mm_storeu_pd(dp.add(j + 6), _mm_sub_pd(_mm_loadu_pd(dp.add(j + 6)), p3));
            j += 8;
        }
        for ((o, &s), &t) in d[j..].iter_mut().zip(&x[j..]).zip(&y[j..]) {
            *o -= s * t;
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let mut dc = d.chunks_exact_mut(4);
        let mut xc = x.chunks_exact(4);
        let mut yc = y.chunks_exact(4);
        for ((o, s), t) in (&mut dc).zip(&mut xc).zip(&mut yc) {
            let p0 = s[0] * t[0];
            let p1 = s[1] * t[1];
            let p2 = s[2] * t[2];
            let p3 = s[3] * t[3];
            o[0] -= p0;
            o[1] -= p1;
            o[2] -= p2;
            o[3] -= p3;
        }
        for ((o, &s), &t) in dc
            .into_remainder()
            .iter_mut()
            .zip(xc.remainder())
            .zip(yc.remainder())
        {
            *o -= s * t;
        }
    }
}

/// Lane-wise `dst[j] /= piv[j]` for `j < w`; the same contract as [`sub_prod_rows`] with
/// `dst != piv` when both address one allocation.
///
/// # Safety
/// See [`sub_prod_rows`].
#[inline]
pub(crate) unsafe fn div_rows(
    dst_p: *mut f64,
    dst: usize,
    piv_p: *const f64,
    piv: usize,
    w: usize,
) {
    // SAFETY: as in `sub_prod_rows`.
    let d = std::slice::from_raw_parts_mut(dst_p.add(dst * w), w);
    let q = std::slice::from_raw_parts(piv_p.add(piv * w), w);
    for (o, &p) in d.iter_mut().zip(q) {
        *o /= p;
    }
}
