# 193 - Summary

- Result: done. With `--threads auto` no suite50 netlist and not the RC chain of 2000
  sections runs slower than with `--threads 1`. The CSV writer was not the cause: on a
  real file and on `/dev/null` `auto` formats faster (RC chain: output 0.012 s against
  0.077 s). The one real loss was the solver of 008: `opamp_s3` (work 11039 > `N_PAR`)
  planned a team and ran the trial, the whole run of 662 steps was trial (0.91 to 0.93 times).
  Now `auto` plans no team for runs below 1000 steps at the largest step
  (`TEAM_STEPS`, `compiled/mod.rs`).
- Merged into: `dev`
- Version impact: Z
- Last complete progress: none, work done in one session.
- Base commit: `9a63eeb` (lock on `dev`).

## How

- `tstop / max_step` is a lower bound of the accepted steps (no step is longer than the
  largest step; without tmax the largest step is `min(tstep, tstop / 50)`). Below
  `TEAM_STEPS` = 1000, `auto` returns one core before the team is planned. A number given
  is the user's choice and still plans the team (008 R1).
- Threshold measured on `opamp_s3` with smaller tmax (median of 15, auto against one core):
  200 steps 0.89, 500 0.96, 1000 1.05, 2000 1.05, 4000 1.20. Fewest steps of the long suite50
  circuits: 1120 (`opamp_l2`, 6 cores, 1.6 times): no long circuit loses its team.

## Decisions and assumptions

| When | What | Why |
|---|---|---|
| 2026-12-18 | Fix in the solver choice, not in the CSV writer | the writer was faster with `auto` everywhere; the loss came from the team of 008 (R2) |
| 2026-12-18 | Short runs (below 3 ms to 25 ms) measured with 31 runs | with 7 runs the ratio of runs of 3 to 12 ms scattered from 0.79 to 1.07 on the same binary |
| 2026-12-18 | Fast mode with `auto` now stays on one core (largest step `tstop / 50`: 50 steps) | follows from the bound; fast runs are short. A gain in fast mode needs `--threads <n>` |

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: every suite50 netlist and the RC chain, ratio (1 thread / auto) >= 0.99 after; runs under 25 ms with 31 runs >= 1.00 (table below) |
| C2 | pass: on `dev` before: `opamp_s3` 0.907 (7 runs) and 0.927 (31 runs); RC chain was not slower (2.18 times faster with auto) |
| C3 | pass: solver threads of 008 active (`auto` takes both): the 26 runs above 40 ms are 1.13 to 2.2 times faster with auto |
| C4 | pass: suite50 `same` against `71234ab`, default and `--threads 1`: 50 of 50 each |

Wall time, median of 7 (rows with 31 runs: the short ones re-measured), i7-9850H, 6 cores,
`run -o out.csv`:

