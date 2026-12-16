# 158 - Co-simulation: dead time when polarity or pin order of a PWM changes

- Status: in-progress
- Difficulty: medium (levels instead of roles)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#155
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/158-cosim-pwm-polarity-and-swap
- Merge into: dev
- Needs: none
- Related: 149, 155
- Decision: none
- Version impact: Z

## Goal

Two gaps of 149, seen on `09cccba` (period 100 us, dead time 5 us, pins LED, TX):

1. New with 149. 0 % with polarity `high`, then 100 % with polarity `low`: the levels
   stay the same (LED 0, TX 1), but LED gets a pulse of 5 us while TX stays high.
2. `pin` and `pin_n` swapped in the new message: no dead time, although
   `docs/api/cosim.md` promises it for "the same two pins".

## Requirements

- R1: A pin whose level does not change at the new message has no extra edge.
- R2: Pins swapped: a pin that turns on waits until `dead_ps` after the other one
  turned off, as without the swap.
- R3: Polarity changes: levels of the new message at once, no wait. The old and the new
  active level differ, so "turned off" is not defined.
- R4: Same polarity and pin order: unchanged.

## Edge cases and errors

- First `pwm` of a pair, other output in between: as in 149.

## Affected areas

- `crates/lohuwika-cosim/src/pins.rs`, `run.rs` (`apply_output`), `docs/api/cosim.md`.

## Out of scope

- Protocol draft.

## Decisions and assumptions

- 2026-12-16: found by the review in 155, proven by runs.
- 2026-12-16: R3: real timers change the polarity only while stopped (assumed).
