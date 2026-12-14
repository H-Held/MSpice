# 119 - Summary

## Cause (R1)

- `--fixed-step` never sees a jump of a behavioural source (`B` with a
  comparison or a `time` step, e.g. the PWM sources `Bg1`/`Bg2` of
  `e02_offen_24v.cir`): no breakpoint, no restart. The trapezoid rule steps
  across the jump into the output LC (20 nH bolt, 5 pF stray: 500 MHz, period
  2 ns, decay time 8.8 ns) with 10 ns steps. The LC is not resolved; the
  trapezoid rule maps it to an almost undamped oscillation at the Nyquist
  rate: the current changes sign every step for microseconds. A current
  mirror (sourcing current only, as IPROPI) rectifies it.
- Reduced netlists (own models, no vendor data) in `reduced/` and
  `crates/lohuwika-cli/tests/data/cli/small_current_*.cir`; reference: analytic
  series-RLC response (`b_jump`, `switch`) and an RK4 run with 0.1 ps steps
  (`ramp`):

| Netlist | Value | Reference | ngspice 47 | before | after |
|---|---|---|---|---|---|
| b_jump | i+ avg | 86.09 uA | 72.3 uA | 1336 uA | 86.06 uA |
| b_jump | iout_rms | 5.029 mA | 1.56 mA | 2.92 mA | 5.026 mA |
| b_jump | iout_max | 0.3591 A | 0.0238 A | 0.0238 A | 0.3591 A |
| ramp (20 ns edges) | i+ avg | 7.23 uA | 13.0 uA | 89.9 uA | 7.20 uA |
| ramp | iout_rms | 0.2625 mA | 0.321 mA | 0.332 mA | 0.2624 mA |
| switch | iout_rms | 4.922 mA | - | 7.31 mA | 7.31 mA (open decision) |

- Gear (BDF2) damps the same ringing numerically: too small (ticket table,
  0.002 mV). ngspice is no reference for ideal edges: it steps across the
  jump (peak 24 mA instead of 0.36 A) and then damps the ringing by its step
  control.

## Fix

- `transient.rs`, fixed-step branch: after a step, `behaviour_jump` checks
  every `B` source: value at the step middle (controls interpolated, time at
  the middle) equal to one end within 1 % of the change, change above
  `1e-6 + 1e-3 * max(|f0|, |f1|)`. Then the step is discarded and redone
  with the adaptive step control (step doubling, `abstol`/`reltol`) until a
  full `max_step` meets the error tolerance again (`settling`); then fixed
  steps resume. While settling, a step with a B-source jump is halved until
  the jump is placed to `1e-9 * max_step` (the local error does not see a
  jump of a node without charge; without this the edges of LoHuWiKa#117 came
  one `max_step` late). A kink (corner of a 20 ns ramp) counts as a jump too.
- Large signals: `out_avg` 12 V in all cases (before 11.9976 V in `b_jump`,
  0.02 %).

## Not checked

- C1, C2 against the board values: `repro/modelle/ultraschall.lib` (DRV8874
  model) is not in the repository and not available; Dennis asks Henry for
  it. If the model switches its outputs with `S` elements or gate drivers,
  only the B-source part is settled (see open decision 2).
- R2 reference: ngspice values are questionable for ideal edges (above):
  open decision 1.

## Tests

- New `lohuwika-cli/tests/fixed_step_small_currents.rs` (3, `speed_medium`:
  5 s together under load): b_jump and ramp within 2 % of the reference in
  fixed and adaptive mode; switch: adaptive within 2 %, large signal in both.
- LoHuWiKa#117 tests (`fixed_step_ramp.rs`) pass unchanged.
- Golden test 73/73 unchanged; no existing test changed.

## Full run

- Stacked on 117 and 118, `origin/dev` `d6a9a10` merged in: 1220 passed,
  0 failed, 8 ignored; `cargo fmt --check` ok; clippy (Rust 1.100, Docker) ok.

## Decisions

- 2026-12-11: cause found with own reduced netlists instead of the board
  model (missing); reference analytic instead of ngspice (decision file 1).
- 2026-12-11: fix by local adaptive settling, not by a backward-Euler
  restart: a BE step after the jump damped the ringing too much (i+ avg
  43 uA, rms 0.44 mA against 86 uA and 5.03 mA).
- 2026-12-11: settling only after B-source jumps. After switch events it
  changed the sample count of 4 golden cases: asked Henry
  (`decisions/closed/2026-12-11-119-switch-settling.md`).
- 2026-12-11: adaptive mode unchanged (out of scope).

## Open decisions

- `decisions/closed/2026-12-11-119-small-current-reference.md`
- `decisions/closed/2026-12-11-119-switch-settling.md`
