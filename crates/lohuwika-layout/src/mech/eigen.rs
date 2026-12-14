// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Generalised symmetric eigenproblem `K x = lambda M x` for the lowest modes (LoHuWiKa#103):
//! banded matrices, banded Cholesky of `K - sigma M` (sigma < 0, so it stays positive
//! definite also for free-free boards with a singular `K`), subspace iteration with
//! Rayleigh-Ritz, dense Jacobi for the small projected problem. No third-party crate.

/// Symmetric band matrix; stores the lower band row by row: entry `(i, j)`, `i - b <= j <= i`,
/// at `i * (b + 1) + (j + b - i)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub n: usize,
    pub b: usize,
    a: Vec<f64>,
}

impl Band {
    pub fn new(n: usize, b: usize) -> Self {
        Band {
            n,
            b,
            a: vec![0.0; n * (b + 1)],
        }
    }

    fn at(&self, i: usize, j: usize) -> usize {
        i * (self.b + 1) + (j + self.b - i)
    }

    /// Add `v` to `(i, j)` (and so to `(j, i)`). Panics outside the band: a bug of the caller.
    pub fn add(&mut self, i: usize, j: usize, v: f64) {
        let (i, j) = if i >= j { (i, j) } else { (j, i) };
        assert!(i - j <= self.b, "entry outside the band");
        let k = self.at(i, j);
        self.a[k] += v;
    }

    pub fn get(&self, i: usize, j: usize) -> f64 {
        let (i, j) = if i >= j { (i, j) } else { (j, i) };
        if i - j > self.b {
            0.0
        } else {
            self.a[self.at(i, j)]
        }
    }

    /// `y = A x`.
    pub fn mul(&self, x: &[f64], y: &mut [f64]) {
        y.iter_mut().for_each(|v| *v = 0.0);
        for i in 0..self.n {
            let lo = i.saturating_sub(self.b);
            let row = &self.a[i * (self.b + 1)..(i + 1) * (self.b + 1)];
            let off = self.b - (i - lo);
            let xi = x[i];
            let mut s = 0.0;
            // Slices instead of indices: no bounds check per entry; same order of operations.
            for ((v, xj), yj) in row[off..self.b].iter().zip(&x[lo..i]).zip(&mut y[lo..i]) {
                s += v * xj;
                *yj += v * xi;
            }
            y[i] += s + row[self.b] * xi;
        }
    }

    /// `self + s * other` (same size and band).
    pub fn plus_scaled(&self, s: f64, other: &Band) -> Band {
        let mut out = self.clone();
        for (a, b) in out.a.iter_mut().zip(&other.a) {
            *a += s * b;
        }
        out
    }

    /// Banded Cholesky `A = L L^T`. `None` when `A` is not positive definite.
    pub fn cholesky(&self) -> Option<Chol> {
        let (n, b) = (self.n, self.b);
        let w = b + 1;
        let mut l = self.a.clone();
        for i in 0..n {
            let lo = i.saturating_sub(b);
            for j in lo..=i {
                // Common columns k of rows i and j: max(lo, j - b) .. j.
                let k0 = lo.max(j.saturating_sub(b));
                let mut s = l[i * w + (j + b - i)];
                let ri = i * w + (k0 + b - i);
                let rj = j * w + (k0 + b - j);
                for (a, c) in l[ri..ri + (j - k0)].iter().zip(&l[rj..rj + (j - k0)]) {
                    s -= a * c;
                }
                if i == j {
                    if !(s > 0.0 && s.is_finite()) {
                        return None;
                    }
                    l[i * w + b] = s.sqrt();
                } else {
                    l[i * w + (j + b - i)] = s / l[j * w + b];
                }
            }
        }
        Some(Chol { n, b, l })
    }
}

/// Banded Cholesky factor.
pub struct Chol {
    n: usize,
    b: usize,
    l: Vec<f64>,
}

impl Chol {
    /// Solve `L L^T x = rhs` in place.
    pub fn solve(&self, x: &mut [f64]) {
        let (n, b) = (self.n, self.b);
        let w = b + 1;
        for i in 0..n {
            let lo = i.saturating_sub(b);
            let mut s = x[i];
            let r = i * w + (lo + b - i);
            for (a, xj) in self.l[r..r + (i - lo)].iter().zip(&x[lo..i]) {
                s -= a * xj;
            }
            x[i] = s / self.l[i * w + b];
        }
        for i in (0..n).rev() {
            let v = x[i] / self.l[i * w + b];
            x[i] = v;
            let lo = i.saturating_sub(b);
            let r = i * w + (lo + b - i);
            for (a, xj) in self.l[r..r + (i - lo)].iter().zip(&mut x[lo..i]) {
                *xj -= a * v;
            }
        }
    }
}

/// Sweep limit of [`jacobi`]. It returns the last state without an error when the limit is
/// reached; the subspace iteration then goes on with the next step.
const JACOBI_SWEEPS: usize = 100;

