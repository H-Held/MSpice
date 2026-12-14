// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#052: `SparseLu::refactor` rejects a NaN below the pivot (from `inf - inf` in the
//! update with finite inputs) as `bad pivot`, and `LinearSolver` falls back like for any
//! bad pivot.

use lohuwika_core::sim::linear_solver::{LinearBackend, LinearSolver};
use lohuwika_core::sim::sparse_lu::SparseLu;
use lohuwika_core::Error;

const N: usize = 4;

/// Row-major 4x4. Columns 0 and 1 have row 3 below the pivot (`l = row3 / 1`); column 2
/// holds `u02 = -big`, `u12 = big`, so row 3 of column 2 gets `0 - l*(-big) - l*big`:
/// with `l = 2` and `big = 1e308` that is `inf - inf = NaN`, while the pivot (row 2) is 1.
fn matrix(l: f64, big: f64) -> Vec<f64> {
    #[rustfmt::skip]
    let a = vec![
        1.0, 0.0, -big, 0.0,
        0.0, 1.0, big,  0.0,
        0.0, 0.0, 1.0,  0.0,
        l,   l,   0.0,  1.0,
    ];
    a
}

fn stamped() -> Vec<bool> {
    matrix(1.0, 1.0).iter().map(|&v| v != 0.0).collect()
}

fn residual(a: &[f64], x: &[f64], b: &[f64]) -> f64 {
    (0..N)
        .map(|r| ((0..N).map(|c| a[r * N + c] * x[c]).sum::<f64>() - b[r]).abs())
        .fold(0.0, f64::max)
}

fn analyzed() -> SparseLu {
    let mut lu = SparseLu::new(N, &stamped()).expect("new");
    lu.analyze(&matrix(0.5, 1.0)).expect("analyze");
    lu
}

#[test]
fn c1_nan_below_the_pivot_is_bad_pivot() {
    let mut lu = analyzed();
    match lu.refactor(&matrix(2.0, 1e308)) {
        Err(Error::Solver(m)) => assert_eq!(m, "bad pivot"),
        other => panic!("expected bad pivot, got {other:?}"),
    }
    assert!(!lu.ready());
}

#[test]
fn c2_normal_refactor_after_the_bad_one_is_correct() {
    let mut lu = analyzed();
    assert!(lu.refactor(&matrix(2.0, 1e308)).is_err());
    let a = matrix(2.0, 3.0);
    lu.refactor(&a).expect("refactor");
    let b = vec![1.0, 2.0, 3.0, 4.0];
    let mut x = b.clone();
    lu.solve(&mut x);
    assert!(residual(&a, &x, &b) <= 1e-12, "{x:?}");
}

fn outcome(backend: LinearBackend) -> Result<Vec<f64>, String> {
    let mut s = LinearSolver::new();
    // First call analyses with normal values; the second reuses the pivot order.
    s.factor(&matrix(0.5, 1.0), N, &stamped(), backend)
        .expect("first factor");
    s.factor(&matrix(2.0, 1e308), N, &stamped(), backend)
        .and_then(|()| s.solve(vec![1.0, 2.0, 0.0, 4.0]))
        .map_err(|e| e.to_string())
}

/// `b` with `x2 = 0`: the exact solution `[1, 2, 0, -2]` is finite; only the stale pivot
/// order of the sparse refactor overflows. (`Auto` is dense LU at this size.)
#[test]
fn c3_sparse_backends_give_the_dense_outcome() {
    let dense = outcome(LinearBackend::Dense);
    assert_eq!(dense, Ok(vec![1.0, 2.0, 0.0, -2.0]));
    for backend in [LinearBackend::Klu, LinearBackend::Auto] {
        assert_eq!(outcome(backend), dense, "{backend:?}");
    }
}
