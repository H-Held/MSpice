// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Own sparse LU (LoHuWiKa#006): accuracy on random sparse matrices against dense LU, pattern
//! changes, bad pivots, fallbacks and error texts.

// LoHuWiKa#009 R3: std maths only for test inputs and references of this helper, not for engine maths
#![allow(clippy::disallowed_methods)]
// `!(x <= limit)` on purpose: a NaN residual must fail.
#![allow(
    clippy::unwrap_used,
    clippy::float_cmp,
    clippy::needless_range_loop,
    clippy::neg_cmp_op_on_partial_ord
)]

use lohuwika_core::sim::linear_solver::{
    LinearBackend, LinearSolver, SPARSE_DENSITY_MAX, SPARSE_N_MIN,
};
use lohuwika_core::sim::sparse_lu::SparseLu;

/// Chain size used for the `Auto` tests: tridiagonal density below `SPARSE_DENSITY_MAX`.
const N: usize = 30;

/// xorshift64*: deterministic, no dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    /// Value in +-[0.1, 10), log-uniform magnitude.
    fn value(&mut self) -> f64 {
        let m = 10f64.powf(self.unit() * 2.0 - 1.0);
        if self.next() & 1 == 0 {
            m
        } else {
            -m
        }
    }
}

/// Random sparse matrix, row-major, with its stamp mask. Kind 0: general (random
/// permutation for full structural rank, random extra entries, about 20 % of the diagonal
/// stamped with value 0). Kind 1: MNA-like: conductance Laplacian of a random graph plus
/// voltage-source branch rows with a zero diagonal.
fn random_matrix(rng: &mut Rng, n: usize, kind: usize) -> (Vec<f64>, Vec<bool>) {
    let mut a = vec![0.0; n * n];
    let mut s = vec![false; n * n];
    let put = |a: &mut Vec<f64>, s: &mut Vec<bool>, r: usize, c: usize, v: f64| {
        a[r * n + c] += v;
        s[r * n + c] = true;
    };
    if kind == 0 {
        let mut p: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            p.swap(i, rng.below(i + 1));
        }
        for r in 0..n {
            put(&mut a, &mut s, r, p[r], rng.value());
            let extra = 1 + rng.below(4);
            for _ in 0..extra {
                let c = rng.below(n);
                put(&mut a, &mut s, r, c, rng.value());
            }
            if rng.unit() < 0.2 {
                // stamped, value exactly zero: needs pivoting
                a[r * n + r] = 0.0;
                s[r * n + r] = true;
            }
        }
    } else {
        let sources = (n / 6).max(1);
        let nodes = n - sources;
        for k in 1..nodes {
            // tree edge to an earlier node or ground, keeps the Laplacian regular
            let g = rng.unit() + 0.01;
            let m = rng.below(k + 1);
            let (p, q) = (k, m);
            put(&mut a, &mut s, p, p, g);
            if q < k && q > 0 {
                put(&mut a, &mut s, q, q, g);
                put(&mut a, &mut s, p, q, -g);
                put(&mut a, &mut s, q, p, -g);
            }
        }
        put(&mut a, &mut s, 0, 0, rng.unit() + 0.01);
        for _ in 0..nodes {
            let (p, q) = (rng.below(nodes), rng.below(nodes));
            if p != q {
                let g = rng.unit() * 10.0;
                put(&mut a, &mut s, p, p, g);
                put(&mut a, &mut s, q, q, g);
                put(&mut a, &mut s, p, q, -g);
                put(&mut a, &mut s, q, p, -g);
            }
        }
        for b in 0..sources {
            let br = nodes + b;
            let node = (b * 7 + 1) % nodes;
            put(&mut a, &mut s, node, br, 1.0);
            put(&mut a, &mut s, br, node, 1.0);
            s[br * n + br] = true; // zero diagonal of the branch row
        }
    }
    (a, s)
}

fn residual(a: &[f64], n: usize, x: &[f64], b: &[f64]) -> f64 {
    let mut r_max = 0.0_f64;
    let mut a_max = 0.0_f64;
    for i in 0..n {
        let mut r = -b[i];
        let mut row = 0.0;
        for j in 0..n {
            r += a[i * n + j] * x[j];
            row += a[i * n + j].abs();
        }
        r_max = r_max.max(r.abs());
        a_max = a_max.max(row);
    }
    let x_max = x.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    r_max / (a_max * x_max)
}

