# Benchmark: Rust port vs. C++ reference (phase R3 acceptance)

Measured 2026-11-30 with `scripts/benchmark.sh 7 5` (golden circuits and CLI: median of 7 runs;
batch benchmark: median of 5 complete runs). Same machine, release builds, default target CPU.

- Machine: AMD Ryzen 9 9900X3D (12 cores, 24 threads), 125 GB RAM, Windows 11
- C++: g++ 16.2.0 (MSYS2 UCRT64), `-O3 -DNDEBUG`, engine at the last C++ commit of branch `rust`
- Rust: rustc 1.100.1, target `x86_64-pc-windows-gnu`, `cargo build --release`, commit b94a227

## Golden benchmark circuits (median of 7 runs, ms; Rust/C++ < 1 is faster)

| case | C++ median | Rust median | Rust / C++ | samples (C++, Rust) |
|---|---|---|---|---|
| bench_rc_ladder_10 | 0.567 | 0.534 | 0.942 | 501, 501 |
| bench_rc_ladder_100 | 9.581 | 8.225 | 0.858 | 501, 501 |
| bench_diode_chain_20 | 0.895 | 0.822 | 0.918 | 101, 101 |
| bench_mos_bank_4 | 15.446 | 7.681 | 0.497 | 1217, 1217 |
| bench_mos_bank_32 | 65.546 | 54.623 | 0.833 | 1217, 1217 |

## CLI, rc_ladder_300.cir (wall time incl. process start, median of 7 runs, ms)

| tool | median | min | max |
|---|---|---|---|
| cpp | 309.085 | 305.809 | 432.741 |
| rust | 216.107 | 212.796 | 317.105 |

## Batch benchmark (median of 5 complete runs, ns per variant; columns as in the C++ tool)

### cpp

| B | a_single | b_scalar | c_simd | c_simd_wB | a_omp24 | d_omp12 | d_omp24 |
|---|---|---|---|---|---|---|---|
| 1 | 6854.3 | 12912.8 | 11474.0 | 11331.7 | 618.0 | 1455.7 | 1135.7 |
| 16 | 6922.7 | 6211.5 | 3298.1 | 3279.4 | 594.5 | 385.8 | 293.7 |
| 256 | 6919.8 | 5278.4 | 2962.0 | 2944.8 | 605.3 | 357.9 | 301.1 |
| 1000 | 7008.2 | 5290.8 | 2965.4 | 3418.8 | 600.6 | 355.0 | 297.9 |
| 10000 | 7033.3 | 5325.1 | 3003.6 | 6941.8 | 611.8 | 351.9 | 307.9 |

### rust

| B | a_single | b_scalar | c_simd | c_simd_wB | a_omp24 | d_omp12 | d_omp24 |
|---|---|---|---|---|---|---|---|
| 1 | 6645.1 | 8538.2 | 8538.2 | 8584.8 | 629.2 | 1406.1 | 1216.3 |
| 16 | 6687.1 | 3590.9 | 3590.9 | 3585.6 | 622.0 | 427.4 | 319.9 |
| 256 | 6741.7 | 3197.4 | 3197.4 | 3131.0 | 628.0 | 375.3 | 317.4 |
| 1000 | 6688.3 | 3210.9 | 3210.9 | 3573.1 | 631.6 | 356.6 | 319.7 |
| 10000 | 6917.1 | 3254.5 | 3254.5 | 6914.2 | 670.1 | 387.3 | 327.9 |

## Assessment

- Golden benchmark circuits (the R2 benchmark set) and the CLI: Rust is faster in every case
  (Rust / C++ 0.50 to 0.94; CLI 216 ms vs. 309 ms).
- Batch micro-benchmark (`batch_bench`, factor + solve of many matrices with one pattern):
  - `a_single` and `b_scalar`: Rust faster (`b_scalar` 3.2 us vs. 5.3 us at B >= 256).
  - `c_simd`: C++ has a separate explicit SIMD kernel, Rust one kernel (the `b_scalar` and `c_simd`
    columns time the same code). Rust is 8 to 9 % slower than the C++ SIMD kernel at B >= 16 and
    26 % faster at B = 1.
  - Multithreaded columns (`a_omp24`, `d_omp12`, `d_omp24`; C++ OpenMP, Rust std threads with
    static partition): Rust 0 to 11 % slower at B >= 16 (worst: `d_omp12` at B = 16, 427 vs. 386 ns;
    `a_omp24` at B = 10000, 670 vs. 612 ns), 3 % faster for `d_omp12` at B = 1.
- Open: the multithreaded and SIMD columns of the batch micro-benchmark. The batched solver is not
  used by the transient engine or the CLI.
