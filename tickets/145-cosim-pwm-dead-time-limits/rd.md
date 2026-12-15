# 145 - Co-simulation: PWM with dead time at 0 % and 100 % duty

- Status: in-progress
- Difficulty: easy (one function, tests)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#143
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/145-cosim-pwm-dead-time-limits
- Merge into: dev
- Needs: none
- Related: 057, 143
- Decision: none
- Version impact: Z

## Goal

DRAFT 9.6: `high_ps` 0 gives a constant inactive level, `high_ps` =
`period_ps` a constant active level. With `dead_ps` > 0 the engine does not
do that. Seen 2026-12-15 on `8c6a38c` (period 100 us, dead 10 us, `pin_n`
set): `high_ps` = `period_ps` switches `pin` off for 10 us in every period;
`high_ps` = 0 switches `pin_n` off for 10 us in every period.

## Requirements

- R1: `high_ps` = `period_ps`: `pin` constant active, `pin_n` constant inactive, for every valid `dead_ps`.
- R2: `high_ps` = 0: `pin` constant inactive, `pin_n` constant active, for every valid `dead_ps`.
- R3: 0 < `high_ps` < `period_ps`: segments unchanged.

## Edge cases and errors

- `polarity` `low`: same with swapped levels.
- `high_ps` <= `dead_ps` (not 0): `pin` stays inactive, as before.

## Affected areas

- `crates/lohuwika-cosim/src/pins.rs` `pwm_segments`.

## Out of scope

- Place of the dead time (both turn-on edges), protocol text.
- Dead time at the change from one `pwm` message to the next.

## Decisions and assumptions

- 2026-12-15: DRAFT 9.6 also holds for `pin_n` (assumed: complement without edges needs no dead time).