/// Eigenvalues and eigenvectors of a dense symmetric matrix (row-major `q x q`), cyclic Jacobi.
/// Returns `(values, vectors)`; column `k` of `vectors` (row-major) belongs to `values[k]`.
pub fn jacobi(a: &[f64], q: usize) -> (Vec<f64>, Vec<f64>) {
    let mut a = a.to_vec();
    let mut v = vec![0.0; q * q];
    for i in 0..q {
        v[i * q + i] = 1.0;
    }
    for _sweep in 0..JACOBI_SWEEPS {
        let mut off = 0.0;
        let mut diag = 0.0;
        for i in 0..q {
            diag += a[i * q + i] * a[i * q + i];
            for j in (i + 1)..q {
                off += a[i * q + j] * a[i * q + j];
            }
        }
        if off <= 1e-30 * diag || off == 0.0 {
            break;
        }
        for p in 0..q {
            for r in (p + 1)..q {
                let apr = a[p * q + r];
                if apr == 0.0 {
                    continue;
                }
                let (app, arr) = (a[p * q + p], a[r * q + r]);
                let theta = (arr - app) / (2.0 * apr);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..q {
                    let (akp, akr) = (a[k * q + p], a[k * q + r]);
                    a[k * q + p] = c * akp - s * akr;
                    a[k * q + r] = s * akp + c * akr;
                }
                for k in 0..q {
                    let (apk, ark) = (a[p * q + k], a[r * q + k]);
                    a[p * q + k] = c * apk - s * ark;
                    a[r * q + k] = s * apk + c * ark;
                }
                for k in 0..q {
                    let (vkp, vkr) = (v[k * q + p], v[k * q + r]);
                    v[k * q + p] = c * vkp - s * vkr;
                    v[k * q + r] = s * vkp + c * vkr;
                }
            }
        }
    }
    ((0..q).map(|i| a[i * q + i]).collect(), v)
}

/// Lowest eigenpair search failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EigenError {
    /// `K - sigma M` is not positive definite, or a column of the subspace stays dependent
    /// (or not finite) in the Gram-Schmidt step after 3 restarts.
    NotDefinite,
    /// No convergence after this many iterations.
    NoConvergence(usize),
}

/// Iteration limit of [`lowest`].
pub const MAX_ITERATIONS: usize = 1000;
/// Relative eigenvalue change at convergence.
const TOL: f64 = 1e-9;
/// Absolute eigenvalue change at convergence, times `|sigma|`: rigid body modes have
/// round-off eigenvalues near 0 that do not settle to a relative limit. With the plate shift
/// `-(2 pi 1 Hz)^2` this is `(2 pi 0.01 Hz)^2`.
const ABS_TOL: f64 = 1e-4;

