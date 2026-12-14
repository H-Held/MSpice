# 032 - Layout analysis core: read `.kicad_pcb`, config file, baseline compare

- Status: done
- Difficulty: hard (own reader for the KiCad 10 board format, geometry base, stable JSON for humans and AI)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/032-layout-analysis-core
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#033, LoHuWiKa#034, LoHuWiKa#035, LoHuWiKa#036, LoHuWiKa#042, LoHuWiKa#021
- Decision: none
- Version impact: Y

## Goal

Base for all layout tools (loops, decoupling, crossings, copper current).
Works on the saved board file, without KiCad running, so humans and AI can
call it now. MCP wrapper later (LoHuWiKa#042). Every tool can save a baseline
and say later: got better, worse or same.

## Requirements

- R1: New crate `crates/lohuwika-layout/`. Reads `.kicad_pcb` of KiCad 10
  (s-expression): footprints (ref, position, rotation, side), pads (number,
  net, shape, size, absolute position), tracks and arcs (layer, width, net),
  vias (position, drill, layers, net), zones (layer, net, outline), board
  outline (`Edge.Cuts`), copper layer stack (names, thickness if given).
  Units mm. Unknown tokens are skipped, not an error.
- R2: CLI `lohuwika layout <tool> <board.kicad_pcb> [--config <file>] [--group <name>] [--json] [--save-baseline] [--compare]`.
  032 adds tool `info`: counts of footprints, pads, nets, tracks, vias, zones,
  layers, board size (mm). Other tools come with 033 to 036.
- R3: Config file `lohuwika-layout.toml` (default: next to the board). Sections
  per tool, named entries, named groups of entries (`[[group]] name, members`).
  `--group` runs only the members of that group. Unknown keys: error E0702.
- R4: Pad addressing for all tools: `REF.PAD` (for example `U3.7`), net names
  as in the board, footprint refs. Unknown name: error E0703 with the name.
- R5: `--json` gives one JSON object: `tool`, `board`, `board_sha256`,
  `config_sha256`, `results`, `findings`, `warnings`. Same input gives
  byte-identical JSON (sorted keys, fixed float format: 4 decimals in mm).
- R6: `--save-baseline` writes the JSON to `.lohuwika-layout/baseline-<tool>[-<group>].json`
  next to the board. `--compare` reads it and adds per result value:
  `baseline`, `now`, `delta`, `delta_percent`, `trend` (`better`, `worse`,
  `same`). Each tool defines which direction is better. `same`: change below
  1 % (default, config key `compare.same_percent`).
- R7: Exit code: 0 run ok (findings are not errors), 1 input or config error,
  2 `--compare` without baseline.

- R8: `--detail summary|full` for every layout tool. `full` (default on the
  CLI): all values. `summary`: totals, `trend`, findings, worst 10 entries;
  same JSON fields, lists shortened, `truncated: true` with a hint
  `use --detail full`. Trace (LoHuWiKa#045) records the call when on.

## Edge cases and errors

- File missing: `error E0700: cannot read board '<path>': <reason>`, exit 1.
- Not a KiCad board or version older than KiCad 10 (`version` < 20250000, (assumed) check real value):
  `error E0701: '<path>' is not a KiCad 10 board (version <n>)`, exit 1.
- Unknown config key: `error E0702: unknown key '<key>' in <file>:<line>`, exit 1.
- Unknown pad, net or ref: `error E0703: unknown <kind> '<name>'`, exit 1.
- `--compare`, no baseline: `error E0704: no baseline at '<path>'; run with --save-baseline first`, exit 2.
- Board changed since baseline: no error; warning `board changed since baseline (sha256 differs)`. This is the normal case.

## Affected areas

- `crates/lohuwika-layout/` (new), `crates/lohuwika-cli/` (subcommand), `docs/api/layout.md` (new), `CHANGELOG.md`.
- Test fixtures: small boards made with KiCad 10, no user data, in `crates/lohuwika-layout/tests/fixtures/`.

## Out of scope

- Changing the board. Reading the schematic. Live KiCad (LoHuWiKa#021).
- The analysis tools themselves (033 to 036).

## Decisions and assumptions

- 2026-12-08: Henry: tools first as CLI on the board file, MCP later. Reason:
  can start now, does not wait for LoHuWiKa#021.
- 2026-12-08: error range E0700 to E0799 for layout tools (free on `dev` on 2026-12-08).
- (assumed) Own s-expression reader, no KiCad library linked (licence and build size).
