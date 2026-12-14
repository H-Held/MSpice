// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/sparse_plan_test.cpp (ctest `sparse_plan`): random MNA matrices against the
//! dense solver, refactorization, vanishing and non-finite pivots, and a larger timing-size
//! system. The C++ timing section (d) measures run time; the Rust port checks only its result
//! (timing belongs to the benchmark, see docs/RUST_MIGRATION.md).
#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::needless_range_loop)]

mod support;

use lohuwika_core::sim::linear_solver::LinearSolver;
use lohuwika_core::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};
use support::mna::{gather, make_structure, stamp, Mna};
use support::{uniform_real, Engine, Mt19937_64};

/// Relative max-norm difference between two vectors.
fn rel_diff(x: &[f64], y: &[f64]) -> f64 {
    let (mut d, mut s) = (0.0_f64, 0.0_f64);
    for i in 0..x.len() {
        d = d.max((x[i] - y[i]).abs());
        s = s.max(y[i].abs());
    }
    d / s.max(1e-300)
}

/// Random right-hand side in [-1, 1).
fn random_rhs(rng: &mut Mt19937_64, n: usize) -> Vec<f64> {
    (0..n).map(|_| uniform_real(rng, -1.0, 1.0)).collect()
}

/// Factor and solve with a plan; `None` when `factor` refuses.
fn plan_solve(plan: &SparsePlan, p: &Pattern, a: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    let mut vals = vec![0.0; plan.slots()];
    gather(p, a, &mut vals);
    if !plan.factor(&mut vals) {
        return None;
    }
    let mut x = b.to_vec();
    plan.solve(&vals, &mut x);
    Some(x)
}

#[test]
fn two_hundred_random_mna_matrices_match_dense() {
    let mut rng = Mt19937_64::new(20_261_125);
    let mut worst = 0.0_f64;
    for t in 0..200 {
        let n = 5 + (rng.next_raw() % 296) as usize;
        let m: Mna = make_structure(&mut rng, n, 2 * n);
        let (mut a, mut used) = (Vec::new(), Vec::new());
        stamp(&m, &mut rng, &mut a, &mut used);
        let p = pattern_from_stamped(&used, n).unwrap();
        let mut v0 = vec![0.0; p.row.len()];
        gather(&p, &a, &mut v0);
        let plan = SparsePlan::build(&p, &v0).unwrap();
        let b = random_rhs(&mut rng, n);
        let x = plan_solve(&plan, &p, &a, &b).unwrap_or_else(|| panic!("case {t}: factor refused"));
        let mut dense = LinearSolver::new();
        dense.factor_prefer(&a, n, &used, false).unwrap();
        let xd = dense.solve(b.clone()).unwrap();
        let err = rel_diff(&x, &xd);
        worst = worst.max(err);
        assert!(err < 1e-10, "case {t} n={n}: rel err {err:e}");
        // Original entries keep their slot index.
        for i in 0..p.row.len() {
            assert_eq!(plan.slot(p.row[i], p.col[i]), Some(i));
        }
        assert_eq!(plan.slot(usize::MAX, 0), None, "out-of-range row");
        assert_eq!(plan.slot(0, n), None, "out-of-range column");
        // Deterministic ordering (fixed tie-break): the same pattern gives the same plan.
        let again = SparsePlan::build(&p, &v0).unwrap();
        assert_eq!(again.hash(), plan.hash());
    }
    assert!(worst < 1e-10);
}

#[test]
fn refactorization_with_fixed_pattern() {
    let mut rng = Mt19937_64::new(7);
    let n = 150;
    let m = make_structure(&mut rng, n, 2 * n);
    let (mut a, mut used) = (Vec::new(), Vec::new());
    stamp(&m, &mut rng, &mut a, &mut used);
    let p = pattern_from_stamped(&used, n).unwrap();
    let mut v0 = vec![0.0; p.row.len()];
    gather(&p, &a, &mut v0);
    let plan = SparsePlan::build(&p, &v0).unwrap();
    for t in 0..100 {
        let mut used2 = Vec::new();
        stamp(&m, &mut rng, &mut a, &mut used2);
        assert_eq!(used2, used, "structure changed at {t}");
        let b = random_rhs(&mut rng, n);
        let x = plan_solve(&plan, &p, &a, &b).unwrap_or_else(|| panic!("refactor {t} refused"));
        let mut dense = LinearSolver::new();
        dense.factor_prefer(&a, n, &used, false).unwrap();
        let err = rel_diff(&x, &dense.solve(b).unwrap());
        assert!(err < 1e-10, "refactor {t}: rel err {err:e}");
    }
}

