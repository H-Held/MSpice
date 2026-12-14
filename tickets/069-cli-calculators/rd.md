# 069 - CLI calculators `lohuwika calc`

- Status: ready
- Difficulty: easy (closed formulas, table output)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/069-calculators
- Merge into: dev
- Needs: none
- Related: 068, 035 (shared IPC-2221 function)
- Decision: none
- Version impact: Y

## Goal

Quick answers during design without a netlist. Also usable by AI over MCP later.

## Requirements

- R1: `lohuwika calc trace-width --current <A> [--delta-t <K>] [--copper-um <µm>] [--inner]` (IPC-2221).
- R2: `lohuwika calc divider --vin <V> --vout <V> [--series E12|E24|E96]`: best resistor pair from the series with error in %.
- R3: `lohuwika calc rc --r <Ω> --c <F>`: τ and −3 dB frequency; `--f` given: missing R or C.
- R4: `lohuwika calc led --vs <V> --vf <V> --i <A> [--series ...]`: resistor value and power.
- R5: `lohuwika calc via --drill <mm> [--plating-um <µm>] [--length-mm <mm>]`: resistance and current at ΔT 10 K.
- R6: `--json` for all. Values with SI suffix accepted (`4k7`, `100n`).
- R7: Docs `docs/api/calc.md` with formulas and sources.

## Edge cases and errors

- Missing required option: exit 2, `error: calc <tool> needs --<option>`.
- Value ≤ 0 where only positive allowed: `error E1080: --<option> must be > 0`, exit 2.
- `divider` with vout ≥ vin: `error E1081: --vout must be below --vin`, exit 2.
- `led` with vs ≤ vf: `error E1082: --vs must be above --vf`, exit 2.
- Unreadable value: `error: --<option>: cannot read value '<v>'`, exit 2.

## Affected areas

- `crates/lohuwika-cli/src/` (new `calc_cmd.rs`), shared formula module, `docs/api/calc.md`, `CHANGELOG.md`.

## Out of scope

- Impedance calculators (IPC-2141A), later ticket.

## Decisions and assumptions

- 2026-12-09: Five calculators to start (assumed). Error range E1080–E1089.
