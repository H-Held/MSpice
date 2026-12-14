# 046 - Current flow on the board as vector field, interactive viewer

- Status: done
- Difficulty: hard (field post-processing, streamlines, self-contained interactive HTML, AI summary)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/046-current-field-viewer
- Merge into: dev
- Needs: LoHuWiKa#036: DC current solver with per-cell potential and current density
- Related: LoHuWiKa#037 (temperature overlay in this viewer), LoHuWiKa#047 (HF mode), LoHuWiKa#042, INT-08
- Decision: none
- Version impact: Y

## Goal

A human sees where current flows on the board: arrows of the current density
on every copper layer, voltage (potential) as colour. Click on a ground plane
or a ground pad: see in which direction current leaves or enters there and
which path it takes. Makes problems visible before they happen: current
crowding at narrow necks, slots in the ground plane, return paths through one
via, ground pads that carry more than expected.

Note: voltage does not flow. Voltage is a scalar field (colour); current
density J = σ·E = −σ·∇V is the vector field (arrows).

## Requirements

- R1: Command `lohuwika layout field <board> --config <file> --view <out.html>`.
  Uses the solution of LoHuWiKa#036. One self-contained HTML file: no network,
  no external script or font, opens offline in any current browser.
- R2: Per copper layer (switchable): colour map of the potential V (mV,
  relative to a chosen reference net, default the sink), arrows of J
  (direction, length or colour by |J| in A/mm², log scale switchable),
  board outline, pads, vias, zone outlines.
- R3: Click on a point: tooltip with layer, position (mm), V, |J|,
  direction (degrees), local copper width if on a track.
- R4: Click on a pad or via: current through it (A, sign: into or out of the
  copper), and streamlines starting at it (or ending at it) drawn across
  layers through vias. Works for pads on a plane and for pads only connected
  by tracks (no plane).
- R5: Hotspot list (also in JSON for AI, `--json`): top 10 points of |J|,
  vias above a current limit (config, default 1 A per 0.3 mm via, assumed),
  necks where |J| is more than 5 × the median of the net (assumed), each with
  position and net.
- R6: Static export `--png <dir>` per layer for reports and for AI tools that
  cannot open HTML.
- R7: Same input gives identical HTML and JSON (no time stamps in content).
- R8: Size: HTML for a 100 mm × 100 mm 4-layer board at `grid_mm` 0.25 under
  50 MB (arrows thinned on screen, full data on click). Over that: warning,
  no hard stop.

## Edge cases and errors

- No solution (036 failed): error of 036 passes through; no HTML written.
- Layer without current (only other nets): layer shown grey, note `no current on <layer>`.
- Reference net not on board: `error E0940: reference net '<net>' not found`, exit 1.

## Affected areas

- `crates/lohuwika-layout/` (module `field`, viewer template as a Rust string or file in the crate), `docs/api/layout.md`, `CHANGELOG.md`.

## Out of scope

- High-frequency return currents (LoHuWiKa#047). Editing the board. KiCad overlay (later, eda fork).

## Decisions and assumptions

- 2026-12-08: Henry: vector field of the flow on the board, click on ground plane or ground pads, early together with thermal and EMC work.
- 2026-12-08: DC field first (from 036). Reason: cheap once 036 exists; shows resistive current paths. HF return paths differ (least inductance, under the trace) and need PEEC: LoHuWiKa#047.
- (assumed) Viewer as self-contained HTML; JavaScript written in the repo, no third-party libraries (licence, offline).
- Error range E0940 to E0949.
- 2026-12-09: Henry confirmed: E0941 (reference net without path to a sink),
  E0942 (write errors), 1 mm spacing of the density list, necks above 5 ×
  median (slot fixture 24 mm), log arrows by default. Changed: `field` writes
  its images with `--png-dir <dir>`; `--png <file>` is a file in every tool
  (follow-up on `dev`, TC-046-2).
