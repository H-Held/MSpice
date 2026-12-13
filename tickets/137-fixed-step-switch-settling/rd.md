# 137 - `--fixed-step`: settle after switch events too

- Status: in-progress
- Difficulty: medium (transient step control, golden sample counts)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/137-fixed-step-switch-settling
- Merge into: dev
- Needs: none
- Related: 119, 117
- Decision: `decisions/closed/2026-12-11-119-switch-settling.md`, `decisions/closed/2026-12-13-137-gate-driver-golden-values.md`
- Version impact: Z

## Goal

119 settles `--fixed-step` after B-source jumps only. Jumps made by a switch
(`S`, gate driver) still let an unresolved LC ring at the step rate; a current
sense rectifies it (`small_current_switch.cir`: 7.31 mA instead of analytic
4.922 mA). Henry chose option A: settle after switch events too.

## Requirements

- R1: after a switch event (`S` element or gate driver changes state)
  `--fixed-step` redoes the step with the adaptive step control until a full
  `max_step` meets the error tolerance again, the same way as after a B-source
  jump (119).
- R2: `small_current_switch.cir` with `--fixed-step`: `iout_rms` within 2 % of
  the analytic 4.922 mA.
- R3: golden cases `models_switch`, `models_gate_driver_load`,
  `models_gate_driver_gate`, `models_switch_timing_fixed` get the new sample
  counts (Test-Change rows in `SUMMARY.md`, old and new count). Values must
  match the old ones within their existing tolerances.
- R4: every other golden case and the 117/119 tests pass unchanged.
- R5: `docs/api/transient.md` describes switch settling; the "not settled
  yet" note goes.

## Edge cases and errors

- Many switch events in a row (PWM): settling ends at every event; run time
  of `models_switch_timing_fixed` stays within 2x of before (measure, record).
- Switch event without a reactive node behind it: settling ends after one
  step, no extra samples beyond the event step.

## Affected areas

- `crates/mspice-core/src/transient.rs` (fixed-step branch).
- `crates/mspice-cli/tests/fixed_step_small_currents.rs`: switch case in
  fixed mode.
- Golden data of the 4 cases.
- `docs/api/transient.md`.

## Out of scope

- Adaptive mode.
- Golden values (only sample counts may change).

## Decisions and assumptions

- 2026-12-13: option A including new golden sample counts, Henry (mail to
  Dennis).
