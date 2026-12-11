# 130 - Report: `--checks ""` says `all excluded`

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/130-report-empty-checks
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

`mspice report div.cir --pdf r.pdf --checks ""` (also `--checks ","`) gives
`error E1306: report selects no check (all excluded)` although nothing was
excluded (seen 2026-12-11): an empty list becomes `include = Some([])`.
Found by cleanup 116 (review of MSpice#096).

## Requirements

- R1: An empty `--checks` value is a usage error (exit 2) with its own text,
  or selects nothing with a text that says so; decide and document in
  `docs/api/report.md`.

## Edge cases and errors

- Positive: `--checks vout` still selects `vout`.
- Negative: `--checks ""` and `--checks ","`: exact new message and exit code.

## Affected areas

- `crates/mspice-cli/src/pdf_report/mod.rs`, `select.rs`, `docs/api/report.md`, `crates/mspice-cli/tests/pdf_report.rs`.

## Out of scope

- Other behaviour of `mspice report`.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