/// The `p` lowest eigenpairs of `K x = lambda M x` (`M` positive definite). `sigma < 0` is the
/// shift. Vectors are `M`-orthonormal. Sorted by eigenvalue.
pub fn lowest(
    k: &Band,
    m: &Band,
    p: usize,
    sigma: f64,
) -> Result<Vec<(f64, Vec<f64>)>, EigenError> {
    let n = k.n;
    let p = p.min(n);
    if p == 0 {
        return Ok(Vec::new());
    }
    let q = n.min((2 * p).max(p + 8));
    let chol = k
        .plus_scaled(-sigma, m)
        .cholesky()
        .ok_or(EigenError::NotDefinite)?;
    // Start vectors: diagonal of M, then a deterministic pseudo-random fill.
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut random = move || -> Vec<f64> {
        (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
            })
            .collect()
    };
    let mut x: Vec<Vec<f64>> = Vec::with_capacity(q);
    x.push((0..n).map(|i| m.get(i, i)).collect());
    while x.len() < q {
        x.push(random());
    }
    let mut prev: Vec<f64> = vec![f64::INFINITY; q];
    let mut tmp = vec![0.0; n];
    // Work buffers of every iteration, allocated once: `M x` of the finished columns and the
    // next `X`.
    let mut mx: Vec<Vec<f64>> = vec![vec![0.0; n]; q];
    let mut nx: Vec<Vec<f64>> = vec![vec![0.0; n]; q];
    for _iter in 0..MAX_ITERATIONS {
        // Xbar = (K - sigma M)^-1 M X.
        for col in &mut x {
            m.mul(col, &mut tmp);
            chol.solve(&mut tmp);
            col.copy_from_slice(&tmp);
        }
        // M-orthonormal by Gram-Schmidt, twice. Rigid body modes have the same shifted value,
        // so after the first solve many columns point almost the same way; a Cholesky of the
        // projected mass matrix fails there (seen for a free-free board).
        for j in 0..q {
            let mut fresh = 0;
            loop {
                m.mul(&x[j], &mut tmp);
                let before = dot(&x[j], &tmp).sqrt();
                let (ready, rest) = x.split_at_mut(j);
                let col = &mut rest[0];
                for _pass in 0..2 {
                    // `ready` has `j` columns, so only the first `j` of `mx` take part.
                    for (xi, mi) in ready.iter().zip(&mx) {
                        let r = dot(mi, col);
                        for t in 0..n {
                            col[t] -= r * xi[t];
                            tmp[t] -= r * mi[t];
                        }
                    }
                }
                let norm = dot(&x[j], &tmp).sqrt();
                if !norm.is_finite() {
                    return Err(EigenError::NotDefinite);
                }
                if norm > 1e-10 * before && norm > 0.0 {
                    x[j].iter_mut().for_each(|v| *v /= norm);
                    tmp.iter_mut().for_each(|v| *v /= norm);
                    mx[j].copy_from_slice(&tmp);
                    break;
                }
                // Column lies in the span of the others: start it again.
                fresh += 1;
                if fresh > 3 {
                    return Err(EigenError::NotDefinite);
                }
                x[j] = random();
            }
        }
        // Projected stiffness; the projected mass is the identity.
        let mut kr = vec![0.0; q * q];
        for j in 0..q {
            k.mul(&x[j], &mut tmp);
            for i in 0..=j {
                let kv = dot(&x[i], &tmp);
                kr[i * q + j] = kv;
                kr[j * q + i] = kv;
            }
        }
        let (vals, vecs) = jacobi(&kr, q);
        // New X = Xbar Q, sorted by eigenvalue.
        let mut order: Vec<usize> = (0..q).collect();
        order.sort_by(|&a, &b| vals[a].total_cmp(&vals[b]));
        for (c, &o) in order.iter().enumerate() {
            let out = &mut nx[c];
            out.fill(0.0);
            for (r, col) in x.iter().enumerate() {
                let f = vecs[r * q + o];
                if f != 0.0 {
                    for (a, b) in out.iter_mut().zip(col) {
                        *a += f * b;
                    }
                }
            }
        }
        std::mem::swap(&mut x, &mut nx);
        let sorted: Vec<f64> = order.iter().map(|&o| vals[o]).collect();
        let done = (0..p)
            .all(|i| (sorted[i] - prev[i]).abs() <= TOL * sorted[i].abs() + ABS_TOL * sigma.abs());
        prev = sorted;
        if done {
            return Ok((0..p).map(|i| (prev[i], x[i].clone())).collect());
        }
    }
    Err(EigenError::NoConvergence(MAX_ITERATIONS))
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spring chain fixed at one end: `K` tridiagonal (2, -1), `M = I`. Exact eigenvalues
    /// `2 - 2 cos(k pi / (n + 1))`.
    #[test]
    fn spring_chain_matches_closed_form() {
        let n = 40;
        let mut k = Band::new(n, 1);
        let mut m = Band::new(n, 1);
        for i in 0..n {
            k.add(i, i, 2.0);
            m.add(i, i, 1.0);
            if i > 0 {
                k.add(i, i - 1, -1.0);
            }
        }
        let modes = lowest(&k, &m, 5, -1e-6).expect("converges");
        for (j, (lam, _)) in modes.iter().enumerate() {
            let exact = 2.0
                - 2.0 * lohuwika_math::cos((j + 1) as f64 * std::f64::consts::PI / (n + 1) as f64);
            assert!((lam - exact).abs() < 1e-8 * exact, "{j}: {lam} vs {exact}");
        }
    }

    /// Free chain (singular K): one zero mode first.
    #[test]
    fn free_chain_has_one_rigid_mode() {
        let n = 20;
        let mut k = Band::new(n, 1);
        let mut m = Band::new(n, 1);
        for i in 0..n {
            m.add(i, i, 1.0);
            if i > 0 {
                k.add(i, i, 1.0);
                k.add(i - 1, i - 1, 1.0);
                k.add(i, i - 1, -1.0);
            }
        }
        let modes = lowest(&k, &m, 3, -0.01).expect("converges");
        assert!(modes[0].0.abs() < 1e-12, "{}", modes[0].0);
        assert!(modes[1].0 > 1e-3);
    }

    #[test]
    fn not_definite_is_reported() {
        let mut k = Band::new(2, 1);
        let mut m = Band::new(2, 1);
        k.add(0, 0, 1.0);
        k.add(1, 1, 1.0);
        m.add(0, 0, 1.0);
        // M singular at row 1 and K - sigma M = diag(1 + s, 1): definite; but sigma that makes
        // K - sigma M indefinite: sigma > 1 is not allowed by callers; check the factor itself.
        assert!(k.plus_scaled(-2.0, &m).cholesky().is_none());
        assert!(k.plus_scaled(1.0, &m).cholesky().is_some());
    }

    #[test]
    fn band_solve_matches_product() {
        let n = 7;
        let mut a = Band::new(n, 2);
        for i in 0..n {
            a.add(i, i, 4.0 + i as f64);
            if i >= 1 {
                a.add(i, i - 1, -1.0);
            }
            if i >= 2 {
                a.add(i, i - 2, 0.5);
            }
        }
        let x: Vec<f64> = (0..n).map(|i| i as f64 - 2.5).collect();
        let mut y = vec![0.0; n];
        a.mul(&x, &mut y);
        a.cholesky().expect("spd").solve(&mut y);
        for (u, v) in x.iter().zip(&y) {
            assert!((u - v).abs() < 1e-12);
        }
    }
}