/// R3: at least 200 random sparse matrices, n from 5 to 500, zero diagonals included.
#[test]
fn sparse_lu_random_matrices_meet_residual_limit() {
    let mut rng = Rng(0x0006_5eed_1234_abcd);
    let mut checked = 0;
    let mut worst = 0.0_f64;
    let mut failures = Vec::new();
    for m in 0..260 {
        let n = match m % 4 {
            0 => 5 + rng.below(20),
            1 => 25 + rng.below(75),
            2 => 100 + rng.below(150),
            _ => 250 + rng.below(251),
        };
        let kind = m % 2;
        let (a, s) = random_matrix(&mut rng, n, kind);
        let b: Vec<f64> = (0..n).map(|_| rng.value()).collect();
        let mut dense = LinearSolver::new();
        if dense.factor(&a, n, &s, LinearBackend::Dense).is_err() {
            continue; // numerically singular: no reference
        }
        let xd = dense.solve(b.clone()).unwrap();
        let mut lu = SparseLu::new(n, &s).unwrap();
        lu.analyze(&a).unwrap();
        let mut x = b.clone();
        lu.solve(&mut x);
        let res = residual(&a, n, &x, &b);
        let res_dense = residual(&a, n, &xd, &b);
        worst = worst.max(res);
        if !(res <= 1e-12) {
            failures.push(format!(
                "matrix {m} (n={n}, kind {kind}): residual {res:e} (dense {res_dense:e})"
            ));
        }
        // Refactor with the same values gives the same quality.
        lu.refactor(&a).unwrap();
        let mut x2 = b.clone();
        lu.solve(&mut x2);
        let res2 = residual(&a, n, &x2, &b);
        if !(res2 <= 1e-12) {
            failures.push(format!(
                "matrix {m} (n={n}, kind {kind}): refactor residual {res2:e}"
            ));
        }
        checked += 1;
    }
    println!("sparse_lu: {checked} matrices, worst residual {worst:e}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(checked >= 200, "only {checked} matrices checked");
}

/// Tridiagonal `n x n` matrix with diagonal `d` and off-diagonals -1.
fn chain(n: usize, d: f64) -> (Vec<f64>, Vec<bool>) {
    let mut a = vec![0.0; n * n];
    let mut s = vec![false; n * n];
    for i in 0..n {
        a[i * n + i] = d;
        s[i * n + i] = true;
        if i + 1 < n {
            a[i * n + i + 1] = -1.0;
            a[(i + 1) * n + i] = -1.0;
            s[i * n + i + 1] = true;
            s[(i + 1) * n + i] = true;
        }
    }
    (a, s)
}

#[test]
fn auto_uses_sparse_for_large_sparse_matrices() {
    let n = N;
    let (a, s) = chain(n, 4.0);
    let stamped = s.iter().filter(|&&v| v).count() as f64;
    assert!(stamped <= SPARSE_DENSITY_MAX * (n * n) as f64);
    let mut lu = LinearSolver::new();
    lu.factor(&a, n, &s, LinearBackend::Auto).unwrap();
    assert!(lu.using_sparse());
    assert_eq!(lu.symbolic_analyses(), 1);
    // Same pattern, new values: refactor, no new analysis.
    let (a2, _) = chain(n, 5.0);
    lu.factor(&a2, n, &s, LinearBackend::Auto).unwrap();
    assert_eq!(lu.symbolic_analyses(), 1);
    let b = vec![1.0; n];
    let x = lu.solve(b.clone()).unwrap();
    let res = residual(&a2, n, &x, &b);
    assert!(res <= 1e-12, "residual {res:e}");
}

#[test]
fn auto_uses_dense_below_n_min_dense_backend_and_dense_pattern() {
    // Below `SPARSE_N_MIN` even a sparse pattern uses dense LU.
    let (a, s) = chain(SPARSE_N_MIN - 1, 4.0);
    let mut lu = LinearSolver::new();
    lu.factor(&a, SPARSE_N_MIN - 1, &s, LinearBackend::Auto)
        .unwrap();
    assert!(!lu.using_sparse());
    let n = N;
    let (a, s) = chain(n, 4.0);
    lu.factor(&a, n, &s, LinearBackend::Dense).unwrap();
    assert!(!lu.using_sparse());
    // Full pattern: density 1.
    let mut full = vec![0.1; n * n];
    for i in 0..n {
        full[i * n + i] = n as f64;
    }
    lu.factor(&full, n, &vec![true; n * n], LinearBackend::Auto)
        .unwrap();
    assert!(!lu.using_sparse());
    assert_eq!(lu.symbolic_analyses(), 0);
}

/// C2: a new stamped entry after the first factor gives a new analysis, no stale reuse.
#[test]
fn pattern_change_triggers_new_analysis() {
    let n = N + 5;
    let (a, s) = chain(n, 4.0);
    let mut lu = LinearSolver::new();
    lu.factor(&a, n, &s, LinearBackend::Klu).unwrap();
    assert_eq!(lu.symbolic_analyses(), 1);
    let (mut a2, mut s2) = (a.clone(), s.clone());
    a2[n - 1] = 2.0; // new entry row 0, last column
    s2[n - 1] = true;
    lu.factor(&a2, n, &s2, LinearBackend::Klu).unwrap();
    assert_eq!(lu.symbolic_analyses(), 2);
    let b: Vec<f64> = (0..n).map(|i| i as f64 - 3.0).collect();
    let x = lu.solve(b.clone()).unwrap();
    let res = residual(&a2, n, &x, &b);
    assert!(res <= 1e-12, "residual {res:e}");
}

/// C11: a refactor whose pivot collapses: one new analysis; when that fails too, one
/// fallback to dense LU.
#[test]
fn bad_pivot_counts_analysis_and_fallback() {
    let n = N;
    let (a, s) = chain(n, 4.0);
    let mut lu = LinearSolver::new();
    lu.factor(&a, n, &s, LinearBackend::Klu).unwrap();
    assert_eq!((lu.symbolic_analyses(), lu.sparse_fallbacks()), (1, 0));
    // Diagonal pivots stay, but a tiny first diagonal is bad: new analysis, row exchange.
    let mut a2 = a.clone();
    a2[0] = 1e-6;
    lu.factor(&a2, n, &s, LinearBackend::Klu).unwrap();
    assert_eq!((lu.symbolic_analyses(), lu.sparse_fallbacks()), (2, 0));
    assert!(lu.using_sparse());
    let b = vec![1.0; n];
    let x = lu.solve(b.clone()).unwrap();
    assert!(residual(&a2, n, &x, &b) <= 1e-12);
    // Zero first row and column except a 1e-25 diagonal: the analysis finds no pivot over
    // 1e-20, dense LU takes over and reports the singular matrix.
    let mut a3 = a.clone();
    a3[0] = 1e-25;
    a3[1] = 0.0;
    a3[n] = 0.0;
    let err = lu.factor(&a3, n, &s, LinearBackend::Klu).unwrap_err();
    assert_eq!(err.message(), "MNA singular or ill-conditioned matrix");
    assert_eq!((lu.symbolic_analyses(), lu.sparse_fallbacks()), (3, 1));
    assert!(!lu.using_sparse());
    assert!(!lu.matches(&a3, n));
}

/// C12: two equal rows with the default backend.
#[test]
fn singular_matrix_with_default_backend() {
    let n = N;
    let (mut a, mut s) = chain(n, 4.0);
    for c in 0..n {
        a[n + c] = a[c];
        s[n + c] = s[c];
    }
    let mut lu = LinearSolver::new();
    let err = lu.factor(&a, n, &s, LinearBackend::default()).unwrap_err();
    assert_eq!(err.message(), "MNA singular or ill-conditioned matrix");
    assert!(!lu.matches(&a, n));
}

/// C13: NaN and wrong sizes.
#[test]
fn nan_and_wrong_size_report_the_messages() {
    let n = N;
    let (mut a, s) = chain(n, 4.0);
    let mut lu = LinearSolver::new();
    let err = lu.factor(&a[1..], n, &s, LinearBackend::Auto).unwrap_err();
    assert_eq!(err.message(), "invalid MNA matrix dimensions");
    a[3 * n + 3] = f64::NAN;
    let err = lu.factor(&a, n, &s, LinearBackend::Auto).unwrap_err();
    assert_eq!(err.message(), "MNA has NaN or infinite coefficients");
    assert!(!lu.matches(&a, n));
    let err = SparseLu::new(n, &s[1..]).unwrap_err();
    assert_eq!(err.message(), "invalid MNA matrix dimensions");
}

/// LoHuWiKa#048: direct `SparseLu` paths that were only covered through `LinearSolver`:
/// refactor before analysis, `bad pivot`, `solve` without valid factors, state flags after a
/// failed refactor, and a correct refactor after a failed one.
#[test]
fn sparse_lu_states_and_errors_directly() {
    let stamped = [true; 4];
    let mut lu = SparseLu::new(2, &stamped).unwrap();
    let err = lu.refactor(&[4.0, 1.0, 1.0, 3.0]).unwrap_err().to_string();
    assert!(err.contains("sparse LU refactor without analysis"), "{err}");
    assert!(!lu.analyzed() && !lu.ready());
    let mut b = [1.0, 2.0];
    lu.solve(&mut b);
    assert_eq!(b, [1.0, 2.0], "solve without factors changed b");

    // Diagonal pivots: 4 x + y = 1, x + 3 y = 2 -> x = 1/11, y = 7/11.
    lu.analyze(&[4.0, 1.0, 1.0, 3.0]).unwrap();
    assert!(lu.analyzed() && lu.ready());
    lu.solve(&mut b);
    assert!(
        (b[0] - 1.0 / 11.0).abs() < 1e-15 && (b[1] - 7.0 / 11.0).abs() < 1e-15,
        "{b:?}"
    );

    // Same structure, diagonal now tiny against the off-diagonal: the kept order fails.
    let err = lu
        .refactor(&[1e-30, 1.0, 1.0, 1e-30])
        .unwrap_err()
        .to_string();
    assert!(err.contains("bad pivot"), "{err}");
    assert!(lu.analyzed() && !lu.ready());
    let mut c = [5.0, 6.0];
    lu.solve(&mut c);
    assert_eq!(c, [5.0, 6.0], "solve after a failed refactor changed b");

    // A good matrix refactors correctly after the failure: 2 x + y = 1, x + 3 y = 2.
    lu.refactor(&[2.0, 1.0, 1.0, 3.0]).unwrap();
    assert!(lu.ready());
    let mut d = [1.0, 2.0];
    lu.solve(&mut d);
    assert!(
        (d[0] - 0.2).abs() < 1e-15 && (d[1] - 0.6).abs() < 1e-15,
        "{d:?}"
    );
}
