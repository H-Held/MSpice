# 100 - Robustness test: open, short and drift of every part

- Status: in-progress
- Difficulty: hard (many runs, netlist variants in memory, clear report of which fault breaks which check)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/100-robustness-fault-test
- Merge into: dev
- Needs: none
- Related: 062 (`.step` runner, may share code), 063 (Monte Carlo), 096 (PDF report shows the result), 008 (threads)
- Decision: none
- Version impact: Y

## Goal

Henry wants to know which single part failure breaks the circuit. MSpice
changes one part at a time (open, short, value drift), runs the project
checks and reports which faults make which checks fail.

## Requirements

- R1: `mspice robust <netlist> [--faults open,short,drift] [--drift <percent>] [--parts <list>] [--json <file>] [--threads <n>]`.
  Default faults `open,short`, drift ±20 %.
- R2: Fault models: open = part replaced by 1 TΩ between its pins (each pin
  pair for multi-pin parts: one fault per pin opened); short = 1 mΩ between
  the two pins of two-pin parts, each pin pair for multi-pin parts;
  drift = value × (1 ± drift) for R, L, C, sources.
- R3: Each variant runs the same analysis and all `.meas`/`.check` of the
  netlist. Baseline run first; if the baseline fails a check, stop with E1311.
- R4: Output: table fault → failed checks; per part a criticality count;
  summary `robust: <n> faults, <k> break at least one check`. JSON per
  `docs/api/robust.md`. Exit 0 also when faults break checks (it is a report).
- R5: A variant that does not converge counts as "breaks: no convergence",
  with the engine error code, and the run continues.
- R6: Variants run in parallel (`--threads`, default all cores), results in
  a fixed order independent of thread count.

## Edge cases and errors

- Netlist without any `.check`: exit 1, `error E1310: robust needs at least one .check in the netlist`.
- Baseline fails: exit 1, `error E1311: baseline run fails check '<name>'; fix it before the robustness test`.
- `--parts` names an unknown part: exit 2, `error E1312: unknown part '<ref>'`.
- `--drift` ≤ 0 or ≥ 100: exit 2, `error E1313: --drift must be > 0 and < 100`.

## Affected areas

- `crates/mspice-cli` subcommand `robust`; netlist variant helper in `mspice-core` or `mspice-spice`; `docs/api/robust.md`; `CHANGELOG.md`.

## Out of scope

- Multiple simultaneous faults. Monte Carlo (063).

## Decisions and assumptions

- 2026-12-11: Henry asked for this "robustness test" next to the Mikado test (035).
- 2026-12-11: 1 TΩ open and 1 mΩ short (assumed; avoids singular matrices from true opens/shorts).
- 2026-12-11: E1310 to E1319 reserved (assumed).
