# 131 - Ferrite bead: libcheck accepts 0 Hz in `z_vs_frequency`, the engine rejects it

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/131-bead-zero-frequency
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

`crates/mspice-libformat/src/part/inductor.rs` accepts a first point
`["0 Hz", "5 Ohm"]` in `z_vs_frequency`; `mspice_core::magnetics::FerriteBead::new`
rejects it (`bead tables need positive values`), and the log-log
interpolation needs `f > 0`. Found by cleanup 116 (review of MSpice#109).

## Requirements

- R1: libcheck reports a frequency `<= 0` in `z_vs_frequency` (code from
  the inductor range or the existing range code; message names the entry).
- R2: Every part that passes libcheck builds a `FerriteBead`.

## Edge cases and errors

- Positive: the library beads still pass.
- Negative: fixture `library/tests/invalid/` with `0 Hz`: exact code and
  message.

## Affected areas

- `crates/mspice-libformat/src/part/inductor.rs`, `library/tests/invalid/`, error docs.

## Out of scope

- Other behaviour of library parts, `FerriteBead`.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
