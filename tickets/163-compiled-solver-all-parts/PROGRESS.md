# 163 - Progress

- Base commit: `7e19b86` (`dev`: 165 merged, lock 166).
- Work part by part (rd.md: `ticket/163-compiled-solver-all-parts--<part>`).

## R2: fallback reasons (2026-12-18, before part 1)

Counted with `run --timing`, field `fallback`. Settings of `lohuwika run` everywhere
(golden and core circuits: compiled, adaptive trapezoid with predictor; their own
settings would only count the settings reasons).

| Source | Circuits with a transient | Compiled | Fallback reasons |
|---|---|---|---|
| Netlists in the repository (examples, `scripts/bench` with suite50, CLI test data, SPICE fixtures, ticket repros), with `--library` | 87 | 80 | `operating point retries` 4, `pin drivers` 2 (co-simulation examples), `breakpoints` 1 |
| Library tests (`library-test library`, transient tests) | 14 | 0 | `operating point retries` 14 |
| Golden cases (`engine-golden`, 73) | 73 | 62 | `gate driver or LED strand` 9, `breakpoints` 1, step limit of the test 1 |
| All circuits of the `lohuwika-core` tests (golden included) | 276 | 225 | `gate driver or LED strand` 35, `breakpoints` 6, `saturating inductor` 1, errors of the test settings 9 |
| One small circuit per library part with a switch or a BJT (written for the count) | 7 | 3 | `Early effect` 2 (`generic_npn`, `generic_pnp`), `driven source or settling switch` 2 (`generic_switch`, `generic_comparator`) |

- `operating point retries` is checked first: every circuit with a library part had it and
  it hid the other reasons. After part 1 (same count): library tests 14 of 14 compiled,
  netlists 83 of 87 (`pin drivers` 2, `breakpoints` 1, `structurally singular matrix` 1:
  `library_parts/esr.cir`).
- No hit: `fixed step`, `integration method` (no netlist sets `--fixed-step` or
  `.options method`), `step doubling`, `solver option`, `step log`, `no extrapolated start`.
- `gate driver or LED strand` and `saturating inductor`: only the Rust API of
  `lohuwika-core` builds them (C++ port tests); no netlist, library part or co-simulation
  makes them.

Order of work (assumed): by circuits a user can write.

1. `operating point retries` (every library circuit).
2. `driven source or settling switch`, `Early effect` (library switch, comparator, BJT).
3. R4 formulas.
4. `breakpoints`; `gate driver or LED strand` and `saturating inductor` (Rust API only).
5. Settings reasons and `pin drivers`: no hit, fallback with note (R2).

## Part 1: operating point retries (`--op-retry`)

- 2026-12-18: the compiled continuation repeats a failed step 10 times shorter, as the
  general one (`OP_RETRIES`, `OP_STEP_MIN` shared). Difference: the general solver retries
  only after a Newton failure, the compiled `step` gives no reason; any failure is retried.
- Check tool for R3: `--at-times` of `ticket/162-compiled-solver--check-old-engine`
  (old engine on the time points of a binary table) ported to `7e19b86`, not committed;
  script: run the new binary with `--format bin`, write its times as `LHWKTAB1`, run the
  old engine on them, compare every `v(...)` column. Limit: `10 * (reltol * max |v| +
  abstol)` with the defaults `reltol` 1e-4, `abstol` 1e-8.
- R3 part 1: `library_parts/motors.cir` 4.1e-7 of the limit, `rc.cir` 1.0e-7, `signal.cir`
  4.4e-8, 50 library capacitors 2.4e-7. Check of the check: `rc.cir` with 10.1 uF against
  10 uF: 3.7 times the limit (fails, as it must).
- R5 part 1: 50 RC stages with `generic_capacitor`, `.tran 100n 20m`, `solve_s`, one core
  (`taskset`), 11 runs, median: 0.207 s against 0.931 s on `dev` `2f52635` (4.5 times).
  Unpinned runs on a busy laptop scattered by 2 times; only pinned runs count.
- No circuit of the repository needs a retry, in neither solver (counted with a print in
  both loops: 0). The test checks the fallback and the values, not the retry path.
- `esr.cir`: current source into `generic_capacitor +esr`: `structurally singular matrix`
  (also before part 1, hidden). The pivot order must hold for all six sampled step sizes;
  at the smallest (`1e9 * 2 / max_step`) `ca * C` takes all bits of the series
  conductance. Plain SPICE `I - C - R - V 0`: same. Stays a fallback (safe, never wrong).

