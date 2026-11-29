// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Batch benchmark (port of `engine/apps/batch_bench`): time per variant for factor+solve of B
//! matrices with one MNA pattern, using [`SparsePlan`] in a loop and [`BatchedPlan`] over
//! chunks, with threads over the work items in place of OpenMP (static partition, as
//! `schedule(static)`).
//!
//! Run in release mode: `cargo run --release -p mspice-core --example batch_bench -- [chunk=64] [repeats=3]`.
//!
//! Deviation: the C++ `BatchedPlan` has a scalar and a SIMD kernel; the Rust port has one
//! kernel (see `sim::batched_plan`). The columns `b_scalar` and `c_simd` therefore time the same
//! code and are kept only for the layout of the table.

#[path = "../tests/support/mod.rs"]
mod support;

use std::time::Instant;

use mspice_core::sim::batched_plan::BatchedPlan;
use mspice_core::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};
use support::mna::{gather, make_structure, stamp, Mna};
use support::{uniform_real, Mt19937_64};

/// All variants of one benchmark size in both layouts (pristine copies).
struct Batch {
    nv: usize,
    chunk: usize,
    /// Variant-major: `[variant][slot]`.
    aos_vals: Vec<f64>,
    /// Variant-major: `[variant][row]`.
    aos_rhs: Vec<f64>,
    /// Per chunk: `[slot][lane]`.
    soa_vals: Vec<Vec<f64>>,
    /// Per chunk: `[row][lane]`.
    soa_rhs: Vec<Vec<f64>>,
}

/// Draw `nv` variants of the structure `m` and pack them for all methods.
fn make_batch(
    m: &Mna,
    p: &Pattern,
    n: usize,
    nnz: usize,
    nv: usize,
    chunk: usize,
    rng: &mut Mt19937_64,
) -> Batch {
    let mut aos_vals = vec![0.0; nv * nnz];
    let mut aos_rhs = vec![0.0; nv * n];
    let mut a = Vec::new();
    let mut used = Vec::new();
    for j in 0..nv {
        stamp(m, rng, &mut a, &mut used);
        gather(p, &a, &mut aos_vals[j * nnz..(j + 1) * nnz]);
        for r in 0..n {
            aos_rhs[j * n + r] = uniform_real(rng, -1.0, 1.0);
        }
    }
    let mut soa_vals = Vec::new();
    let mut soa_rhs = Vec::new();
    let mut j0 = 0;
    while j0 < nv {
        let w = chunk.min(nv - j0);
        let mut v = vec![0.0; nnz * w];
        let mut x = vec![0.0; n * w];
        for j in 0..w {
            for s in 0..nnz {
                v[s * w + j] = aos_vals[(j0 + j) * nnz + s];
            }
            for r in 0..n {
                x[r * w + j] = aos_rhs[(j0 + j) * n + r];
            }
        }
        soa_vals.push(v);
        soa_rhs.push(x);
        j0 += chunk;
    }
    Batch {
        nv,
        chunk,
        aos_vals,
        aos_rhs,
        soa_vals,
        soa_rhs,
    }
}

/// Minimum over `repeats` runs of `f()`, in ns per variant.
fn time_min(repeats: usize, variants: u64, mut f: impl FnMut() -> f64, sink: &mut f64) -> f64 {
    let mut best = f64::INFINITY;
    for _ in 0..repeats {
        let t0 = Instant::now();
        *sink += f();
        let ns = t0.elapsed().as_secs_f64() * 1e9;
        best = best.min(ns / variants as f64);
    }
    best
}

/// Run `body(item)` for every item in `0..items` on `threads` threads with a static
/// contiguous partition (OpenMP `schedule(static)`), and return the sum of the results.
fn parallel_sum(threads: usize, items: usize, body: impl Fn(usize, usize) -> f64 + Sync) -> f64 {
    if threads <= 1 {
        return body(0, items);
    }
    let per = items.div_ceil(threads);
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let body = &body;
                s.spawn(move || {
                    let lo = (t * per).min(items);
                    let hi = ((t + 1) * per).min(items);
                    body(lo, hi)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or(0.0)).sum()
    })
}

/// (a) Loop over variants, one [`SparsePlan`] factor and solve each.
fn run_single(plan: &SparsePlan, b: &Batch, reps: usize, threads: usize) -> f64 {
    let nnz = plan.nnz();
    let n = plan.size();
    let slots = plan.slots();
    let items = reps * b.nv;
    parallel_sum(threads, items, |lo, hi| {
        let mut v = vec![0.0; slots];
        let mut x = vec![0.0; n];
        let mut sum = 0.0;
        for it in lo..hi {
            let j = it % b.nv;
            v[..nnz].copy_from_slice(&b.aos_vals[j * nnz..(j + 1) * nnz]);
            if plan.factor(&mut v) {
                x.copy_from_slice(&b.aos_rhs[j * n..(j + 1) * n]);
                plan.solve(&v, &mut x);
                sum += x[j % n];
            }
        }
        sum
    })
}

