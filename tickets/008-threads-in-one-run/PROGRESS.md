# 008 - Progress

- Base commit: `bd91587` (`ticket/163-compiled-solver-all-parts`, 163 parts 6 to 8, CI
  green); `dev` merged in before the push.
- Start: commit `303bd74` of `ticket/008-threads-in-one-run--reference` (Lucas) taken over
  without commit (`cherry-pick -n`): `split.rs`, `team.rs`, `Program::run_at`,
  `Devices::counts`, `in_order`, `part`, the crew in `run.rs`. The reference chose the cores
  with `LOHUWIKA_CORES`; replaced by `Settings::threads`.
- 2026-12-18, machine: i7-9850H, 6 cores / 12 threads, Linux. Not 8 cores as the Eval asks.

## What was done

- R1: `Settings::threads` (0 = auto, default). `compiled::cores` decides:
  - limit = `available_parallelism()` (error: 1), a number given is reduced to it;
  - one core below `N_PAR` = 4000 (work of one Newton iteration in `split::cost` units, plus
    40 per junction, MOSFET and charge);
  - one core when `Devices::in_order` is false (LED strands, saturating inductors, early
    switches);
  - `auto`: at most 4 cores, 6 from a work of 20000 (measured, below).
- R1b: `split::blocks` counts the cores with work in the first phase of the split of the
  main program (Newton iteration, linear: step); `max` with the MOSFET and junction count.
  Fewer than 2: one core. Fewer than the limit: as many as blocks. Counting without building
  the split: the split cloned the code 6 times (10 ms for a chain of 2000 RC sections).
- `auto` also tries (`run.rs` `Trial`): the first 6 blocks of 200 Newton iterations
  alternate between all cores and one; the team stays only when at least 3 % faster. Both
  give the same bits. Reason: the plan cannot tell (below). Parked cores sleep (team.rs
  `wait`: spin, yield, then 100 µs sleeps).
- R2: `--threads` existed since 161/162 for the CSV writer; now also
  `simulation.settings.threads`. Error text unchanged, as R2 asks. Help text updated.
- R3: from the reference: devices in blocks per core, the factor in first / middle / last
  phases (`split`).
- R4: no sum in an order that depends on the cores: every slot has one writer, the middle
  phase runs on one core.
- R6: `SimResult::threads`, `--timing` key `threads`, stored in the cache entry.
- R7: sidecar key `threads` (integer `>= 1` or `"auto"`), `--threads` wins. Error: exit 2,
  `lohuwika: error: <file>:<line>: threads needs a positive integer or 'auto'` plus the
  usage line. New `cache::SidecarError` (usage or input).
- Worker panic: `Team::run_guarded` catches it, `Error::Solver("worker thread failed")`.
  Before, the leader's `assert!` unwound the process.

## Measurements

Long suite50 circuits (25), `taskset -c 0-5`, `solve_s`, median of 3, `--threads 1`
against `auto`; outputs compared by sha256 of the CSV:

