// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/linear_solver_test.cpp (ctest `pivoted_lu_source_constraints`): pivoted LU
//! with source constraints, a tridiagonal system against dense LU, failed factorizations,
//! refactor accuracy, and the SparsePlan backend. The KLU branches of the C++ test do not
//! apply (KLU is not ported); the checks that are unconditional in C++ are kept.
#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::needless_range_loop)]

use lohuwika_core::sim::linear_solver::{LinearBackend, LinearSolver};

/// Dense row-major `a * x` for a square matrix of size `n`.
fn mat_vec(a: &[f64], n: usize, x: &[f64]) -> Vec<f64> {
    (0..n)
        .map(|i| (0..n).map(|j| a[i * n + j] * x[j]).sum())
        .collect()
}

#[test]
fn source_constraints_are_exact() {
    // R, C, two ideal source branches: the historical implementation returned a false
    // 0.000992 V for x[2] instead of the exact 0 V constraint.
    #[rustfmt::skip]
    let a = vec![
        0.001, -0.001, 0.0, 1.0, 0.0,
        -0.001, 0.126, -0.025, 0.0, 0.0,
        0.0, -0.025, 0.025, 0.0, 1.0,
        1.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0, 0.0,
    ];
    let pattern = vec![true; a.len()];
    let mut lu = LinearSolver::new();
    lu.factor_prefer(&a, 5, &pattern, true).unwrap();
    let x = lu.solve(vec![0.0, 0.0, 0.0, 5.0, 0.0]).unwrap();
    assert!((x[0] - 5.0).abs() <= 1e-12, "x0 = {}", x[0]);
    assert!(x[2].abs() <= 1e-12, "x2 = {}", x[2]);
    assert!(
        (x[1] - 0.039_682_539_682_539_68).abs() <= 1e-12,
        "x1 = {}",
        x[1]
    );
    let ax = mat_vec(&a, 5, &x);
    for i in 0..5 {
        let rhs = (if i == 3 { 5.0 } else { 0.0 }) - ax[i];
        assert!(rhs.abs() <= 1e-12, "row {i} residual {rhs}");
    }
    assert!(lu.matches(&a, 5));
    // Without KLU the sparse statistics stay at their documented values.
    assert!(!lu.using_sparse());
    assert_eq!(lu.symbolic_analyses(), 0);
}

#[test]
fn tridiagonal_matches_dense_and_plan() {
    const N: usize = 32;
    let mut matrix = vec![0.0; N * N];
    let mut expected = vec![0.0; N];
    let mut used = vec![false; N * N];
    for i in 0..N {
        expected[i] = 0.5 + 0.03 * i as f64;
        matrix[i * N + i] = 4.0 + 0.01 * i as f64;
        used[i * N + i] = true;
        if i > 0 {
            matrix[i * N + i - 1] = -1.0;
            used[i * N + i - 1] = true;
        }
        if i + 1 < N {
            matrix[i * N + i + 1] = -1.0;
            used[i * N + i + 1] = true;
        }
    }
    let mut lu = LinearSolver::new();
    for version in 0..2 {
        if version == 1 {
            for i in 0..N {
                matrix[i * N + i] += 0.5;
            }
        }
        let rhs = mat_vec(&matrix, N, &expected);
        lu.factor_prefer(&matrix, N, &used, true).unwrap();
        let actual = lu.solve(rhs.clone()).unwrap();
        for i in 0..N {
            assert!(
                (actual[i] - expected[i]).abs() <= 1e-10,
                "x{i}: {}",
                actual[i]
            );
        }
        let mut dense = LinearSolver::new();
        dense.factor_prefer(&matrix, N, &used, false).unwrap();
        let baseline = dense.solve(rhs).unwrap();
        for i in 0..N {
            assert!((actual[i] - baseline[i]).abs() <= 1e-10);
        }
    }
    // The plan backend on the same tridiagonal structure: one build for an unchanged pattern.
    let rhs = mat_vec(&matrix, N, &expected);
    let mut tri = LinearSolver::new();
    tri.factor(&matrix, N, &used, LinearBackend::Plan).unwrap();
    tri.factor(&matrix, N, &used, LinearBackend::Plan).unwrap();
    let via_plan = tri.solve(rhs).unwrap();
    for i in 0..N {
        assert!(
            (via_plan[i] - expected[i]).abs() <= 1e-10,
            "plan x{i}: {}",
            via_plan[i]
        );
    }
    assert!(tri.using_plan());
    assert_eq!(tri.plan_builds(), 1);
    assert_eq!(tri.plan_fallbacks(), 0);
}

