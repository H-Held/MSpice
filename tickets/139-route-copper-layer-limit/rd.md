# 139 - Route: boards with more than 63 copper layers

- Status: in-progress
- Difficulty: easy (one limit check in the board model)
- Task: none
- Requested by: cleanup 133 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/139-route-copper-layer-limit
- Merge into: dev
- Needs: none
- Related: 126, 133
- Decision: none
- Version impact: Z

## Goal

`crates/mspice-route/src/model.rs` keeps the copper layers of an item in a
`u64` bit mask (`layer_mask`: `m |= 1 << k`; through via:
`(1u64 << b.copper.len()) - 1`). The board `layers` table is not limited.

- 65 copper layers (fixture `small.kicad_pcb` plus `In1.Cu` to `In63.Cu`):
  release build, `mspice route l65.kicad_pcb --threads 1` ends with exit 3,
  `route: 3 nets unrouted: N1, EN, GND`, no error (seen 2026-12-14). The same
  board with 63 or 64 copper layers routes completely (exit 0). The shift
  wraps in release and puts layer 64 onto layer 0.
- 64 copper layers: a through via gets the mask `(1 << 64) - 1`, in release
  `0` (no layer).
- Debug build: panic `attempt to shift left with overflow` (AGENTS.md: no
  panics on user input).

KiCad itself allows at most 32 copper layers, so such a file is damaged or
hand-made: it must be an input error, not a wrong route.

## Requirements

- R1: A board with more than 63 copper layers (or the supported limit, see
  decision) is E1360 `cannot read board '<file>': <n> copper layers; at most
  <limit> are supported` (exact text in `docs/api/route.md`), exit 1, nothing
  written. Also from `check::check_board`.
- R2: Boards up to the limit route as today (byte-identical results for the
  fixtures).

## Edge cases and errors

- Positive: 32 copper layers (KiCad maximum) read and route.
- Negative: 65 copper layers: E1360 with exact text; no output board, no state.
- Negative: exactly 64 copper layers with a through via: either supported with a
  correct mask or E1360; decide and test.

## Affected areas

- `crates/mspice-route/src/model.rs` (`build`, `layer_mask`).
- `crates/mspice-route/tests/route.rs`, `docs/api/route.md`.

## Out of scope

- More than 64 layers (wider mask).

## Decisions and assumptions

- 2026-12-14: found by cleanup 133 (finding F3). Limit 63 or 64 left to the
  builder; 63 avoids the `1 << 64` through-via case (assumed).
