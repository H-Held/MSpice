# 107 - Multicore autorouter in Rust (PathFinder) for KiCad boards: core

- Status: in-progress
- Difficulty: expert (negotiated-congestion routing, design rules from KiCad, parallel passes, memory per net)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/107-rust-autorouter
- Merge into: dev
- Needs: none (032 layout core done)
- Related: 108 (extensions), 035 (Mikado crossings as a quality measure), 102 (reroute after moved caps), 022 (MCP edit tools)
- Decision: none
- Version impact: Y

## Goal

Henry routed a real two-layer logic board (68 signal nets, 36 passes, no
conflict, DRC 0 errors) with his own PathFinder prototype. It shall become a
general MSpice tool that reads any KiCad board and writes tracks and vias.

## Starting point

`reference/main.rs.txt` and `reference/Cargo.toml.txt`: Henry's prototype
(about 460 lines; rayon, serde, serde_json). PathFinder with A* on a 0.1 mm
grid, 2 layers plus vias; all nets of a pass run in parallel (rayon) against
the same occupancy; cost of an occupied cell (1 + history) · (1 + present ·
occupancy); conflicts raise the history until no net overlaps. Input was a
project-specific mask export; that part is not reused.

## Requirements

- R1: New crate `mspice-route`, command `mspice route <board.kicad_pcb>
  [--out <file>] [--threads <n>] [--grid <mm>] [--nets <list>] [--max-passes <n>] [--json <file>]`.
- R2: Input directly from `.kicad_pcb`: pads, existing tracks and vias
  (kept fixed), zones as obstacles or connections, keepouts, board outline,
  net classes (width, clearance, via size) and `.kicad_dru` rules for
  clearance and width.
- R3: Any number of copper layers; per layer `route`, `blocked` (plane layer)
  from config `[route.layers]`.
- R4: Output: new board file `<board>-routed.kicad_pcb` (default) with tracks
  and vias, original unchanged; or `--out <file>`. Paths smoothed to 45°
  with branch points fixed.
- R5: Progress on stderr per pass (`route: pass <k>: <n> conflicts, <m> nets open`)
  and `--progress=json` lines; state saved after each pass to
  `<out>.route-state` so `--resume` continues; Ctrl+C saves the state.
- R6: Acceptance: three reference boards in the tests (small 2-layer, dense
  2-layer, 4-layer with 2 plane layers) route completely; `kicad-cli pcb drc`
  on the result gives 0 errors and 0 unconnected items.
- R7: Result independent of `--threads` (same routes for 1 and 8 threads,
  deterministic order of commits per pass).
- R8: Memory: grid storage per net as bitsets or shared occupancy, not three
  byte masks per net; the dense test board uses less than 1 GiB.

## Edge cases and errors

- Net impossible to route (pad enclosed by keepout): result lists it, exit 3, `route: <n> nets unrouted: <list>`; tracks of routed nets still written.
- Board file unreadable: exit 1, `error E1360: cannot read board '<file>': <reason>`.
- `--grid` ≤ 0 or > 1 mm: exit 2, `error E1361: --grid must be > 0 and ≤ 1 mm`.
- `--resume` with a state of another board: exit 1, `error E1362: route state belongs to another board (hash mismatch)`.
- `--out` equals the input path: exit 2, `error E1363: --out must differ from the input board`, input unchanged.

## Affected areas

- New `crates/mspice-route`; `crates/mspice-cli`; `docs/api/route.md`; THIRD_PARTY.md (rayon if new); `CHANGELOG.md`.

## Out of scope

- Differential pairs, length matching, priorities, stitching and fan-out (108).
- Placement.

## Decisions and assumptions

- 2026-12-11: Henry wants to keep using his prototype; it goes into MSpice as crate `mspice-route` (assumed location; layout code already lives in MSpice).
- 2026-12-11: The original board is never overwritten; output is a new file (Henry's rule on original data).
- 2026-12-11: E1360 to E1369 reserved (assumed).
