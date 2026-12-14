// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/batched_plan_test.cpp (ctest `batched_plan`): 64 variants of one MNA pattern
//! through the batched kernel must match the per-variant SparsePlan (relative 1e-12, identical
//! ok flags) for chunk widths 64, 13, 8 and 1. The C++ scalar and SIMD kernels have the same
//! arithmetic here, so the single Rust kernel is checked against the same reference.
#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::needless_range_loop)]

mod support;

use lohuwika_core::sim::batched_plan::BatchedPlan;
use lohuwika_core::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};
use support::mna::{gather, make_structure, stamp};
use support::{uniform_real, Mt19937_64};

/// Relative max-norm difference between `x` and `y`.
fn rel_diff(x: &[f64], y: &[f64]) -> f64 {
    let (mut d, mut s) = (0.0_f64, 0.0_f64);
    for i in 0..x.len() {
        d = d.max((x[i] - y[i]).abs());
        s = s.max(y[i].abs());
    }
    d / s.max(1e-300)
}

/// Batched factor and solve in chunks of width `chunk`, compared with the per-variant results.
/// Returns the worst relative difference, or `None` if an ok flag differs.
fn check(
    bp: &BatchedPlan,
    vals: &[Vec<f64>],
    rhs: &[Vec<f64>],
    reference: &[Vec<f64>],
    ref_ok: &[bool],
    chunk: usize,
) -> Option<f64> {
    let nv = vals.len();
    let (n, slots) = (bp.size(), bp.slots());
    let mut worst = 0.0_f64;
    let mut j0 = 0;
    while j0 < nv {
        let w = chunk.min(nv - j0);
        let mut v = vec![7.0; slots * w];
        let mut x = vec![0.0; n * w];
        for j in 0..w {
            for s in 0..bp.nnz() {
                v[s * w + j] = vals[j0 + j][s];
            }
            for r in 0..n {
                x[r * w + j] = rhs[j0 + j][r];
            }
        }
        let mut ok = vec![false; w];
        bp.factor(&mut v, w, &mut ok).unwrap();
        bp.solve(&v, w, &mut x).unwrap();
        for j in 0..w {
            if ok[j] != ref_ok[j0 + j] {
                return None;
            }
            if !ok[j] {
                continue;
            }
            let xj: Vec<f64> = (0..n).map(|r| x[r * w + j]).collect();
            worst = worst.max(rel_diff(&xj, &reference[j0 + j]));
        }
        j0 += w;
    }
    Some(worst)
}

#[test]
fn batched_matches_sparse_plan_per_variant() {
    let mut rng = Mt19937_64::new(25);
    let (n, nv) = (120, 64);
    let m = make_structure(&mut rng, n, 210);
    let (mut a, mut used) = (Vec::new(), Vec::new());
    stamp(&m, &mut rng, &mut a, &mut used);
    let p: Pattern = pattern_from_stamped(&used, n).unwrap();
    let mut v0 = vec![0.0; p.row.len()];
    gather(&p, &a, &mut v0);
    let plan = SparsePlan::build(&p, &v0).unwrap();
    let bp = BatchedPlan::new(&plan).unwrap();
    let mut vals = Vec::new();
    let mut rhs = Vec::new();
    let mut reference = Vec::new();
    let mut ref_ok = Vec::new();
    for j in 0..nv {
        let (mut a2, mut used2) = (Vec::new(), Vec::new());
        stamp(&m, &mut rng, &mut a2, &mut used2);
        assert_eq!(used2, used);
        let mut v = vec![0.0; plan.slots()];
        gather(&p, &a2, &mut v);
        if j == 17 {
            // All-zero matrix: every pivot vanishes.
            v.iter_mut().for_each(|x| *x = 0.0);
        }
        if j == 40 {
            v[3] = f64::NAN;
        }
        let b: Vec<f64> = (0..n).map(|_| uniform_real(&mut rng, -1.0, 1.0)).collect();
        let mut work = v.clone();
        let ok = plan.factor(&mut work);
        let mut xr = b.clone();
        if ok {
            plan.solve(&work, &mut xr);
        }
        vals.push(v);
        rhs.push(b);
        reference.push(xr);
        ref_ok.push(ok);
    }
    assert!(!ref_ok[17] && !ref_ok[40]);
    for chunk in [64, 13, 8, 1] {
        let d = check(&bp, &vals, &rhs, &reference, &ref_ok, chunk)
            .unwrap_or_else(|| panic!("ok flags differ (chunk {chunk})"));
        assert!(d < 1e-12, "chunk {chunk}: rel diff {d:e}");
    }
    let good = ref_ok.iter().filter(|&&f| f).count();
    assert_eq!(good, nv - 2, "two variants are singular or non-finite");
}

#[test]
fn zero_width_and_short_buffers_are_rejected() {
    let p = Pattern {
        n: 2,
        row: vec![0, 0, 1, 1],
        col: vec![0, 1, 0, 1],
    };
    let plan = SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).unwrap();
    let bp = BatchedPlan::new(&plan).unwrap();
    let mut v = vec![0.0; plan.slots()];
    let mut ok = [false];
    assert_eq!(
        bp.factor(&mut v, 0, &mut ok).unwrap_err().message(),
        "BatchedPlan::factor: bad arguments"
    );
    assert_eq!(
        bp.solve(&v, 0, &mut [0.0, 0.0]).unwrap_err().message(),
        "BatchedPlan::solve: bad arguments"
    );
    // A width whose products with `slots` (4) and `n` (2) wrap to zero is rejected, not
    // accepted with buffers of length zero.
    let huge = 1usize << (usize::BITS - 1);
    assert_eq!(
        bp.solve(&v, huge, &mut []).unwrap_err().message(),
        "BatchedPlan::solve: bad arguments"
    );
    assert_eq!(
        bp.factor(&mut [], huge, &mut []).unwrap_err().message(),
        "BatchedPlan::factor: bad arguments"
    );
}
