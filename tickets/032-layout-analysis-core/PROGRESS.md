# 032 - Progress

Updated: 2026-12-09 12:20 UTC

## State

- Crate `crates/mspice-layout/` builds: s-expression reader, board model (footprints, pads,
  tracks, arcs, vias, zones, Edge.Cuts box, copper layers, stackup thickness), config
  `mspice-layout.toml`, deterministic JSON, SHA-256, tool `info`, baseline save/compare,
  `--detail summary|full`.
- CLI `mspice layout <tool> <board> [options]`.
- Fixtures made with KiCad 10.0.8 `pcbnew` (`tests/fixtures/make_fixtures.py`), reference values
  from KiCad in `tests/fixtures/README.md`. Tests not yet written.

## Next step

- Merge `dev` (045 trace), trace tool name `layout info` and `detail`; tests C1 to C13; docs.

## Decisions and assumptions

- 2026-12-09: E0701 limit `version >= 20250000`: KiCad 9.0 writes 20241229, KiCad 10.0.8 writes
  20260206 (checked with `pcbnew` 10.0.8). Syntax errors also give E0701, with the line.
- 2026-12-09: KiCad 10 writes nets only by name (`(net "VCC")`), no net table. Reader takes the
  last string in `(net ...)`.
- 2026-12-09: pad position = footprint position + rotate(local, footprint angle) with
  `x' = x cos a + y sin a`, `y' = -x sin a + y cos a`; back side already mirrored in the file.
  Checked against `pcbnew` for 0, 30, 90, -120 deg, front and back.
- 2026-12-09: board size = box of Edge.Cuts centre lines (40 x 30 for the fixture). KiCad's
  `GetBoardEdgesBoundingBox` adds the line width (40.05 x 30.05).
- 2026-12-09: `info` findings: pads with a number, no net, not `np_thru_hole` ("pad X has no
  net"). Gives C12/C13 a real list.
- 2026-12-09: `info` values have no better/worse direction: trend `changed` beyond
  `same_percent` (R6 lists better/worse/same; a neutral value has neither). List entries only in
  one side: trend `new` / `gone`.
- 2026-12-09: lists are matched in `--compare` by `name`, `ref` or `item`; zones get a name
  `net@layers`.
- 2026-12-09: `board` and `config` in the JSON are file names only (no local paths in baselines).
- 2026-12-09: extra codes in the E0700 range: E0705 config not readable or invalid (syntax,
  type, missing or duplicate name), E0706 unknown tool, E0707 baseline not valid JSON, E0708
  baseline not writable. E0703 also for unknown group and unknown group member (`entry`).
- 2026-12-09: Config format: `[compare] same_percent`, `[[info.entry]] name, nets, pads, refs`,
  `[[group]] name, members`. Parser: `mspice-libformat::toml` (line numbers).
- 2026-12-09: Own SHA-256 (FIPS vectors in tests) instead of a new crate.
- 2026-12-09: `--save-baseline` always saves the full answer without compare fields.

## Ideas

## Rejected approaches

- KiCad library or `kicad-cli` at run time: licence and build size (ticket).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