/// (b)-(d) [`BatchedPlan`] over the chunks of the batch.
fn run_batched(bp: &BatchedPlan, b: &Batch, reps: usize, threads: usize) -> f64 {
    let nnz = bp.nnz();
    let n = bp.size();
    let slots = bp.slots();
    let nchunks = b.soa_vals.len();
    let items = reps * nchunks;
    parallel_sum(threads, items, |lo, hi| {
        let mut v = vec![0.0; slots * b.chunk];
        let mut x = vec![0.0; n * b.chunk];
        let mut ok = vec![false; b.chunk];
        let mut sum = 0.0;
        for it in lo..hi {
            let c = it % nchunks;
            let w = b.chunk.min(b.nv - c * b.chunk);
            v[..nnz * w].copy_from_slice(&b.soa_vals[c][..nnz * w]);
            let _ = bp.factor(&mut v, w, &mut ok);
            x[..n * w].copy_from_slice(&b.soa_rhs[c][..n * w]);
            let _ = bp.solve(&v, w, &mut x);
            sum += x[(c % n) * w] * if ok[0] { 1.0 } else { 0.0 };
        }
        sum
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let chunk_arg: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(64);
    let repeats: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let mut rng = Mt19937_64::new(42);
    let n = 120;
    let m = make_structure(&mut rng, n, 210); // same seed/size as sparse_plan (d)
    let mut a = Vec::new();
    let mut used = Vec::new();
    stamp(&m, &mut rng, &mut a, &mut used);
    let p = pattern_from_stamped(&used, n).expect("pattern");
    let mut v0 = vec![0.0; p.row.len()];
    gather(&p, &a, &mut v0);
    let plan = SparsePlan::build(&p, &v0).expect("plan");
    let bp = BatchedPlan::new(&plan).expect("batched plan");
    let nnz = plan.nnz();
    println!(
        "n={} nnz={} slots={} updates={} divisions={} solve_macs={} chunk={} repeats={} (min taken)",
        n,
        nnz,
        plan.slots(),
        bp.update_count(),
        bp.division_count(),
        bp.solve_mac_count(),
        chunk_arg,
        repeats
    );
    let threads_avail = std::thread::available_parallelism().map_or(1, |x| x.get());
    println!("threads: std::thread, {threads_avail} available");
    println!(
        "{:>6} {:>10} {:>10} {:>10} {:>10} {:>10}  {:>10}  {:>10}   [ns per variant, factor+solve]",
        "B", "a_single", "b_scalar", "c_simd", "c_simd_wB", "a_omp24", "d_omp12", "d_omp24"
    );
    let mut sink = 0.0;
    for nv in [1usize, 16, 256, 1000, 10000] {
        let chunk = chunk_arg.min(nv);
        let b = make_batch(&m, &p, n, nnz, nv, chunk, &mut rng);
        let bw = make_batch(&m, &p, n, nnz, nv, nv, &mut rng); // one chunk of width B
        let reps = (200_000 / nv).max(1);
        let total = (reps * nv) as u64;
        let ta = time_min(repeats, total, || run_single(&plan, &b, reps, 1), &mut sink);
        let tb = time_min(repeats, total, || run_batched(&bp, &b, reps, 1), &mut sink);
        let tc = tb; // one kernel in the Rust port (see module documentation)
        let reps_w = (reps / 4).max(1);
        let tcw = time_min(
            repeats,
            (reps_w * nv) as u64,
            || run_batched(&bp, &bw, reps_w, 1),
            &mut sink,
        );
        let ta24 = time_min(
            repeats,
            total,
            || run_single(&plan, &b, reps, 24),
            &mut sink,
        );
        let td12 = time_min(repeats, total, || run_batched(&bp, &b, reps, 12), &mut sink);
        let td24 = time_min(repeats, total, || run_batched(&bp, &b, reps, 24), &mut sink);
        println!(
            "{:>6} {:>10.1} {:>10.1} {:>10.1} {:>10.1} {:>10.1}  {:>10.1}  {:>10.1}",
            nv, ta, tb, tc, tcw, ta24, td12, td24
        );
    }
    println!("(sink {sink:.6e})");
}
