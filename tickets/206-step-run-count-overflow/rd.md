# 206 - `.step`: run count overflows, wrong count for dec/oct

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 203 (2026-12-18)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/206-step-run-count-overflow
- Merge into: dev
- Needs: none
- Related: 062, 203
- Decision: none
- Version impact: Z

## Goal

Found by cleanup 203 (C1, C2). `step_sweep` multiplies the counts of the `.step` lines with
`u128::product`, which wraps: three lines of 2^53 values give 0 runs, nothing runs, exit 0.
`.step param R 1 1e31 1` gives E1053 `too many values` instead of E1050. For `dec`/`oct` the
E1050 text names 10001 runs (where the value list stops), not the real count
(`.step dec param R 1 1e6 3000`: 18001).

## Requirements

- R1: Any number of runs above 10000 gives E1050 with the real count, or `more than 10^30` when it does not fit, exit 1, nothing run.
- R2: `dec`/`oct` count without building the values: `.step dec param R 1 1e6 3000` names 18001.

## Edge cases and errors

- Count exactly 10000: runs (as today).

## Affected areas

- `crates/lohuwika-spice/src/netlist/step.rs`.

## Out of scope

- Other changes of the cleanup 203.

## Decisions and assumptions

- 2026-12-18: found by cleanup 203; details and reproduction in `tickets/archive/203-cleanup/SUMMARY.md`.
