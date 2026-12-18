# 008 - Several CPU cores inside one simulation, automatic or chosen by the user

- Status: in-progress
- Difficulty: expert (concurrency, bit-identical results for every thread count, speed limits)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/008-threads-in-one-run
- Merge into: dev
- Needs: LoHuWiKa#006 (own sparse LU on `dev`)
- Related: LoHuWiKa#007 (same transient loop)
- Decision: [R5: speed goal with the two new bench cases](../../decisions/open/2026-12-18-008-speed-goal.md) (open)
- Version impact: Y

## Goal

Today one simulation runs on one core. There is no automatic core choice and no
user option; threads exist only in the example `batch_bench`. Like LTspice:
one simulation splits its work into blocks and runs them on several cores.
Automatic by default, user can set the number.

## Findings (2026-12-17)

Measured 2026-12-16 on a Ryzen 9 9900X3D (2 x 6 cores), Windows 11, release build, with the
compiled solver of 162. Reference branch `ticket/008-threads-in-one-run--reference` (`303bd74`), switch
`LOHUWIKA_CORES=<n>`.

**Recommendation: do this ticket after 162.** The general solver is about to be replaced. The numbers below are
for the compiled solver. Splitting the general solver was not tried.

How it works there:

- `compiled/split.rs`: the statements of the solver form a graph. Union-find joins dependent statements into
  groups up to a cost limit. Result: `first` (independent parts, parallel), `middle` (joint part, one
  core), `last` (independent parts, parallel). These are the subnets, found automatically. The limit is tried
  from 1 to 32 pieces, the best estimate wins.
- `compiled/team.rs`: threads wait in a loop (yield after 20 000 turns), not in the system. One meeting
  costs about 0.1 to 0.25 us. Waking a sleeping thread would cost more than a whole step.
- Device loops, residual check and acceptance are split by rows or lanes. Maxima are joined in a fixed way.
- Every statement gives the same bits on any core. So results do not depend on the number of cores. A first version
  differed on 3 circuits, because one thread reset the shared maximum too early. Fixed; in the second run
  (10 circuits, 3 of them the former failures) all were equal. Repeat for all 50 circuits.

Solver time against 1 core:

| Circuit | Time per step | Result |
|---|---|---|
| chain of 60 op-amps | about 120 us | 2.4 times with 6 cores |
| chain of 200 op-amps | about 400 us | 1.9 to 2.0 times with 6 to 8 cores, 0.5 times in one run with 2 cores |
| `opamp_l1` to `l3` | 27 to 38 us | 1.4 to 1.7 times with 4 cores |
| `diode_l3` | 29 us | 1.1 to 1.3 times with 4 cores |
| `cmos_l1` to `l3`, `timer`, `lc_l1` | 6 to 12 us | 0.9 to 1.1 times with 2 to 4 cores |
| `smps_l1` | 1.1 us | 0.46 times with 2, 0.22 times with 6 cores |
| ladders and lines (`rc_l2`, `rc_l3`, `lc_l2`) | 2 to 13 us | no gain, one long chain |

All 25 long circuits together: 0.95 times with 2, 0.85 with 4, 0.73 with 6 cores. So never switch it on for all.

Consequences:

- The choice must follow the cost per step, not `n`. Suggested: several cores from about 30 us per step, 4 to 6 cores at
  most. The operation counts are known after planning. Better still: measure the first 1000 steps with 1 and with
  4 cores and keep the faster (same bits, so switching is safe).
- R1 names `N_PAR` with `n`. Better: a limit in operations per Newton iteration. Henry wanted "only the sensible number".
- Pinning to one half of the CPU matters (10 circuits, 4 cores, mean): free 0.97, second half 1.05, first half 0.84 times.
  Op-amps: free 1.4 to 1.5, second half 1.5 to 1.7. One machine only, so do not pin by default.
- Behavioural formulas stay on one core: `Behaviour = Box<dyn Fn>` is not `Sync`. Changing this breaks the public API
  and needs a decision. 163 (compiled formulas) avoids the question.
- For many small runs (`.step`, Monte Carlo) one run per core is better: see 062.

## Requirements

- R1: `Settings` gets `threads: usize`. The value is an upper limit, never a
  must. `0` = automatic (default): limit from
  `std::thread::available_parallelism()`. A value above the available cores is
  reduced to it. For every value: 1 thread when the run is too small to gain
  (`n < N_PAR`, single-core path without thread pool). `N_PAR` chosen by
  measurement, one constant, documented in code comment and `docs/`.
- R1b: Only the sensible number of threads. The run also takes 1 thread, with
  no error and no warning, when its work has no independent blocks: for example
  the elimination tree of the sparse LU is one chain, or device evaluation
  depends on the result of another device in the same step. Fewer independent
  blocks than threads: threads = number of blocks. Results stay as in R4.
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
- R7: Project limit. `lohuwika run` reads `threads` (integer `>= 1` or `"auto"`)
  from section `[simulation]` of the project sidecar file
  `<netlist stem>.lohuwika.toml` in the folder of the netlist, if the file
  exists. Order: `--threads` > sidecar > `auto`. API users set
  `Settings::threads`; the sidecar is a CLI feature. lohuwika-studio stores its
  own per-project value and always passes `--threads` (studio#006).

## Edge cases and errors

- `--threads 0`, `--threads -1`, `--threads abc`, `--threads` without value:
  exit code 2, stderr
  `lohuwika: error: option --threads needs a positive integer or 'auto'`, then
  `Run 'lohuwika --help' for usage.` No output file written.
- `--threads 1000` on a machine with fewer cores: runs, stats `threads` equals
  the available cores.
- `available_parallelism()` fails: 1 thread, no error.
- Sidecar `threads = 0`, `-3` or `"abc"`: exit code 2, stderr
  `lohuwika: error: <file>:<line>: threads needs a positive integer or 'auto'`.
  No output file written. Sidecar without `[simulation]` or without `threads`:
  `auto`, no error.
- A worker thread panics: the run returns `Error::Solver` instead of hanging
  or aborting the process (assumed text: `worker thread failed`).

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/settings.rs`: `threads`.
- `crates/lohuwika-core/src/sim/circuit/transient.rs`: blocks for device
  evaluation and stamping.
- Sparse LU of LoHuWiKa#006: parallel numeric factor.
- `crates/lohuwika-core/src/sim/circuit/mod.rs`: stats `threads`.
- `crates/lohuwika-cli/src/lib.rs`: option, help text, sidecar key `threads`.
- `crates/lohuwika-core/examples/bench_circuits.rs`: 2 new cases, option for the
  thread count.
- `docs/`: `N_PAR`, option.

## Out of scope

- Several simulations in parallel (batch, sweep).
- `batch_bench`, `SparsePlan`, `BatchedPlan`.
- Golden data and limits. The C++ `bench_time.cpp` gets no new cases.
- New crate dependencies (thread pool of `std` only) (assumed).

## Decisions and assumptions

- 2026-12-03: Henry confirmed the sidecar key `[simulation] threads` in
  `<netlist stem>.lohuwika.toml` (R7).
- 2026-12-03: Henry: default uses all cores, but only the sensible number;
  small runs and runs with dependencies fall back to 1 core without error
  (R1, R1b). Limit by CLI, API and per project (R7).
- 2026-12-03: sidecar `<netlist stem>.lohuwika.toml`, section `[simulation]`, key
  `threads` (assumed). Full sidecar format is INT-09 and still open
  (`docs/OPEN_QUESTIONS.md`); INT-09 keeps this key. Only this key is read here.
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
