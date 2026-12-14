# 008 - Several CPU cores inside one simulation, automatic or chosen by the user

- Status: blocked
- Difficulty: expert (concurrency, bit-identical results for every thread count, speed limits)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/008-threads-in-one-run
- Merge into: dev
- Needs: LoHuWiKa#006 (own sparse LU on `dev`)
- Related: LoHuWiKa#007 (same transient loop)
- Decision: none
- Version impact: Y

## Goal

Today one simulation runs on one core. There is no automatic core choice and no
user option; threads exist only in the example `batch_bench`. Like LTspice:
one simulation splits its work into blocks and runs them on several cores.
Automatic by default, user can set the number.

## Requirements

- R1: `Settings` gets `threads: usize`. The value is an upper limit, never a
  must. `0` = automatic (default): limit from
  `std::thread::available_parallelism()`. A value above the available cores is
  reduced to it. For every value: 1 thread when the run is too small to gain
  (`n < N_PAR`, single-core path without thread pool). `N_PAR` chosen by
  measurement, one constant, documented in code comment and `docs/`.
- R2: CLI `lohuwika run --threads <N|auto>`. `N` is an integer `>= 1`. Without
  the option: `auto`. `lohuwika --help` lists the option.
- R3: Work split inside one run: device evaluation and stamping in blocks, and
  the numeric factor of the sparse LU of LoHuWiKa#006 in independent blocks (for
  example level scheduling of the elimination tree).
- R4: Results bit-identical for every thread count: checksums of
  `bench_circuits` and golden CSV output for `threads` 1, 2, 4 and `0` equal
  to each other and to Base. No reduction in an order that depends on threads.
- R5: Speed (wall time, median of 7, machine with at least 8 cores): new
  benchmark cases `bench_rc_ladder_2000` and `bench_mos_bank_512` in
  `bench_circuits.rs` are with `threads = 0` at least 1.5 times faster than
  with `threads = 1`. Small runs take the single-core path, so they lose
  nothing: the 5 existing cases with `threads = 0` need at most 1 % more
  instructions (callgrind) than with `threads = 1`.
- R6: Stats get `threads`: the number of threads really used.

## Edge cases and errors

- `--threads 0`, `--threads -1`, `--threads abc`, `--threads` without value:
  exit code 2, stderr
  `lohuwika: error: option --threads needs a positive integer or 'auto'`, then
  `Run 'lohuwika --help' for usage.` No output file written.
- `--threads 1000` on a machine with fewer cores: runs, stats `threads` equals
  the available cores.
- `available_parallelism()` fails: 1 thread, no error.
- A worker thread panics: the run returns `Error::Solver` instead of hanging
  or aborting the process (assumed text: `worker thread failed`).

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/settings.rs`: `threads`.
- `crates/lohuwika-core/src/sim/circuit/transient.rs`: blocks for device
  evaluation and stamping.
- Sparse LU of LoHuWiKa#006: parallel numeric factor.
- `crates/lohuwika-core/src/sim/circuit/mod.rs`: stats `threads`.
- `crates/lohuwika-cli/src/lib.rs`: option, help text.
- `crates/lohuwika-core/examples/bench_circuits.rs`: 2 new cases, option for the
  thread count.
- `docs/`: `N_PAR`, option.

## Out of scope

- Several simulations in parallel (batch, sweep).
- `batch_bench`, `SparsePlan`, `BatchedPlan`.
- Golden data and limits. The C++ `bench_time.cpp` gets no new cases.
- New crate dependencies (thread pool of `std` only) (assumed).

## Decisions and assumptions

- 2026-12-02: parallel inside one run, like LTspice. Henry's choice.
- 2026-12-02: ready apart from `Needs`, exception from `Needs: LoHuWiKa#002` like
  005. Henry's choice.
- 2026-12-02: bit-identical results for every thread count (R4), so golden data
  stays valid and runs are reproducible (assumed).
- 2026-12-02: thread number is an upper limit, small runs fall back to one
  core, also with an explicit number (Henry's remark). Small cases measured in
  instructions, not time, because time varies by several percent between runs.
- 2026-12-02: speed limits of R5, new case sizes and the error text of a
  panicking worker (assumed).