| circuit | 1 | auto | cores | gain | CSV |
|---|---|---|---|---|---|
| cmos_l1_adder6_nand | 1.462 | 1.348 | 1 | 1.08 | same |
| cmos_l2_counter_decoder | 1.029 | 1.140 | 1 | 0.90 | same |
| cmos_l3_shift_clock_tree | 1.426 | 1.421 | 1 | 1.00 | same |
| diode_l1_dickson_pump60 | 1.306 | 1.293 | 1 | 1.01 | same |
| diode_l2_diode_ladder | 1.077 | 1.034 | 1 | 1.04 | same |
| diode_l3_diode_matrix | 0.963 | 0.688 | 6 | 1.40 | same |
| filt_l1_mfb_bank24 | 0.461 | 0.319 | 1 | 1.45 | same |
| filt_l2_resonator_chain60 | 0.420 | 0.330 | 1 | 1.27 | same |
| filt_l3_sk_spectrum36 | 2.112 | 1.937 | 1 | 1.09 | same |
| lc_l1_lc_grid2d | 0.323 | 0.233 | 1 | 1.39 | same |
| lc_l2_lossy_tline | 0.621 | 0.568 | 2 | 1.09 | same |
| lc_l3_pdn_grid | 0.668 | 0.491 | 4 | 1.36 | same |
| opamp_l1_inverting_chain20 | 0.972 | 0.520 | 6 | 1.87 | same |
| opamp_l2_follower_ladder20 | 0.833 | 0.435 | 6 | 1.92 | same |
| opamp_l3_inamp_summer_integrator | 0.975 | 0.461 | 6 | 2.11 | same |
| osc_l1_ring_lc | 0.419 | 0.322 | 1 | 1.30 | same |
| osc_l2_colpitts_ring | 0.739 | 0.610 | 1 | 1.21 | same |
| osc_l3_phase_shift_line | 0.522 | 0.515 | 1 | 1.01 | same |
| rc_l1_grid | 0.468 | 0.393 | 1 | 1.19 | same |
| rc_l2_coupled | 0.483 | 0.382 | 1 | 1.27 | same |
| rc_l3_longladder | 0.450 | 0.389 | 1 | 1.16 | same |
| smps_l1_buck_4phase | 0.921 | 0.956 | 1 | 0.96 | same |
| smps_l2_buck_3phase_pdn | 0.731 | 0.763 | 1 | 0.96 | same |
| timer_l1_monostable_ring | 0.933 | 0.732 | 4 | 1.27 | same |
| timer_l2_pwm_four_phase_buck | 0.964 | 0.781 | 1 | 1.24 | same |

- Gains with 1 core on both sides come from `--threads` of the CSV writer (162): `--threads 1`
  also writes with one thread. Seen apart from 008 on the base binary: chain of 2000 RC
  sections, `-o /dev/null`, `solve_s` 0.068 s with `--threads 1`, 0.13 to 0.15 s with
  `--threads 6`. Not changed here; for Henry.
- Fixed core counts before the trial (`LOHUWIKA_CORES` of the reference, same machine, best
  of 2, 4, 6 cores): below a work of 4000, 3 of 7 lost with every count (`smps_l1` 938:
  0.58, `diode_l2` 3917: 0.80, `osc_l3` 1259: 0.94), 4 gained at most 1.28 (`filt_l1`).
  Above it no rule by work: `opamp_l3` (55172) 2.01 on 6 cores, `cmos_l3` (20996) at best
  1.02 and 0.81 on 6, `cmos_l2` (22621) 1.08. So the trial.
- Bits: all 50 suite50 CSV equal with 1, 2 and 4 cores (sha256).
- `bench_circuits` checksums (C7): 5 old cases equal to Base `bd91587` with `threads` 1, 2, 4,
  0 (they run on the general solver and never reach `cores`). New cases equal for 1, 2, 4, 0.
- R5 not met: `bench_mos_bank_512` 60 to 70 ms with 1, 2, 4 and 6 cores (median of 7, three
  rounds): about 11 µs per Newton iteration, most of it outside the shared parts.
  `bench_rc_ladder_2000` is one chain: R1b keeps it on one core. Decision asked:
  `decisions/open/2026-12-18-008-speed-goal.md`.

## Deviations, assumptions

- `N_PAR` counts work, not unknowns: the 25 long circuits show no rule by `n`.
- C1 asks stats `threads` = `available_parallelism()` with `threads = 0`. `auto` takes at most
  4 or 6 (measured: 6 beats 4 only from a work of 20000; 12 hardware threads on 6 cores were
  not measured as useful). A number given (C2 with 1000) takes all available cores when the
  circuit has the blocks.
- C5, C10, C11 (callgrind, CPU load) not run: no valgrind on this machine. C10 holds by
  construction: the 5 old cases never reach the compiled solver.
- The trial makes stats `threads` of an `auto` run depend on the machine load; the values do
  not.

## Review

- 2026-12-18: every `unsafe` block reviewed by a second agent:
  `docs/reviews/2026-12-18-008-unsafe.md`. One bug on the panic path (leader freed the memory
  of a job while another core still wrote into it), fixed with a test that fails without the
  fix. Comments and `debug_assert`s P3 to P8 done.
