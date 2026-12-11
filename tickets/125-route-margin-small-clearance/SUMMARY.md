# 125 - Summary

- Result: done. R1, R2.
- Merged into: `dev` (by the main session), after 126 (branch stacked on
  `ticket/126-route-extreme-input`).
- Version impact: Z

## Changes

- `grid.rs` `margin`: `max(g^2 / (4 max(h, g)), sqrt(h^2 + g^2 / 2) - h)`
  plus 2 um. Module docs name both bounds.
- New fixture `corner.kicad_pcb` + `.kicad_pro` (`make_boards.py corner`,
  KiCad 10.0.8): 0.15 mm track (`min_track_width` 0.15), straight diagonal
  from J1 (5, 5) to J2 (15, 15); keepout corner 0.074 mm from the track,
  opposite the middle of the grid step (10, 10) to (10.1, 10.1).

## Tests

- Unit `margin_covers_the_middle_of_a_diagonal_step_for_small_distances`:
  h = 0.01 g to 2 g in steps of 0.01 g, g = 0.05, 0.1, 0.25 mm; middle of
  the diagonal step keeps h; ticket example 0.028078 mm. Fails on the old
  formula for h < 0.875 g.
- Unit `margin_is_unchanged_from_0_875_grid`.
- `route.rs` `keepout_corner_next_to_a_thin_track_routes_without_violation`:
  exit 0, own DRC clean, all tracks 0.15 mm. On `dev` the board gives exit 3,
  X unrouted, `clearance check failed`.
- `small`, `dense`, `four` (`--threads 1`): board and log byte-identical to
  `dev`.

- Full run (`cargo test --workspace --release --locked --no-fail-fast`,
  Linux, with 126 and `origin/dev` merged): 1187 passed, 1 failed, 8
  ignored. The failure was `examples_run` (buck example over its 10 s limit
  at load average 80, not route code); rerun alone: 9 passed. fmt ok; clippy
  Rust 1.100 (Docker) ok. Not verified: Windows and macOS (CI).

## Measurement (R1)

| Board | `dev` | root (this ticket) |
|---|---|---|
| `small`, `dense`, `four` | complete | byte-identical (no h < 0.875 g there) |
| `corner` | X unrouted (`clearance check failed`) | routed, 3 tracks, 12.928 mm, DRC clean |

## Decisions

- Root `sqrt(h^2 + g^2 / 2) - h` below 0.875 g instead of `g^2 / (4 h)`.
  Reason: the root is the smallest margin that meets the bound, so it blocks
  the fewest cells (`g^2 / (4 h)` grows to 25 g at h = 0.01 g); no fixture
  differs between both, so no extra build to measure `g^2 / (4 h)`.
- Old term kept from 0.875 g up (not the root everywhere). Reason: routes
  there stay byte-identical; the root alone would change every board.
  At exactly 0.875 g the root is 1 ulp larger and taken.
- No limit loosened: the margin only grows where it was too small.
