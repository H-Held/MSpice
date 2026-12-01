# Benchmark: Rust port vs. C++ reference (phase R3 acceptance)

Measured 2026-11-30 with `scripts/benchmark.sh 7 5` (golden circuits and CLI: median of 7 runs;
batch benchmark: median of 5 complete runs, each the minimum of 3 repeats). Same machine,
release builds, default target CPU.

- Machine: AMD Ryzen 9 9900X3D (12 cores, 24 threads), 125 GB RAM, Windows 11
- C++: g++ 16.2.0 (MSYS2 UCRT64), `-O3 -DNDEBUG`, engine at the last C++ commit of branch `rust`
- Rust: rustc 1.100.1, target `x86_64-pc-windows-gnu`, `cargo build --release`
  (`codegen-units = 1`, `lto = "fat"`)

## Golden benchmark circuits (median of 7 runs, ms; Rust/C++ < 1 is faster)

| case | C++ median | Rust median | Rust / C++ | samples (C++, Rust) |
|---|---|---|---|---|
| bench_rc_ladder_10 | 0.560 | 0.500 | 0.893 | 501, 501 |
| bench_rc_ladder_100 | 9.447 | 7.997 | 0.847 | 501, 501 |
| bench_diode_chain_20 | 0.890 | 0.780 | 0.876 | 101, 101 |
| bench_mos_bank_4 | 14.967 | 7.018 | 0.469 | 1217, 1217 |
| bench_mos_bank_32 | 65.073 | 52.631 | 0.809 | 1217, 1217 |

## CLI, rc_ladder_300.cir (wall time incl. process start, median of 7 runs, ms)

| tool | median | min | max |
|---|---|---|---|
| cpp | 298.806 | 298.342 | 358.125 |
| rust | 192.635 | 191.263 | 208.674 |

## Batch benchmark (median of 5 complete runs, ns per variant; columns as in the C++ tool)

### cpp

| B | a_single | b_scalar | c_simd | c_simd_wB | a_omp24 | d_omp12 | d_omp24 |
|---|---|---|---|---|---|---|---|
| 1 | 6845.7 | 12833.7 | 11248.7 | 11262.9 | 609.1 | 1213.5 | 1039.0 |
| 16 | 6865.7 | 6156.1 | 3273.2 | 3272.2 | 592.1 | 365.1 | 286.6 |
| 256 | 6841.8 | 5249.0 | 2951.8 | 2926.6 | 585.1 | 318.5 | 293.4 |
| 1000 | 6870.7 | 5263.2 | 2949.4 | 3290.3 | 587.7 | 315.6 | 293.4 |
| 10000 | 7042.5 | 5301.6 | 2990.8 | 6859.1 | 592.0 | 338.9 | 303.0 |

### rust

| B | a_single | b_scalar | c_simd | c_simd_wB | a_omp24 | d_omp12 | d_omp24 |
|---|---|---|---|---|---|---|---|
| 1 | 6639.8 | 7923.1 | 7923.1 | 7930.7 | 611.8 | 909.1 | 752.4 |
| 16 | 6669.2 | 3157.5 | 3157.5 | 3155.9 | 604.7 | 323.9 | 283.4 |
| 256 | 6661.8 | 2911.1 | 2911.1 | 2954.4 | 595.4 | 314.6 | 279.5 |
| 1000 | 6661.4 | 2923.2 | 2923.2 | 3277.2 | 596.2 | 307.4 | 283.4 |
| 10000 | 6835.0 | 2961.8 | 2961.8 | 6650.7 | 602.1 | 313.3 | 289.4 |

## Assessment

- Golden benchmark circuits (the R2 benchmark set) and the CLI: Rust is faster in every case
  (Rust / C++ 0.47 to 0.89; CLI 193 ms vs. 299 ms).
- Batch micro-benchmark: Rust is faster or equal in every column except two:
  - `a_omp24` (SparsePlan loop on 24 threads): Rust 0.4 to 2.1 % slower. In four interleaved
    runs (5 repeats each) C++ ranged 584 to 646 ns, Rust 595 to 646 ns; the mean gap is about 1 %.
    Single-threaded (`a_single`) the same Rust code is 3 % faster.
  - `c_simd_wB` at B = 256: 0.9 % slower in this run; in the interleaved runs it alternated
    (2925 vs. 2930, 2962 vs. 2944, 2929 vs. 2927 ns), i.e. within the run-to-run spread.
- Rust has one lane kernel (SSE2 on x86_64), so `b_scalar` and `c_simd` time the same code.

## Changes that closed the gap (all results bit-identical, checksum of `batch_bench` unchanged)

| change | effect |
|---|---|
| `BatchedPlan` scratch vectors thread-local (as the C++ `thread_local`) instead of one allocation per call | multithreaded columns `d_omp*`: heap contention removed |
| benchmark threads in a persistent pool (as the OpenMP runtime) instead of a thread start per parallel region | `d_omp*` at B = 1 (together with the thread-local buffers and LTO): 1406 -> 909 ns |
| explicit SSE2 lane kernel (8 lanes per step, separate multiply and subtract) | `c_simd` about 4 % |
| `codegen-units = 1`, `lto = "fat"` in the release profile | `c_simd` at B = 256: 3.12 -> 2.92 us |
| byte masks instead of `bool` lane flags in the pivot checks (as the C++ `uint8_t`) | not measurable, kept for parity |

Tried without effect: `u32` index lists (as the C++ `int32_t`), plain auto-vectorised lane loop
(slower).

## Follow-up: profile of `a_omp24` (2026-11-30)

AMD uProf (time-based sampling) of both batch benchmarks: the update loops of
`SparsePlan::factor` compile to the same multiply-subtract sequence in C++ and Rust. The one
difference was thread-local storage. On `x86_64-pc-windows-gnu` Rust has no native TLS:
every `thread_local!` access calls the TLS guard of `std` (two locked updates of a
process-wide counter, `IsThreadAFiber`, `FlsSetValue`) and `TlsGetValue`, once per `factor`
and once per `solve`. The C++ code reads its `thread_local` buffers through the TEB.
`SparsePlan` now keeps its scratch vector on the stack for plans with n <= 256 (commit
`c105500`); larger plans keep the thread-local vector.

Interleaved runs on a quiet machine (5 complete runs each, `a_omp24` over all 25 values of
B, ns per variant; checksum unchanged):

| build | median | mean | min | max |
|---|---|---|---|---|
| Rust before (`c27b751`) | 607.9 | 618.5 | 587.4 | 701.4 |
| Rust after (`c105500`) | 602.5 | 607.2 | 583.9 | 664.5 |
| C++ | 603.6 | 615.5 | 581.0 | 731.5 |

With this, `a_omp24` is at parity with C++ within the run-to-run spread.
