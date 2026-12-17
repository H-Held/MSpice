# 181 - Operating point: false voltage below 1 kV on a node without a DC path

- Status: in-progress
- Difficulty: hard (must not reject real leakage nodes)
- Task: ENG-01
- Requested by: Lucas
- Locked by: Livadlol (Claude Code)
- Base: dev
- Branch: ticket/181-operating-point-small-current-no-dc-path
- Merge into: dev
- Needs: none
- Related: 169, 179
- Decision: none
- Version impact: Z

## Goal

179 rejects an operating point held only by the helper conductance of 1e-12 S, but only
above 1 kV. Smaller currents still give a wrong start without a warning.

## Findings

Measured 2026-12-17 on `45c4e32`, Linux container. Reference: ngspice 39, same netlist.

```spice
* 0.5 nA into 10 pF
I1 0 x 0.5n
C1 x 0 10p
.tran 1u 1m
.end
```

| Value | `dev` | ngspice |
|---|---|---|
| `v(x)` at t = 0 | 500 V | 0.0005 V |
| `v(x)` at 1 ms | 500.1 V | 0.0505 V |
| `.op` | 500 V, exit 0 | not run |

- The limit of 179 (`OP_PLAUSIBLE`, 1 kV and 10 times the largest source) avoids false
  alarms: a node between two blocking diodes gets its voltage from leakage too.

## Requirements

- R1: The `.tran` netlist above: start at 0 V, warning
  `warning: Operating point not found; transient starts from 0 V.`, 0.05 V within 1 % at
  1 ms. Same in the general and in the compiled solver.
- R2: `.op`: exit 1, E1013 text as in 179
  `simulation failed: operating point: a current flows into a node without a DC path`.
- R3: Nodes that see only leakage keep their operating point, without a warning: node
  between two blocking diodes at 325 V; middle of two capacitors in series.
- R4: Golden data and all other results unchanged.

## Edge cases and errors

- Current so small that the helper gives less than `abstol`: no check needed.
- Real DC path of 1 TOhm at 0.5 nA: operating point stays.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/transient.rs`, `compiled/run.rs`.
- Tests in `lohuwika-core` and `lohuwika-cli`; `docs/api/operating-point.md`, `CHANGELOG.md`.

## Out of scope

- Inductor currents (180). Value of the helper conductance.

## Decisions and assumptions

- 2026-12-17: hint: compare the current through the helper with the current that flows into
  the node, instead of a voltage limit (assumed).
- 2026-12-17: if R1 and R3 cannot both hold in a case, keep the operating point and warn;
  record the case in `SUMMARY.md` (assumed).
