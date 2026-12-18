# 205 - Compiled solver: shorter operating point step only after a Newton failure

- Status: in-progress
- Difficulty: medium
- Task: none
- Requested by: cleanup 203 (2026-12-18)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/205-op-retry-only-after-newton
- Merge into: dev
- Needs: none
- Related: 163, 203
- Decision: none
- Version impact: Z

## Goal

Found by cleanup 203 (B1). In `compiled/run.rs` `continuation` shortens the operating point
step after any failed `step()`: also after a singular matrix (`solution_holds`) or a failed
source check (`accept`). The general solver retries only after a Newton failure and stops
the continuation in the other cases. The compiled solver can then find an operating point
the general solver does not have (other first sample, no `NO_OPERATING_POINT` warning).

## Requirements

- R1: `step()` of the compiled solver tells why it failed (Newton, singular, source check).
- R2: `continuation` shortens the step only after a Newton failure, as the general solver (transient.rs `continuation`).
- R3: Same operating point, warnings and samples as the general solver for a circuit whose step fails with a singular matrix (within the limit of 163 R3).

## Edge cases and errors

- A circuit that fails both ways in the same step: Newton first, as today.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/compiled/run.rs`.

## Out of scope

- Other changes of the cleanup 203.

## Decisions and assumptions

- 2026-12-18: found by cleanup 203; details and reproduction in `tickets/archive/203-cleanup/SUMMARY.md`.
