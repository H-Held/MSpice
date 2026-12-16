# 159 - `lohuwika robust` prints the warnings of the engine

- Status: in-progress
- Difficulty: easy (one output)
- Task: none
- Requested by: cleanup LoHuWiKa#155
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/159-robust-prints-engine-warnings
- Merge into: dev
- Needs: none
- Related: 151, 155
- Decision: none
- Version impact: Y

## Goal

`lohuwika run` and `lohuwika test` print engine warnings since 151, `lohuwika robust`
drops them. A fault run that starts from 0 V because no operating point was found
looks like a normal result.

## Requirements

- R1: `lohuwika robust` prints each engine warning once on standard error as
  `<run>: warning: <text>`, `<run>` is the name of the fault as in the table, or
  `base`.
- R2: Report, table and exit code unchanged.
- R3: No warning: standard error byte-identical to before.

## Edge cases and errors

- Same warning in several runs: one line per run.
- A run that fails after a warning: warning still printed.

## Affected areas

- `crates/lohuwika-cli/src/robust_cmd.rs`, `docs/api/robust.md`, `CHANGELOG.md`.

## Out of scope

- Report fields.

## Decisions and assumptions

- 2026-12-16: from 151 (open point) and 155. Same form as Henry's decision for `run`
  (assumed).
