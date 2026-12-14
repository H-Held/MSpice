// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of `tests/mna_random.hpp`: random MNA-like matrices (node conductances plus ideal
//! voltage sources), drawn with the same random sequence as the C++ code.

#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for test inputs and references of this helper, not for engine maths
use super::{shuffle, uniform_int, uniform_real, Engine};
use lohuwika_core::sim::sparse_plan::Pattern;
use std::collections::BTreeSet;

/// Random MNA-like structure: node conductances plus ideal voltage sources.
#[derive(Debug, Clone, Default)]
pub struct Mna {
    /// Unknowns (nodes plus source currents).
    pub n: usize,
    /// Node unknowns.
    pub nodes: usize,
    /// Conductances between two nodes.
    pub edges: Vec<(usize, usize)>,
    /// Small unsymmetric (controlled) entries.
    pub couple: Vec<(usize, usize)>,
    /// Voltage sources: (plus node, minus node or `None` for ground).
    pub sources: Vec<(usize, Option<usize>)>,
    /// Source row stores a structural zero diagonal.
    pub zero_diag: Vec<bool>,
}

/// Draw a connected random node graph with `nedges` edges and `n / 7` voltage sources.
#[must_use]
pub fn make_structure<E: Engine>(rng: &mut E, n: usize, nedges: usize) -> Mna {
    let mut m = Mna {
        n,
        ..Mna::default()
    };
    let ns = (n / 7).max(1);
    m.nodes = n - ns;
    let mut seen: BTreeSet<(usize, usize)> = BTreeSet::new();
    for i in 1..m.nodes {
        // Spanning tree keeps the graph connected.
        let j = uniform_int(rng, 0, i as i64 - 1) as usize;
        seen.insert((j, i));
        m.edges.push((j, i));
    }
    for _ in 0..20 * nedges {
        if m.edges.len() >= nedges {
            break;
        }
        let mut a = uniform_int(rng, 0, m.nodes as i64 - 1) as usize;
        let mut b = uniform_int(rng, 0, m.nodes as i64 - 1) as usize;
        if a == b {
            continue;
        }
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        if seen.insert((a, b)) {
            m.edges.push((a, b));
        }
    }
    for _ in 0..m.nodes / 10 {
        let a = uniform_int(rng, 0, m.nodes as i64 - 1) as usize;
        let b = uniform_int(rng, 0, m.nodes as i64 - 1) as usize;
        if a != b {
            m.couple.push((a, b));
        }
    }
    let mut perm: Vec<usize> = (0..m.nodes).collect();
    shuffle(&mut perm, rng);
    for s in 0..ns {
        let a = perm[s];
        let mut b = None;
        if rng.next_raw() % 2 == 1 && m.nodes > ns {
            b = Some(perm[ns + (rng.next_raw() % (m.nodes - ns) as u64) as usize]);
        }
        m.sources.push((a, b));
        m.zero_diag.push(rng.next_raw() % 2 == 1);
    }
    m
}

/// Stamp random values for a fixed structure into a dense row-major matrix.
///
/// `a` receives the values (conductances log-uniform in `[1e-2, 1e1]`), `used` the structural
/// mask, which does not depend on the drawn values.
pub fn stamp<E: Engine>(m: &Mna, rng: &mut E, a: &mut Vec<f64>, used: &mut Vec<bool>) {
    let n = m.n;
    *a = vec![0.0; n * n];
    *used = vec![false; n * n];
    fn add(a: &mut [f64], used: &mut [bool], n: usize, r: usize, c: usize, v: f64) {
        a[r * n + c] += v;
        used[r * n + c] = true;
    }
    let (lo, hi) = (1e-2_f64.ln(), 1e1_f64.ln());
    for i in 0..m.nodes {
        // Ground leak (capacitor companion + diode gmin).
        let v = uniform_real(rng, 1e-1_f64.ln(), 0.0).exp();
        add(a, used, n, i, i, v);
    }
    for &(i, j) in &m.edges {
        let g = uniform_real(rng, lo, hi).exp();
        add(a, used, n, i, i, g);
        add(a, used, n, j, j, g);
        add(a, used, n, i, j, -g);
        add(a, used, n, j, i, -g);
    }
    for &(i, j) in &m.couple {
        let v = 0.05 * uniform_real(rng, -1.0, 1.0) * a[i * n + i];
        add(a, used, n, i, j, v);
    }
    for (s, &(p, q)) in m.sources.iter().enumerate() {
        let k = m.nodes + s;
        add(a, used, n, p, k, 1.0);
        add(a, used, n, k, p, 1.0);
        if let Some(q) = q {
            add(a, used, n, q, k, -1.0);
            add(a, used, n, k, q, -1.0);
        }
        if m.zero_diag[s] {
            add(a, used, n, k, k, 0.0);
        }
    }
}

/// Pattern of the structure (entries of the stamp mask, sorted by row then column).
#[must_use]
pub fn pattern_of(m: &Mna, used: &[bool]) -> Pattern {
    lohuwika_core::sim::sparse_plan::pattern_from_stamped(used, m.n).unwrap()
}

/// Gather dense values into pattern order.
pub fn gather(p: &Pattern, a: &[f64], vals: &mut [f64]) {
    for i in 0..p.row.len() {
        vals[i] = a[p.row[i] * p.n + p.col[i]];
    }
}