## Part 2: settling switches (`--switch`)

- 2026-12-18: the compiled operating point settles the switches of `settle_switch` after
  the continuation, as `settle_op_switches` of the general solver (same rounds, same
  comparison, continuation again after each change); the run starts with the settled
  states. If only the general solver finds the operating point, the run falls back
  (`settling switch`): `start_solution` gives the unknowns, not the switch states.
- Load drivers keep the fallback, now named `driven source` (co-simulation only).
- R3: `sw50` (50 library switches, staggered 10 kHz control) 2.1e-7 of the limit,
  `sw50once` (each switches once) 1.0e-7, `cmp50` (50 library comparators) 1.4e-7, one
  switch 9.8e-8, one comparator 1.4e-7.
- R5 (one core, 11 runs, median `solve_s`, against `dev` `2f52635`): `sw50` 0.672 s
  against 1.929 s (2.9 times), `sw50once` 0.069 s against 0.264 s (3.8 times), `cmp50`
  1.109 s against 2.467 s (2.2 times). Same steps and Newton iterations in both solvers.
  Comparators: behavioural signal and formula per part, still interpreted (R4).
- Test `settling_switches_run_on_the_compiled_solver`: switch and comparator start open
  and are closed in the operating point; fails without the change (fallback).

## Part 3: Early effect (`--early`)

- 2026-12-18: new lane `Early` in `compiled/devices.rs`: collector current
  `(icc - iec) q - iec / br`, `q = 1 - vbc / vaf - vbe / var`, from the two junction lanes of
  the transistor; two conductances (by `vbe`, `vbc`) and one companion current per
  transistor, after the charges and before the formulas. The base current stays on the
  junction lanes. Same formula as the general solver (`transient.rs`).
- R3: `generic_npn` stage 9.9e-7 of the limit, `generic_pnp` stage 8.6e-7, 50 NPN stages
  1.2e-7. Check of the check: the same stage with `v_early=1000` against 100 V: 8.4 times
  the limit.
- R5 (one core, 11 runs, median `solve_s`): 50 library NPN stages 0.042 s against 0.204 s
  on `dev` `2f52635` (4.9 times).
- Tests: `early_effect_follows_the_device_law` (unit, current and both slopes against the
  formula and a central difference, both register widths); mutants checked: without the
  `vaf` or the `var` term of `q` the stage test fails, without a term of a slope the unit
  test fails.
- TC-163-1: `early_effect_runs_on_the_general_solver_with_the_same_bits` (162 R6, C9)
  asserted the fallback; replaced by `early_effect_runs_compiled_within_the_limit` (two
  stages, `vaf` and `var`, limit of R3 against the general solver interpolated between its
  points: 9.4e-8) and `gear_runs_on_the_general_solver_with_the_same_bits` (the fallback
  with the same bits, as C9 of 162; Gear, because Euler is the next part).
- Only through the Rust API: `var` (the library part sets `vaf` only, SPICE `.model`
  refuses `vaf`).

## Part 4: LED strands (`--led`)

- 2026-12-18: new lane `Leds` in `compiled/devices.rs`: slope and companion current of
  `LedCurve` in one pass (one `exp` for softplus and logistic, `ln(1 + e)` in Goldberg's
  form, one power), with the inline `exp` and `ln` of the junctions, so the loop is widened
  like the junctions. `exp` arguments held within +-700 (its domain; below e^-700 the terms
  vanish). Probed currents: new `Probe::Led`, the current from `LedCurve::amps` at the
  output, as the general solver; other probes without a branch keep the fallback.
- Unit test `led_strands_follow_the_curve`: 600 voltages from -30 V to 30 V, three curves
  (small and large `p`, `s` 0.01 V to 0.25 V, 45 degC): slope and current within 1e-12 of
  `LedCurve::siemens` and `amps`; both register widths give the same bits.
- Test `led_strands_run_compiled_within_the_limit` (`lohuwika-core`,
  `tests/compiled_parts.rs`): three strands, PWM, probes; mutants: companion current 1 %
  off: 6.6 times the limit, probe current 1 % off: 10 times.
