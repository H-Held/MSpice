# 008 - Summary

- Result: done. One run splits the work of the compiled solver into blocks on several cores
  (`Settings::threads`, `--threads`, project file `threads`); `auto` by default, with a trial
  of team against one core. Same bits for every core count. R5 on suite50 (Henry,
  2026-12-18, option A of [the decision](../../../decisions/closed/2026-12-18-008-speed-goal.md)).
- Merged into: `dev`
- Version impact: Z (faster; new option values and sidecar key are additive)
- Last complete progress: commit `f8d4ce7`, `tickets/008-threads-in-one-run/PROGRESS.md`
  (how it works, earlier measurements, fixed core counts, deviations).
- Base: Lucas' reference `303bd74`; `unsafe` review `docs/reviews/2026-12-18-008-unsafe.md`
  (one bug on the panic path fixed with a test).

## R5 measurement (2026-12-18, i7-9850H, 6 cores / 12 threads, Linux)

Wall time of `run -o <file>`, median of 7, `auto` and `--threads 1` alternating; CSV of both
equal (sha256) for all 50. Long netlists and every netlist where `auto` took more than one
core. The 25 short netlists all on one core, gain 0.93 to 1.34.

| Circuit | Class | Cores `auto` | `--threads 1` s | `auto` s | Gain |
|---|---|---|---|---|---|
| `cmos_l1_adder6_nand` | long | 1 | 2.644 | 2.172 | 1.22 |
| `cmos_l2_counter_decoder` | long | 1 | 1.838 | 1.657 | 1.11 |
| `cmos_l3_shift_clock_tree` | long | 1 | 2.340 | 2.127 | 1.10 |
| `diode_l1_dickson_pump60` | long | 1 | 2.081 | 1.924 | 1.08 |
| `diode_l2_diode_ladder` | long | 1 | 1.752 | 1.413 | 1.24 |
| `diode_l3_diode_matrix` | long | 6 | 1.458 | 1.132 | 1.29 |
| `filt_l1_mfb_bank24` | long | 1 | 1.003 | 0.601 | 1.67 |
| `filt_l2_resonator_chain60` | long | 1 | 1.446 | 0.730 | 1.98 |
| `filt_l3_sk_spectrum36` | long | 1 | 3.366 | 2.993 | 1.12 |
| `lc_l1_lc_grid2d` | long | 1 | 0.928 | 0.588 | 1.58 |
| `lc_l2_lossy_tline` | long | 2 | 1.355 | 0.875 | 1.55 |
| `lc_l3_pdn_grid` | long | 4 | 1.406 | 0.953 | 1.47 |
| `opamp_l1_inverting_chain20` | long | 6 | 1.493 | 0.932 | 1.60 |
| `opamp_l2_follower_ladder20` | long | 6 | 1.326 | 0.806 | 1.64 |
| `opamp_l3_inamp_summer_integrator` | long | 6 | 1.466 | 0.826 | 1.77 |
| `osc_l1_ring_lc` | long | 1 | 1.194 | 0.665 | 1.79 |
| `osc_l2_colpitts_ring` | long | 1 | 1.279 | 1.057 | 1.21 |
| `osc_l3_phase_shift_line` | long | 1 | 1.003 | 0.743 | 1.35 |
| `rc_l1_grid` | long | 1 | 1.171 | 0.786 | 1.49 |
| `rc_l2_coupled` | long | 1 | 1.297 | 0.814 | 1.59 |
| `rc_l3_longladder` | long | 1 | 1.378 | 0.775 | 1.78 |
| `smps_l1_buck_4phase` | long | 1 | 2.232 | 1.425 | 1.57 |
| `smps_l2_buck_3phase_pdn` | long | 1 | 1.455 | 1.028 | 1.41 |
| `timer_l1_monostable_ring` | long | 4 | 1.141 | 0.942 | 1.21 |
| `timer_l2_pwm_four_phase_buck` | long | 1 | 1.077 | 0.941 | 1.14 |

R5 holds: 11 long netlists at least 1.5 (3 of them, `opamp_l1` to `opamp_l3`, with 6 solver
cores); all 7 netlists with more than one core between 1.21 and 1.77 (at least 0.95). Gains on
one solver core come from the CSV writer threads of 161 (`--threads 1` writes with one
thread); the reverse (`opamp_s3_inamp` 0.93, one core) goes to ticket 193.

## eval.md checks

| # | Result |
|---|---|
| C1 | partly: default `0`; stats `threads` is the count `auto` takes (at most 4 or 6, trial), not `available_parallelism()` (PROGRESS, deviation) |
| C2 | pass: small run 1 core (`a_small_run_takes_one_core`); `bench_mos_bank_512` with 1000: 12 (all available), same checksum |
| C3, C4 | pass: `threads_option_needs_a_positive_integer_or_auto`, outputs equal |
| C5 | not run (CPU load watch); `opamp_l1` shows 6 cores in `--timing` and 1.6 times |
| C6, C8 | not run as mutants; R4 by construction (one writer per slot, middle phase on one core); bits checked by C7 |
| C7 | pass: checksums of all bench cases equal for 1, 2, 4, 0; suite50 50 of 50 equal for 1, 2, 4 cores and `auto` |
| C9 | pass: table above |
| C10, C11 | removed with the new R5 (decision A) |
| C12 | pass: `a_failed_worker_gives_a_solver_error`, `the_leader_keeps_the_memory_until_every_core_is_back` |
| C13 | pass: `bench_rc_ladder_2000` with `threads = 0`: 1 core, same checksum as 1 |
| C14 | not run as mutant |
| C15 | pass: `every_thread_count_gives_the_same_output` (project file 2, then `--threads 1`) |
| C16 | pass: `threads_of_the_project_file_needs_a_positive_integer_or_auto` |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (after merging `dev` `0a1f5cc`) | 1684 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |

## Test changes

None.

## Not verified, open points

- Machine with 8 cores (eval Setup): measured on 6. Windows: only by CI.
- Mutants C6, C8, C14 and the CPU load check C5 not run.
- CSV writer `auto` against one thread: ticket 193.
