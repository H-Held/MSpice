# 051 - Probed behavioural current source without function keeps current columns aligned

- Status: in-progress
- Difficulty: easy (one guard, test)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 048)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/051-probed-bi-without-function
- Merge into: dev
- Needs: none
- Related: 048 (finding F16)
- Decision: none
- Version impact: Z

## Goal

`record` in `transient.rs` pushes no current for a probed `Bi` whose function
`fn_` is `None`, while `Result::currents` lists it. `Sample::amps` would then
be shorter than `currents` and later columns shift. Today the builders always
set `fn_`, so it is not reachable from the public API; the invariant is only
implicit.

## Requirements

- R1: For every sample, `amps.len() == currents.len()`, for every device mix.
- R2: A probed `Bi` without function reports 0 A (same as its stamp, which
  uses a zero function).
- R3: Results of all existing circuits unchanged (golden, bench checksums).

## Edge cases and errors

- If R2 cannot be reached through the public API: enforce the invariant
  instead (for example `fn_` not optional for `Bi`/`Bv`) and test that the
  builders always set it.

## Affected areas

- `crates/mspice-core/src/sim/circuit/transient.rs` (`record`), maybe
  `device.rs`.

## Out of scope

- Other probe kinds.

## Decisions and assumptions

- 2026-12-08: 0 A matches the stamp fallback (assumed).
