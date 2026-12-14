// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Batch benchmark (port of `engine/apps/batch_bench`): time per variant for factor+solve of B
//! matrices with one MNA pattern, using [`SparsePlan`] in a loop and [`BatchedPlan`] over
//! chunks, with threads over the work items in place of OpenMP (static partition, as
//! `schedule(static)`).
//!
//! Run in release mode: `cargo run --release -p lohuwika-core --example batch_bench -- [chunk=64] [repeats=3]`.
//!
//! Deviation: the C++ `BatchedPlan` has a scalar and a SIMD kernel; the Rust port has one
//! kernel (see `sim::batched_plan`). The columns `b_scalar` and `c_simd` therefore time the same
//! code and are kept only for the layout of the table.

#[path = "../tests/support/mod.rs"]
mod support;

use std::sync::{mpsc, Arc};
use std::time::Instant;

use lohuwika_core::sim::batched_plan::BatchedPlan;
use lohuwika_core::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};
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

/// Work of one parallel region: `body(lo, hi)` over a contiguous item range.
type Body<'a> = Arc<dyn Fn(usize, usize) -> f64 + Send + Sync + 'a>;

/// Persistent worker threads, like the thread pool of the OpenMP runtime: the threads are
/// started once per scope, not per parallel region, so a region costs a wake-up, not a
/// thread start.
struct Pool<'a> {
    jobs: Vec<mpsc::Sender<(Body<'a>, usize, usize)>>,
    results: mpsc::Receiver<(usize, f64)>,
}

impl<'a> Pool<'a> {
    /// Start `threads - 1` workers in `scope` (the calling thread is worker 0).
    fn new<'s>(scope: &'s std::thread::Scope<'s, 'a>, threads: usize) -> Self {
        let (done, results) = mpsc::channel();
        let jobs = (1..threads)
            .map(|t| {
                let (tx, rx) = mpsc::channel::<(Body<'a>, usize, usize)>();
                let done = done.clone();
                scope.spawn(move || {
                    while let Ok((body, lo, hi)) = rx.recv() {
                        if done.send((t, body(lo, hi))).is_err() {
                            break;
                        }
                    }
                });
                tx
            })
            .collect();
        Self { jobs, results }
    }

    /// Run `body` for `0..items` on `threads` threads (at most the pool size) with a static
    /// contiguous partition (OpenMP `schedule(static)`), and return the sum of the results in
    /// thread order.
    fn sum(&self, threads: usize, items: usize, body: Body<'a>) -> f64 {
        let threads = threads.clamp(1, self.jobs.len() + 1);
        if threads == 1 {
            return body(0, items);
        }
        let per = items.div_ceil(threads);
        let range = |t: usize| ((t * per).min(items), ((t + 1) * per).min(items));
        for t in 1..threads {
            let (lo, hi) = range(t);
            self.jobs[t - 1]
                .send((Arc::clone(&body), lo, hi))
                .expect("worker alive");
        }
        let (lo, hi) = range(0);
        let mut parts = vec![0.0; threads];
        parts[0] = body(lo, hi);
        for _ in 1..threads {
            let (t, s) = self.results.recv().expect("worker result");
            parts[t] = s;
        }
        parts.iter().sum()
    }
}

/// (a) Loop over variants, one [`SparsePlan`] factor and solve each.
fn run_single<'a>(
    pool: &Pool<'a>,
    plan: &'a SparsePlan,
    b: &'a Batch,
    reps: usize,
    threads: usize,
) -> f64 {
    let nnz = plan.nnz();
    let n = plan.size();
    let slots = plan.slots();
    let items = reps * b.nv;
    pool.sum(
        threads,
        items,
        Arc::new(move |lo, hi| {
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
        }),
    )
}

/// (b)-(d) [`BatchedPlan`] over the chunks of the batch.
fn run_batched<'a>(
    pool: &Pool<'a>,
    bp: &'a BatchedPlan,
    b: &'a Batch,
    reps: usize,
    threads: usize,
) -> f64 {
    let nnz = bp.nnz();
    let n = bp.size();
    let slots = bp.slots();
    let nchunks = b.soa_vals.len();
    let items = reps * nchunks;
    pool.sum(
        threads,
        items,
        Arc::new(move |lo, hi| {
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
        }),
    )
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
        let (plan, bp, b, bw) = (&plan, &bp, &b, &bw);
        std::thread::scope(|s| {
            let pool = Pool::new(s, 24);
            let pool = &pool;
            let ta = time_min(
                repeats,
                total,
                || run_single(pool, plan, b, reps, 1),
                &mut sink,
            );
            let tb = time_min(
                repeats,
                total,
                || run_batched(pool, bp, b, reps, 1),
                &mut sink,
            );
            let tc = tb; // one kernel in the Rust port (see module documentation)
            let reps_w = (reps / 4).max(1);
            let tcw = time_min(
                repeats,
                (reps_w * nv) as u64,
                || run_batched(pool, bp, bw, reps_w, 1),
                &mut sink,
            );
            let ta24 = time_min(
                repeats,
                total,
                || run_single(pool, plan, b, reps, 24),
                &mut sink,
            );
            let td12 = time_min(
                repeats,
                total,
                || run_batched(pool, bp, b, reps, 12),
                &mut sink,
            );
            let td24 = time_min(
                repeats,
                total,
                || run_batched(pool, bp, b, reps, 24),
                &mut sink,
            );
            println!(
                "{:>6} {:>10.1} {:>10.1} {:>10.1} {:>10.1} {:>10.1}  {:>10.1}  {:>10.1}",
                nv, ta, tb, tc, tcw, ta24, td12, td24
            );
        });
    }
    println!("(sink {sink:.17e})");
}
