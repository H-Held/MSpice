# 117 - `--fixed-step`: a PULSE/PWL ramp into a B source with a threshold aborts

- Status: in-progress
- Difficulty: medium (one loop in `transient.rs`, cause known, accuracy must stay)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/117-fixed-step-ramp-threshold
- Merge into: dev
- Needs: none
- Related: 118, 119 (same file `transient.rs`, merge early)
- Decision: none
- Version impact: Z

## Goal

With `--fixed-step`, a voltage source with a ramp (`pulse`, `pwl`) that
drives a behavioural source with a threshold (`(v(a)>1.5) ? 1 : 0`) stops
the run with `simulation failed: source-ramp interpolation tolerance not
reached`, even for a 20 ns edge. The adaptive mode runs the same netlist.
Users had to rewrite every stimulus as a B source of `time`.

Cause (read on `dev` `8bc87d7`, `crates/mspice-core/src/sim/circuit/transient.rs`
around line 1340 to 1390): on a source ramp, the step is accepted only if the
half-step solution of every node is close to the linear interpolation of the
two ends. A node behind a threshold jumps inside the step, so the error stays
above 1 for every `dt`, `dt` shrinks down to `max_step * 1e-9`, then the run
fails.

Repro (in this folder): `repro/r1_ramp_threshold.cir` fails with
`--fixed-step`, runs adaptive (`gmax = 1`). `repro/r1b_time_source.cir`
(same edge as B source of `time`) runs in both modes.

## Requirements

- R1: `mspice run --fixed-step repro/r1_ramp_threshold.cir` exits 0 and
  gives `gmax = 1`; the edge of `g` lies within one `max_step` of the
  threshold crossing time of `a` (1.00909 us).
- R2: The check of the ramp interpolation ignores nodes whose jump inside
  the step comes from a switching element (B source with a comparison,
  switch, gate driver), or locates the crossing like `switch_crossing` does.
  Linear and smooth nonlinear nodes keep the current tolerance.
- R3: A ramp that really cannot be resolved still fails with the same text
  (no silent wrong result).

## Edge cases and errors

- Threshold crossed exactly at a step end: one edge, not two.
- Several thresholds inside one step: every crossing is hit in time order.

## Affected areas

- `crates/mspice-core/src/sim/circuit/transient.rs` (fixed-step ramp loop),
  its tests; a new regression netlist under the existing test data.

## Out of scope

- Adaptive mode; step count limit (118); small-current accuracy (119).

## Decisions and assumptions

- 2026-12-11: found in the simulation of the ultrasonic board
  (DRV8874 model), reproduced with the minimal netlist in `repro/` on `dev`
  `8bc87d7` (Linux container).
