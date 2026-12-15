# 150 - Op-amp: limited state, fast recovery after overdrive

- Status: blocked
- Difficulty: hard (format change, validator, engine; the clamp must converge)
- Task: LIB-01
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/150-opamp-state-limit
- Merge into: dev
- Needs: 010
- Related: none
- Decision: [op-amp model](../../decisions/closed/2026-12-15-010-opamp-limit-before-pole.md), option B
- Version impact: Y

## Goal

`generic_opamp` filters first and limits in the output stage. In saturation the
filter state runs far past the rails, so the output stays at the rail long after
the overdrive ends (gain 10, +-15 V, 100 us at 2 V, back to 1 V: 188 us). A real amplifier recovers in microseconds. Signals get
optional limits for their state, the op-amp uses them.

## Requirements

- R1: `[[model.signals]]` takes optional `min` and `max` (value expressions or
  expressions of the supply nodes) together with `tau`. The state stays inside
  them and leaves the limit as soon as its input points inward. (names assumed)
- R2: Without the new keys every part gives byte-identical results.
- R3: `generic_opamp` uses the limits. Closed-loop gain and phase of test
  `closed_loop_gain_10` stay inside their tolerances.
- R4: New reference test: recovery time after overdrive, expected value from a
  calculation.
- R5: SPEC sections 9, 16 and the format changelog, validator and
  `docs/api/library.md` describe the keys.

## Edge cases and errors

- `min` or `max` without `tau`: validator error. Code: next free one (assumed).
- `min` above `max`: validator error for constants, simulation error else.
- Operating point in the limit: converges, state at the limit.

## Affected areas

- `crates/lohuwika-libformat/src/part/`, `crates/lohuwika-spice/src/parts/`,
  `library/SPEC.md`, `library/parts/generic_opamp.toml`.

## Out of scope

- Slew-rate limit, output current limit.

## Decisions and assumptions

- 2026-12-15: own ticket, Henry ("B can be a separate ticket later").
- 2026-12-15: additive format change (assumed).
