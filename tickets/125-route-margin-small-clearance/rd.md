# 125 - Route: grid margin too small when the required distance is below 0.875 grid

- Status: in-progress
- Difficulty: medium
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/125-route-margin-small-clearance
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

`grid::margin(g, h)` returns `g^2 / (4 max(h, g)) + 2 um`. The proof in the
module docs needs `g^2 / (4 h)`: the middle of a diagonal step keeps `h` only
if `2 h m + m^2 >= g^2 / 2`. With `max(h, g)` this fails for `h < 0.875 g`.
Example: grid 0.1 mm, track 0.15 mm next to a keepout, `h = 0.075 mm`:
margin 0.027 mm, needed 0.0281 mm; a diagonal step comes about 1 um into the
keepout. `check::violations` (tolerance 1e-6 mm) can then drop the net with
`clearance check failed`. The unit test of `margin` covers only `h >= g`.
Found by cleanup 116 (review of MSpice#107).

## Requirements

- R1: The margin satisfies the bound of the module docs for every `h > 0`
  (for example `g^2 / (4 h)`, or the exact root of `2 h m + m^2 = g^2 / 2`,
  whichever routes better; decide by measurement on the fixtures).
- R2: Fixture boards `small`, `four`, `dense` still route completely.

## Edge cases and errors

- Positive: board with a 0.15 mm track along a keepout at grid 0.1 mm: no
  violation, net routed.
- Negative: unit test: for `h` in 0.01 g .. 2 g the mid-step distance of a
  diagonal step at distance `h + margin` is at least `h` (fails on the old
  formula for `h < 0.875 g`).

## Affected areas

- `crates/mspice-route/src/grid.rs`, its tests, a new fixture.

## Out of scope

- Other behaviour of `mspice route` with fine clearances.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
