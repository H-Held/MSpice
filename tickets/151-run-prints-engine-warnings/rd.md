# 151 - `lohuwika run` prints the warnings of the engine

- Status: blocked
- Difficulty: easy (one output, several commands)
- Task: none
- Requested by: Henry (2026-12-15, decision 143)
- Locked by: none
- Base: dev
- Branch: ticket/151-run-prints-engine-warnings
- Merge into: dev
- Needs: 010 on `dev` (same place in `lohuwika-cli/src/lib.rs`)
- Related: 143 (finding K4)
- Decision: decisions/closed/2026-12-15-143-run-prints-engine-warnings.md (closed: A)
- Version impact: Y

## Goal

The engine sets `SimResult::warning`, for example for a coarse fixed step or
when no operating point was found and the transient starts from 0 V. Nobody
sees it. The user must learn that a result is doubtful.

## Requirements

- R1: `lohuwika run` prints every warning of the engine once on standard error
  as `warning: <text>`. Exit code and CSV unchanged.
- R2: Same with `--cosim`.
- R3: `lohuwika test` prints it too, with the name of the test in front (assumed).
- R4: Run without a warning: standard error byte-identical to before.

## Edge cases and errors

- Simulation fails after a warning: warning first, then the error line.
- `--report json`: standard output stays one valid report. No new report field here.

## Affected areas

- `crates/lohuwika-cli/src/lib.rs`, `cosim_cmd.rs`, `test_cmd.rs`.
- `docs/api/`, `CHANGELOG.md`.

## Out of scope

- `SimResult::notices` and the step log.
- Texts and conditions of the warnings. If an existing example or test netlist
  gets a warning now, report it, do not silence it.

## Decisions and assumptions

- 2026-12-15: Henry: A, `warning: <text>` on standard error, exit code unchanged.
