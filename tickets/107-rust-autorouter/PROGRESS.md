# 107 - Progress

Updated: 2026-12-11 13:30 UTC

## State

Step 1 of 8 running: crate `mspice-route` skeleton, reference boards.

## Plan (steps)

| # | Step | State |
|---|---|---|
| 1 | Crate `crates/mspice-route`, reference boards (`tests/fixtures/make_boards.py`, KiCad 10 `pcbnew`) | running |
| 2 | Model: board reader, rules (`.kicad_pro` classes, `.kicad_dru`), config `[route.layers]` | running |
| 3 | Grid, static owner maps, margins | running |
| 4 | PathFinder: A*, batches, threads, history, conflicts | running |
| 5 | Smoothing 45°, output writer, own clearance check | running |
| 6 | State file, `--resume`, Ctrl+C, progress lines | open |
| 7 | CLI `mspice route`, errors E1360 to E1369, `docs/api/route.md` | open |
| 8 | Acceptance: 3 boards route, `kicad-cli pcb drc` 0/0, determinism, memory; SUMMARY, merge | open |

## Next step

Build, first route of `small.kicad_pcb`, DRC with `kicad-cli`.

## Decisions and assumptions

- 2026-12-11: Henry's prototype (`reference/`, Henry's own code, given in the ticket for
  this use) is the base of the algorithm: cost `(1 + history) * (1 + present * occupancy)`,
  history step 0.6 plus spread, present factor 0.5 * 1.3 per pass up to 30, every 4th pass
  all nets. Code rewritten; input format of the prototype not reused (ticket).
- 2026-12-11: no rayon. `std::thread::scope` with fixed batches of 16 nets is enough and
  keeps the result independent of `--threads` (R7: prototype batch was `2 * threads`).
- 2026-12-11: shared occupancy per probe (track width + clearance, via size + clearance) as
  `u16` counts, no masks per net (R8).
- 2026-12-11: clearance margin `g^2 / (4 h) + 2 um` makes grid routes DRC-safe between
  cell centres (proof in `grid.rs`).
- 2026-12-11: copper zones on routing layers are ignored (KiCad refills them); zones on
  `blocked` layers are via targets of their net; rule areas are obstacles.
- 2026-12-11: reference boards made by own script with KiCad's Python API (like
  mspice-layout fixtures), no user data.

## Rejected approaches

- rayon with batch = `2 * threads` (prototype): result depends on thread count.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

- CI has no `kicad-cli`: KiCad DRC tests need it; plan: own geometric check runs in CI,
  KiCad DRC tests `#[ignore]` with reason, run locally, results in SUMMARY.
