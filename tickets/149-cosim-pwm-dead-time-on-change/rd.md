# 149 - Co-simulation: no dead time when a running PWM changes to 0 % or 100 %

- Status: in-progress
- Difficulty: medium (needs the previous levels of both pins)
- Task: SIL-01
- Requested by: LoHuWiKa#145
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/149-cosim-pwm-dead-time-on-change
- Merge into: dev
- Needs: none
- Related: 145 (constant levels at the limits), 057
- Decision: none
- Version impact: Z

## Goal

A new `pwm` message replaces the running one at its `t`. Goes the duty to
100 % or 0 %, one pin turns off and the other turns on at the same `t`. The
levels never overlap, but the `t_edge` ramps cross: in a half bridge both
switches can conduct for a moment. Real timers insert the dead time there
too. Before 145 a wrong delay in every period hid this.

## Requirements

- R1: On a change between two `pwm` messages of one channel, a pin that turns
  on does so at least `dead_ps` after the other pin turned off.
- R2: No change of the active pin at `t`: no extra delay.
- R3: `dead_ps` = 0 and messages without `pin_n`: unchanged.

## Edge cases and errors

- First `pwm` of a channel: no pin was active, no delay.
- New message with another `dead_ps`: the new value counts (assumed).
- Change while the dead time of the old message is running: not shorter than `dead_ps`.

## Affected areas

- `crates/lohuwika-cosim/src/pins.rs`, `run.rs` (`apply_output`), `docs/api/cosim.md`.

## Out of scope

- Protocol draft. It does not define this case; a rule there is Henry's decision.

## Decisions and assumptions

- 2026-12-15: found by 145, no error reported by a user.