- R5: 50 strands, `.tran` 2 ms, step 1 us, one core, 21 runs after warm-up, median:
  0.016 s against 0.053 s (3.3 times). Same steps and Newton iterations (2042, 4141).
  First version with `LedCurve::amps` and `siemens` as they are: 1.4 times; one pass with
  `lohuwika_math`: 1.96 times.
- Reachable only through the Rust API (golden cases `models_led_curve*`); no netlist or
  library part builds an LED strand.

## Part 5: saturating inductors

- 2026-12-18: new lane `Saturating` in `compiled/devices.rs`: per Newton step
  `ca L(ig)` (matrix) and `ca (phi(ig) - L(ig) ig)` (right-hand side), per step `ca phi`
  of the last point in the step slot of the inductor, as the general solver.
  `InductorCurve::flux_and_inductance` (new, crate only): flux and inductance with one
  segment search, the same formulas. Coupled saturating inductor: fallback (none can be
  built today, the guard keeps it so).
- Notice above the last table point: same text, once per inductor, from the recorded
  points as the general solver. First version built the text for every row above the
  table: 1.9 times only; now a flag per inductor.
- Test `saturating_inductor_runs_compiled_within_the_limit`: pulses past the last point
  (2 A), same notices, within the limit; mutant flux 1 % off: the run fails.
- R5: 50 inductors, one core, 21 runs, median: 0.0113 s against 0.0696 s (6.2 times).
  Same steps and Newton iterations (4018, 8079).
- Only through the Rust API (`inductor_types.rs` C3); no netlist or library part builds
  one.

## Part 6: `method=euler`

- 2026-12-18: every compiled step with Backward Euler (`ca = 1/h`, no trapezoid term);
  the Newton start is still extrapolated after the start, the error estimate always by step
  doubling, as the general solver (its predictor estimate needs the trapezoid). Gear
  (`BDF2`) stays a fallback.
- R3 with `.options method=euler` on every fifth suite50 netlist (10): 1.9e-7 to 9.3e-7 of
  the limit, `opamp_l2_follower_ladder20` 8.7e-6. `cmos_l1_adder6_nand`: the check tool
  refuses the time points (two half steps end a few ulp beside a source edge, which
  `--at-times` takes as passed over); compared instead with the general solver's own run,
  interpolated: 0.31 of the limit (at a fast edge).
- R5 (one core, median of 5, against `dev` `2f52635`): `filt_s1_sallenkey_bp` 0.039 s against
  0.183 s (4.7 times), `osc_s3_astable` 0.060 against 0.236 (3.9), `smps_s2_boost_gate`
  0.036 against 0.109 (3.0), `rc_s2_sampsum` 0.0068 against 0.0217 (3.2), `lc_l3_pdn_grid`
  6.7 s against 28.7 s (4.3, not pinned).
- Test `backward_euler_runs_compiled_within_the_limit` (LED strands, saturating inductor).

## Part 7: breakpoints

- 2026-12-18: the compiled time loop limits the step to the next breakpoint of the circuit,
  with the tolerance of the general solver (`t + max(1e-15, 1e-12 |t|)`).
- R3: `tickets/archive/117-fixed-step-ramp-threshold/repro/r1b_time_source.cir` (only repo
  netlist with a breakpoint): 5.1e-12 of the limit; 0.0046 s against 0.0071 s (not pinned).
- Test `breakpoints_run_compiled_within_the_limit`: lands on both breakpoints, same rejected
  steps, within the limit; mutant breakpoint 1 ns late: fails.

## Part 8: gate drivers

- 2026-12-18: a gate driver compiles to two switch slots (output to VDD, output to GND) with
  one state, plus GMIN on the input. After each accepted step the input is sensed with
  hysteresis, the crossing interpolated and the change scheduled after the delay, with the
  operations of `settle` in the general solver; the pending change limits the step.
- First version lost the sensed level and the pending time between steps (`accept` copied
  only the switch states): edges 20 ns late. Found by the test below.
- Test `gate_drivers_run_compiled_within_the_limit`: 3 drivers with other delays on RC
  inputs, 18 edges in both solvers, same steps (time within 1e-9), compared point by point:
  2.2e-6 of the limit. Point by point, because an edge lies 1e-16 s before the next point
  and the times differ by 4e-17 s: interpolation would read the jump as error. Mutant
  delays swapped: fails.
- No `--at-times` check: gate drivers exist only in the Rust API, no netlist builds one.
- R5: 50 drivers, one core, 21 runs, median: 0.0221 s against 0.0692 s (3.1 times).
