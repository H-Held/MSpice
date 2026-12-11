# 094 - Cleanup after 020, 059, 061, 076, 073

- Status: in-progress
- Difficulty: medium (review and refactor of 5 tickets, behaviour must stay the same)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket")
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/094-cleanup
- Merge into: dev
- Needs: none
- Related: 020, 059, 061, 076, 073
- Decision: none
- Version impact: none

## Goal

Keep code and tests easy to read and change. Review the last 5 tickets, then
refactor and clean up. Users see no difference.

## Requirements

- R1: Review done. `PROGRESS.md`, later `SUMMARY.md`, lists every finding with
  file, kind and result (`fixed`, `new ticket NNN`, `kept, reason`). Kinds:
  bug, duplication, dead code, naming, unclear structure, missing test,
  duplicate test, other.
- R2: Only listed findings are refactored. Behaviour unchanged: all tests pass,
  same results, same error codes and messages.
- R3: Bugs found are not fixed here. Each gets its own ticket with positive and
  negative tests.
- R4: Every merged or removed test is a recorded test change, with the test that
  still covers it. No other test change.
- R5: Files in `Affected areas` of locked tickets stay untouched. `SUMMARY.md`
  lists them for the next cleanup.

## Edge cases and errors

- No findings: allowed. `SUMMARY.md` says "no findings". Merge without code
  change.
- Refactor needs a public API, CLI, error text or file format change: do not do
  it. New ticket.
- Fork (eda): finding in upstream code: do not change it. Note it only.

## Affected areas

- Code and tests of the tickets under `Related`, and code they call.

## Out of scope

- New features, behaviour changes, bug fixes.
- Public API, CLI, error codes, error messages, file formats.
- Expected test values, tolerances, golden data.
- Dependencies, protected files.
- Fork (eda): upstream code, anything not listed in `PATCHES.md`.

## Decisions and assumptions

- 2026-12-03: cleanup every 5 merged tickets, ordered by Henry.
- 2026-12-11: created after the merge of 073 (5 merged since cleanup 092).
  Focus: version API (`version.rs`, `--version --json`), example checks
  (`tests/examples.rs`), operating point (`transient.rs` setup and
  `find_operating_point`, `op_cmd.rs`, `.op` import), docs command test
  (`tests/docs_commands.rs`), site test (`tests/site.rs`) and
  `scripts/site_images.py`.
