# 061 - DC operating point analysis `.op`

- Status: in-progress
- Difficulty: medium (solver exists for transient start; output and convergence messages)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/061-op
- Merge into: dev
- Needs: none
- Related: 064 (DC sweep reuses), 065 (AC linearises at this point)
- Decision: none
- Version impact: Y

## Goal

Node voltages and branch currents at DC. Standard first check of every
circuit. Today `.op` gives "directive not supported by mspice run".

## Requirements

- R1: Netlist with `.op` and without `.tran`: `mspice run` prints CSV
  `name,value,unit` with every node voltage `v(<net>)` and every voltage
  source current `i(<name>)`, sorted by name.
- R2: Netlist with `.op` and `.tran`: transient as today, plus
  `--op-out <file>` writes the operating point CSV.
- R3: Same convergence aids as the transient start (gmin, source stepping);
  the used aid is reported as `notice: op converged with <aid>`.
- R4: Values equal the transient start point (`t = 0`) within 1e-9 relative.

## Edge cases and errors

- No convergence: `error E1040: operating point did not converge (last residual <r> at node <n>)`, exit 1.
- Floating node: existing error of the engine, unchanged.

## Affected areas

- Directive parsing, `crates/mspice-core/` (expose OP), CLI output, docs, `CHANGELOG.md`.

## Out of scope

- `.nodeset` (later).

## Decisions and assumptions

- 2026-12-09: Error range E1040–E1049 (assumed).