| Netlist | before: auto s | before: 1 thread s | before ratio | after: auto s | after: 1 thread s | after ratio |
|---|---|---|---|---|---|---|
| `opamp_s3_inamp` | 0.055 | 0.051 | 0.93 | 0.039 | 0.044 | 1.14 |
| `rc_s1_twint` | 0.011 | 0.010 | 0.99 | 0.009 | 0.009 | 1.02 |
| `diode_s1_bridge_filter` | 0.011 | 0.011 | 0.99 | 0.009 | 0.009 | 1.00 |
| `diode_s3_ring_modulator` | 0.017 | 0.017 | 1.00 | 0.015 | 0.015 | 1.02 |
| `lc_s2_cheby_lowpass7` | 0.008 | 0.008 | 1.01 | 0.006 | 0.006 | 1.00 |
| `diode_s2_two_stage_clipper` | 0.009 | 0.009 | 1.01 | 0.008 | 0.008 | 0.99 |
| `cmos_s3_schmitt_trigger` | 0.009 | 0.009 | 1.02 | 0.008 | 0.008 | 1.01 |
| `cmos_s1_inverter_chain` | 0.006 | 0.006 | 1.02 | 0.005 | 0.005 | 1.03 |
| `osc_s3_astable` | 0.031 | 0.032 | 1.02 | 0.023 | 0.025 | 1.09 |
| `opamp_s1_follower` | 0.006 | 0.006 | 1.03 | 0.017 | 0.017 | 1.04 |
| `timer_s1_astable_multivibrator` | 0.020 | 0.021 | 1.04 | 0.017 | 0.017 | 1.01 |
| `timer_s2_comparator_555_astable` | 0.022 | 0.023 | 1.05 | 0.019 | 0.020 | 1.01 |
| `filt_s2_tuned_bjt_bp` | 0.015 | 0.016 | 1.06 | 0.014 | 0.014 | 1.06 |
| `osc_s1_colpitts` | 0.025 | 0.027 | 1.07 | 0.018 | 0.019 | 1.07 |
| `osc_s2_driven_coupled_rlc` | 0.014 | 0.015 | 1.07 | 0.010 | 0.011 | 1.09 |
| `opamp_s2_inverting` | 0.008 | 0.009 | 1.12 | 0.023 | 0.026 | 1.12 |
| `cmos_l3_shift_clock_tree` | 1.577 | 1.772 | 1.12 | 1.548 | 1.805 | 1.17 |
| `rc_s3_tree` | 0.012 | 0.014 | 1.14 | 0.011 | 0.013 | 1.17 |
| `diode_l1_dickson_pump60` | 1.370 | 1.582 | 1.15 | 1.366 | 1.631 | 1.19 |
| `filt_s3_state_variable` | 0.012 | 0.013 | 1.16 | 0.010 | 0.012 | 1.15 |
| `cmos_l2_counter_decoder` | 1.225 | 1.430 | 1.17 | 1.263 | 1.434 | 1.14 |
| `cmos_s2_nand_nor_logic` | 0.022 | 0.026 | 1.18 | 0.021 | 0.025 | 1.17 |
| `smps_s2_boost_gate` | 0.020 | 0.023 | 1.19 | 0.018 | 0.023 | 1.24 |
| `diode_l2_diode_ladder` | 1.145 | 1.365 | 1.19 | 1.011 | 1.381 | 1.37 |
| `filt_l3_sk_spectrum36` | 2.204 | 2.643 | 1.20 | 2.152 | 2.567 | 1.19 |
| `timer_l2_pwm_four_phase_buck` | 0.867 | 1.048 | 1.21 | 0.869 | 1.029 | 1.19 |
| `smps_s1_buck_open` | 0.020 | 0.024 | 1.23 | 0.020 | 0.024 | 1.21 |
| `lc_s3_pdn_small` | 0.012 | 0.015 | 1.25 | 0.010 | 0.012 | 1.25 |
| `lc_s1_delay_line10` | 0.022 | 0.028 | 1.28 | 0.020 | 0.021 | 1.07 |
| `osc_l3_phase_shift_line` | 0.609 | 0.792 | 1.30 | 0.594 | 0.746 | 1.26 |
| `rc_s2_sampsum` | 0.017 | 0.022 | 1.31 | 0.016 | 0.021 | 1.30 |
| `timer_l1_monostable_ring` | 0.786 | 1.037 | 1.32 | 0.756 | 1.013 | 1.34 |
| `filt_s1_sallenkey_bp` | 0.020 | 0.026 | 1.32 | 0.015 | 0.015 | 0.98 |
| `cmos_l1_adder6_nand` | 1.510 | 2.039 | 1.35 | 1.626 | 2.107 | 1.30 |
| `diode_l3_diode_matrix` | 0.823 | 1.139 | 1.38 | 0.769 | 1.039 | 1.35 |
| `osc_l2_colpitts_ring` | 0.700 | 0.969 | 1.38 | 0.695 | 0.937 | 1.35 |
| `lc_l1_lc_grid2d` | 0.547 | 0.802 | 1.47 | 0.443 | 0.663 | 1.50 |
| `smps_l2_buck_3phase_pdn` | 0.944 | 1.386 | 1.47 | 0.951 | 1.351 | 1.42 |
| `rc_l3_longladder` | 0.657 | 0.993 | 1.51 | 0.623 | 0.963 | 1.55 |
| `lc_l3_pdn_grid` | 0.690 | 1.084 | 1.57 | 0.616 | 1.017 | 1.65 |
| `filt_l1_mfb_bank24` | 0.494 | 0.782 | 1.58 | 0.484 | 0.737 | 1.52 |
| `smps_l1_buck_4phase` | 1.214 | 1.932 | 1.59 | 1.284 | 1.877 | 1.46 |
| `opamp_l2_follower_ladder20` | 0.587 | 0.937 | 1.60 | 0.550 | 0.909 | 1.65 |
| `osc_l1_ring_lc` | 0.560 | 0.904 | 1.61 | 0.540 | 0.899 | 1.66 |
| `lc_l2_lossy_tline` | 0.612 | 1.001 | 1.63 | 0.576 | 0.968 | 1.68 |
| `rc_l1_grid` | 0.534 | 0.906 | 1.70 | 0.520 | 0.873 | 1.68 |
| `opamp_l1_inverting_chain20` | 0.642 | 1.127 | 1.75 | 0.632 | 1.080 | 1.71 |
| `filt_l2_resonator_chain60` | 0.634 | 1.131 | 1.78 | 0.561 | 1.087 | 1.94 |
| `rc_l2_coupled` | 0.549 | 0.980 | 1.78 | 0.571 | 0.962 | 1.69 |
| `opamp_l3_inamp_summer_integrator` | 0.613 | 1.098 | 1.79 | 0.541 | 1.057 | 1.96 |
| `rc2000` | 0.155 | 0.336 | 2.17 | 0.122 | 0.180 | 1.48 |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1715 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |

## Test changes

New test `a_short_run_with_auto_takes_one_core` in `crates/lohuwika-cli/tests/threads.rs`
(positive: `--threads 2` takes 2 cores; negative: `auto` on 100 steps takes 1). Mutant with
`TEAM_STEPS = 0`: the test fails (`auto` took 4 cores).

## Not verified, open points

- The threshold was measured on one machine and one circuit; a circuit with much larger work
  per step could gain below 1000 steps (not seen in suite50).
- Fast mode with `auto` gets no team (see decisions).
