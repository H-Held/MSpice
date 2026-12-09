# 072 - Import LTspice schematics (`.asc`)

- Status: ready
- Difficulty: hard (geometry to netlist, symbol pin tables, many edge cases)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/072-asc-import
- Merge into: dev
- Needs: none
- Related: INT-01 (KiCad import), studio#003
- Decision: none
- Version impact: Y

## Goal

Many users have LTspice circuits. Turn them into an MSpice netlist without
redrawing.

## Requirements

- R1: `mspice import asc <file.asc> [-o <file.cir>]`: reads `WIRE`, `FLAG`,
  `SYMBOL`, `SYMATTR`, `TEXT` (directives `!`), builds nets from wire
  geometry and pin positions, writes a netlist.
- R2: Built-in pin tables for the standard symbols `res`, `cap`, `ind`,
  `voltage`, `current`, `diode`, `zener`, `schottky`, `led`, `npn`, `pnp`,
  `nmos`, `pmos`, `bv`, `bi`, `e`, `g`, `f`, `h`, `sw`, with all four
  rotations and mirror (`R0`…`R270`, `M0`…`M270`).
- R3: Other symbols: if an `.asy` file lies next to the `.asc` or in
  `--symbols <dir>`, its pins are read from it.
- R4: Directives from `TEXT ... !` copied; directives MSpice does not run are
  kept as comments with note `* not supported by mspice: <line>`.
- R5: Net names from `FLAG`; ground `0`.
- R6: The produced netlist runs with `mspice run` for the test circuits.

## Edge cases and errors

- Symbol without pin table and without `.asy`: `error E1100: symbol '<name>' at (<x>, <y>): no pin data; put <name>.asy next to the file or use --symbols`, exit 1, no output file.
- Pin not on any wire end or other pin: warning `pin <ref>.<n> at (<x>, <y>) unconnected`.
- File not UTF-8 or UTF-16LE (LTspice writes both): `error E1101: <file>: unknown text encoding`, exit 1.
- Not an `.asc` (no `Version` line): `error E1102: <file>: not an LTspice schematic`, exit 1.
- Unknown orientation: `error E1103: <file> line <n>: unknown orientation '<o>'`, exit 1.

## Affected areas

- `crates/mspice-spice/src/` (new `asc/` module) or new crate, `crates/mspice-cli/` (`import asc`), docs `docs/api/import-asc.md`, `CHANGELOG.md`.

## Out of scope

- Shipping LTspice symbol or model files (licence of Analog Devices). Hierarchical sheets (later). Writing `.asc`.

## Decisions and assumptions

- 2026-12-09: Pin positions of standard symbols as own table of coordinates; no LTspice file is copied (assumed).
- 2026-12-09: Error range E1100–E1109 (assumed).
