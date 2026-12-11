# 129 - Interference: `telegraph` builds an unlimited point list

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/129-telegraph-size-limit
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

`crates/mspice-spice/src/import/interference.rs` `telegraph` builds the
whole PWL trace before the run, without a limit. `ton=1n toff=1n` with
`.tran ... 1` gives about 5e8 toggles, about 1e9 points (about 16 GB).
Found by cleanup 116 (review of MSpice#104).

## Requirements

- R1: More than a fixed number of toggles (for example 1e6, decide and
  document) is E1341 with a text naming the count and the limit.

## Edge cases and errors

- Positive: a telegraph with 1000 toggles imports as before.
- Negative: `ton=1n toff=1n` with `.tran 1n 1`: E1341 with exact text, no
  large allocation (the test ends within 1 s).

## Affected areas

- `crates/mspice-spice/src/import/interference.rs`, `docs/parts/interference.md`, tests in `crates/mspice-cli/tests/interference.rs`.

## Out of scope

- Other behaviour of `telegraph(...)` sources.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
