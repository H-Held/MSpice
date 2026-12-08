# 047 - EMC: high-frequency return current paths and near field in the viewer (draft)

- Status: draft
- Difficulty: expert (PEEC with partial inductances, frequency sweep, near field)
- Task: INT-04, INT-08
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/047-hf-return-current-emc
- Merge into: dev
- Needs: MSpice#046: field viewer; a ticket for INT-04 (PEEC) on `dev` (not created yet)
- Related: MSpice#036, MSpice#033 (loops)
- Decision: none
- Version impact: Y

## Goal

At DC, current takes the path of least resistance. At high frequency the
return current runs under the signal trace (least inductance). Gaps, slots and
via changes then force big loops: the main EMC risk. Show this in the viewer of
MSpice#046 per frequency, plus near field above the board (INT-08).

## Requirements (draft)

- R1: Frequency mode in the viewer: `--freq <Hz>` or list; field of J on
  copper from PEEC (INT-04).
- R2: Check against INT-04 acceptance: two return paths, at 1 kHz split by
  R, at 10 MHz at least 90 % under the trace; f → 0 equals DC of 036 within 1 %.
- R3: Near-field layer (INT-08): |H| at a height above the board, as overlay.
- R4: Hotspots: return path interruptions (slot crossing, layer change
  without stitching via near by) with position.

## Open before `ready`

- Ticket for INT-04 (PEEC) first. Grid and matrix size limits from INT-04.
- Which frequencies by default (from simulation spectrum, INT-08, or user list).

## Decisions and assumptions

- 2026-12-08: Henry: EMC view together with vector field. Henry's AI: separate ticket, because HF needs PEEC; DC field (046) comes first.