#[test]
fn failed_factorization_is_not_reusable() {
    // A failed (singular) factorization must not be reported as reusable: fast mode would
    // otherwise solve with the stale LU of the previous matrix.
    let singular = vec![1.0, 1.0, 1.0, 1.0];
    let two = vec![true; 4];
    let mut reuse = LinearSolver::new();
    reuse
        .factor(&[2.0, 0.0, 0.0, 2.0], 2, &two, LinearBackend::Dense)
        .unwrap();
    assert!(reuse
        .factor(&singular, 2, &two, LinearBackend::Dense)
        .is_err());
    assert!(!reuse.matches(&singular, 2));
}

#[test]
fn negative_inputs_report_the_c_messages() {
    let mut s = LinearSolver::new();
    let err = s
        .factor(&[1.0, 2.0, 3.0], 2, &[true; 3], LinearBackend::Dense)
        .unwrap_err();
    assert_eq!(err.message(), "invalid MNA matrix dimensions");
    let err = s
        .factor(
            &[1.0, f64::NAN, 0.0, 1.0],
            2,
            &[true; 4],
            LinearBackend::Dense,
        )
        .unwrap_err();
    assert_eq!(err.message(), "MNA has NaN or infinite coefficients");
    let err = s
        .factor(&[1.0, 1.0, 1.0, 1.0], 2, &[true; 4], LinearBackend::Dense)
        .unwrap_err();
    assert_eq!(err.message(), "MNA singular or ill-conditioned matrix");
    s.factor(&[2.0, 0.0, 0.0, 2.0], 2, &[true; 4], LinearBackend::Dense)
        .unwrap();
    let err = s.solve(vec![1.0]).unwrap_err();
    assert_eq!(err.message(), "incorrect RHS size");
}

#[test]
fn refactor_is_accurate_for_small_corner_pivot() {
    // Refactor regression: when the former diagonal pivot drops to 1e-14 a stale pivot
    // order loses all accuracy; the solver must re-pivot (or fall back) instead.
    const M: usize = 8;
    let mut block = vec![0.0; M * M];
    let mut full = vec![false; M * M];
    let mut want = vec![0.0; M];
    for i in 0..M {
        block[i * M + i] = 1.0;
        full[i * M + i] = true;
        want[i] = 1.0 + i as f64;
    }
    full[1] = true;
    full[M] = true;
    full[M + 1] = true;
    let mut pivoted = LinearSolver::new();
    for corner in [1.0, 1e-14] {
        block[0] = corner;
        block[1] = 1.0;
        block[M] = if corner == 1.0 { 0.5 } else { 1.0 };
        block[M + 1] = 1.0;
        let b = mat_vec(&block, M, &want);
        pivoted.factor_prefer(&block, M, &full, true).unwrap();
        let got = pivoted.solve(b).unwrap();
        for i in 0..M {
            assert!(
                (got[i] - want[i]).abs() <= 1e-10 * want[i].abs(),
                "refactor inaccurate: x{i}={}",
                got[i]
            );
        }
    }
}

#[test]
fn plan_backend_handles_corner_pivot_sequence() {
    // Plan backend: same refactor sequence; the corner pivot 1e-14 must trigger a plan
    // rebuild or a dense fallback, never an inaccurate answer.
    const M: usize = 8;
    let mut block = vec![0.0; M * M];
    let mut full = vec![false; M * M];
    let mut want = vec![0.0; M];
    for i in 0..M {
        block[i * M + i] = 1.0;
        full[i * M + i] = true;
        want[i] = 1.0 + i as f64;
    }
    full[1] = true;
    full[M] = true;
    full[M + 1] = true;
    block[1] = 1.0;
    block[M + 1] = 1.0;
    let mut plan = LinearSolver::new();
    for corner in [1.0, 1e-14, 1.0] {
        block[0] = corner;
        block[M] = if corner == 1.0 { 0.5 } else { 1.0 };
        let b = mat_vec(&block, M, &want);
        plan.factor(&block, M, &full, LinearBackend::Plan).unwrap();
        let got = plan.solve(b).unwrap();
        for i in 0..M {
            assert!(
                (got[i] - want[i]).abs() <= 1e-10 * want[i].abs(),
                "plan inaccurate: x{i}={}",
                got[i]
            );
        }
    }
    assert!(plan.plan_builds() >= 1);
    assert!(plan.matches(&block, M));
}
