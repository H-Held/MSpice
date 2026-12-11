# 126 - Route: hang or panic on extreme input instead of an error

- Status: in-progress
- Difficulty: medium
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/126-route-extreme-input
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

Found by cleanup 116 (review of MSpice#107):

- `--grid 1e-300` on `tests/fixtures/small.kicad_pcb` runs for more than 60 s
  without output (seen 2026-12-11); `--grid 1e-9` gives E1369 as expected.
  `Grid::new` casts `ceil(..)` to `usize` (saturates) and adds 2, so the cell
  count overflows before the E1369 check (`lib.rs`).
- A blind or buried via whose layers are no copper layers gets layer mask 0
  (`model.rs`, `trailing_zeros` = 64): `63 - leading_zeros` underflows (debug
  panic, release about 4e9 loop steps).
- `router.rs`: `h.join().unwrap_or_default()` hides a worker panic: the nets
  of that worker count as routed (exit 0, no copper).

## Requirements

- R1: The cell count is computed without overflow (f64 or checked); too
  many cells is E1369 with the existing text.
- R2: A via with layers that are not copper layers is an input error (E1367
  or the code the board errors use) naming the via position, or is skipped
  with a notice; no panic.
- R3: A worker panic stops the run with an error, never exit 0.

## Edge cases and errors

- Positive: `--grid 1e-300` and `--grid 1e-12` give E1369 within 1 s.
- Negative: board with `(via blind (at 1 1) (layers "X.Cu" "Y.Cu"))`: no
  panic, exact error or notice text.
- Negative: worker panic (test hook) gives a non-zero exit.

## Affected areas

- `crates/mspice-route/src/grid.rs`, `lib.rs`, `model.rs`, `router.rs`, tests.

## Out of scope

- Other behaviour of `mspice route`.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
