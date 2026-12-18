# 207 - `.step` in an include next to one in the netlist; silent run failures

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 203 (2026-12-18)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/207-step-include-and-silent-failures
- Merge into: dev
- Needs: none
- Related: 062, 063, 203
- Decision: none
- Version impact: Z

## Goal

Found by cleanup 203 (C3, C4). `step_sweep` reads `.step` lines of include files too: with a
`.step` in the netlist file and one in an include, the include line becomes a sweep dimension
and every step fails at import with the include error (docs/api/step.md: refused with one
error). In `step_cmd.rs` a failed CSV write of a run (`table_file::write`) marks the run
failed without a message, and a run without a result counts as a passing run without rows
(unreachable today).

## Requirements

- R1: A `.step` line in an include file is refused before any run: `<file>:<line>: error E1053: .step: only in the netlist file, not in an include`, exit 1, nothing run, also when the netlist file has its own `.step`.
- R2: A failed CSV write of a run gives `lohuwika: error: step <i>: cannot write its rows` (text assumed) on stderr.
- R3: A run without a result is a failed run (`report::RUN`), never a passing one.

## Edge cases and errors

- Include without `.step`: unchanged.

## Affected areas

- `crates/lohuwika-spice/src/netlist/step.rs`, `crates/lohuwika-cli/src/step_cmd.rs`, `docs/api/step.md` (error text).

## Out of scope

- Other changes of the cleanup 203.

## Decisions and assumptions

- 2026-12-18: found by cleanup 203; details and reproduction in `tickets/archive/203-cleanup/SUMMARY.md`.
