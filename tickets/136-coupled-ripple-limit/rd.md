# 136 - C5 limit of the coupled-inductor ripple: 0.625 +-10 %

- Status: in-progress
- Difficulty: easy (one test band, docs)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/136-coupled-ripple-limit
- Merge into: dev
- Needs: none
- Related: 109
- Decision: `decisions/closed/2026-12-11-109-coupled-ripple-ratio.md`
- Version impact: none

## Goal

Henry's answer (option C): the C5 band of 109 matches the physics at equal
self-inductance. The test no longer passes only at its edge.

## Requirements

- R1: `c5_inverse_coupling_lowers_the_phase_ripple` checks the ratio
  coupled/single against 0.625 +-10 % (0.5625 to 0.6875) instead of 0.5 +-25 %.
- R2: the formula check 0.625 +-2 % (option A) stays.
- R3: `docs/parts/inductors.md` names the new band and the closed decision.

## Edge cases and errors

- Ratio outside 0.5625 to 0.6875: test fails with the ratio in the message.

## Affected areas

- `crates/mspice-core/tests/inductor_types.rs`: C5 band.
- `docs/parts/inductors.md`: "Coupled inductor".

## Out of scope

- Coupled-inductor model and other 109 checks: unchanged.

## Decisions and assumptions

- 2026-12-13: band 0.625 +-10 %, Henry (mail to Dennis).