#[test]
fn vanishing_and_non_finite_pivots_are_refused() {
    // Full 2x2 pattern; the second matrix is exactly singular, so the last pivot is 0.
    let p = Pattern {
        n: 2,
        row: vec![0, 0, 1, 1],
        col: vec![0, 1, 0, 1],
    };
    let good = [1.0, 2.0, 2.0, 5.0];
    let plan = SparsePlan::build(&p, &good).unwrap();
    let mut vals = vec![0.0; plan.slots()];
    vals[..4].copy_from_slice(&good);
    assert!(plan.factor(&mut vals));
    vals[..4].copy_from_slice(&[1.0, 2.0, 2.0, 4.0]);
    assert!(!plan.factor(&mut vals));
    // Growth guard: the second pivot shrinks from 1 to 1e-8 (row scale 4); the row scale test
    // alone (1e-13) would still accept it.
    vals[..4].copy_from_slice(&[1.0, 2.0, 2.0, 4.0 + 1e-8]);
    assert!(!plan.factor(&mut vals));

    // MNA case: a valid factorization, then all values zero, then a NaN.
    let mut rng = Mt19937_64::new(3);
    let m = make_structure(&mut rng, 40, 80);
    let (mut a, mut used) = (Vec::new(), Vec::new());
    stamp(&m, &mut rng, &mut a, &mut used);
    let q = pattern_from_stamped(&used, 40).unwrap();
    let mut v = vec![0.0; q.row.len()];
    gather(&q, &a, &mut v);
    let plan2 = SparsePlan::build(&q, &v).unwrap();
    let mut w = vec![0.0; plan2.slots()];
    gather(&q, &a, &mut w);
    assert!(plan2.factor(&mut w));
    gather(&q, &a, &mut w);
    w.iter_mut().for_each(|x| *x = 0.0);
    assert!(!plan2.factor(&mut w), "all pivots vanish");
    gather(&q, &a, &mut w);
    w[0] = f64::NAN;
    assert!(!plan2.factor(&mut w), "non-finite input");
}

#[test]
fn building_on_bad_input_is_an_error() {
    let p = Pattern {
        n: 2,
        row: vec![0, 0, 1, 1],
        col: vec![0, 1, 0, 1],
    };
    let err = SparsePlan::build(&p, &[1.0, 2.0, 2.0, 4.0]).unwrap_err();
    assert_eq!(
        err.message(),
        "SparsePlan: singular matrix, no acceptable pivot"
    );
    let bad = Pattern {
        n: 2,
        row: vec![1, 0],
        col: vec![0, 0],
    };
    assert_eq!(
        SparsePlan::build(&bad, &[1.0, 1.0]).unwrap_err().message(),
        "SparsePlan: pattern not sorted/unique"
    );
    let range = Pattern {
        n: 2,
        row: vec![0],
        col: vec![2],
    };
    assert_eq!(
        SparsePlan::build(&range, &[1.0]).unwrap_err().message(),
        "SparsePlan: index out of range"
    );
    let nan = Pattern {
        n: 1,
        row: vec![0],
        col: vec![0],
    };
    assert_eq!(
        SparsePlan::build(&nan, &[f64::NAN]).unwrap_err().message(),
        "SparsePlan: non-finite value"
    );
}

#[test]
fn timing_size_system_matches_dense() {
    // The C++ section (d): n = 120, nnz about 600 (the timing itself is not checked here).
    let mut rng = Mt19937_64::new(42);
    let n = 120;
    let m = make_structure(&mut rng, n, 210);
    let (mut a, mut used) = (Vec::new(), Vec::new());
    stamp(&m, &mut rng, &mut a, &mut used);
    let p = pattern_from_stamped(&used, n).unwrap();
    let mut v0 = vec![0.0; p.row.len()];
    gather(&p, &a, &mut v0);
    let plan = SparsePlan::build(&p, &v0).unwrap();
    let b = random_rhs(&mut rng, n);
    let x = plan_solve(&plan, &p, &a, &b).unwrap();
    let mut dense = LinearSolver::new();
    dense.factor_prefer(&a, n, &used, false).unwrap();
    let err = rel_diff(&x, &dense.solve(b).unwrap());
    assert!(err < 1e-10, "rel err {err:e}");
    assert!(plan.update_count() > 0);
}

/// Random MNA system of dimension `n` with its plan.
fn mna_plan(seed: u64, n: usize) -> (Pattern, Vec<f64>, Vec<bool>, SparsePlan, Mt19937_64) {
    let mut rng = Mt19937_64::new(seed);
    let m = make_structure(&mut rng, n, 2 * n);
    let (mut a, mut used) = (Vec::new(), Vec::new());
    stamp(&m, &mut rng, &mut a, &mut used);
    let p = pattern_from_stamped(&used, n).unwrap();
    let mut v0 = vec![0.0; p.row.len()];
    gather(&p, &a, &mut v0);
    let plan = SparsePlan::build(&p, &v0).unwrap();
    (p, a, used, plan, rng)
}

#[test]
fn stack_and_thread_local_scratch_give_the_dense_solution() {
    // factor() and solve() keep their scratch vector on the stack up to n = 256 and in a
    // thread-local vector above; both paths, each used twice on the same thread.
    for n in [255, 256, 257, 300] {
        let (p, a, used, plan, mut rng) = mna_plan(11, n);
        for t in 0..2 {
            let b = random_rhs(&mut rng, n);
            let x = plan_solve(&plan, &p, &a, &b).unwrap_or_else(|| panic!("n={n} t={t} refused"));
            let mut dense = LinearSolver::new();
            dense.factor_prefer(&a, n, &used, false).unwrap();
            let err = rel_diff(&x, &dense.solve(b).unwrap());
            assert!(err < 1e-10, "n={n} t={t}: rel err {err:e}");
        }
    }
}

#[test]
fn non_finite_input_is_refused_on_both_scratch_paths() {
    for n in [256, 257] {
        let (p, a, _, plan, mut rng) = mna_plan(12, n);
        let mut w = vec![0.0; plan.slots()];
        gather(&p, &a, &mut w);
        w[p.row.len() - 1] = f64::INFINITY;
        assert!(!plan.factor(&mut w), "n={n}: non-finite input accepted");
        // The refused call leaves no state behind: the next valid factor succeeds.
        let b = random_rhs(&mut rng, n);
        assert!(
            plan_solve(&plan, &p, &a, &b).is_some(),
            "n={n}: valid input refused"
        );
    }
}
