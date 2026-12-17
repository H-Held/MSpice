# 180 - Operating point: DC voltage across an ideal inductor gives 1e9 A

- Status: in-progress
- Difficulty: hard (start of every transient, golden data must stay)
- Task: ENG-01
- Requested by: Lucas
- Locked by: Livadlol (Claude Code)
- Base: dev
- Branch: ticket/180-operating-point-ideal-inductor-dc
- Merge into: dev
- Needs: none
- Related: 061, 169, 179
- Decision: none
- Version impact: Z

## Goal

A DC voltage across an inductor without resistance has no operating point: the current
grows without end. The engine takes the current reached after the last continuation step.
The transient starts from 1.46e9 A, without a warning. Same fault as 179, for currents.

## Findings

Measured 2026-12-17 on `45c4e32`, Linux container. Reference: ngspice 39, same netlist.

```spice
* 1 V across 1 mH
V1 in 0 1
L1 in x 1m
Vm x 0 0
.tran 1u 1m
.end
```

| Value | `dev` | ngspice |
|---|---|---|
| `i(Vm)` at t = 0 | 1.462e9 A | 0.01 A |
| `i(Vm)` at 1 ms | 1.462e9 A | 1.010 A |
| `.op`, `V1` directly across `L1` | -1.462e9 A, exit 0 | not run |

- 1.462e9 A = 1 V / 1 mH times the sum of the continuation steps (h up to 1e6 s).
- With 1 uOhm in series both programs give 1e6 A: a real operating point.
- The check of 179 looks at node voltages only.

## Requirements

- R1: An inductor current that exists only because the continuation ended is not taken.
  `.tran`: `warning: Operating point not found; transient starts from 0 V.`, inductor
  current 0 A at t = 0. Same in the general and in the compiled solver.
- R2: `.op` on such a circuit: exit 1, E1013 text
  `simulation failed: operating point: a DC voltage across an inductor without resistance`.
- R3: Real large currents stay: 1 V, 1 mH, 1 uOhm gives 1e6 A.
- R4: Golden data and all other results unchanged.

## Edge cases and errors

- Coupled inductors (`K`): same rule for each winding.
- Loop of ideal inductors without a voltage: 0 A, no warning.
- Source with 0 V at t = 0 across an inductor: operating point 0 A, no warning.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/transient.rs`, `compiled/run.rs`.
- Tests in `lohuwika-core` and `lohuwika-cli`; `docs/api/operating-point.md`, `CHANGELOG.md`.

## Out of scope

- Start modes of ENG-02. Automatic series resistance of inductors.

## Decisions and assumptions

- 2026-12-17: hint: one more step with a much larger h moves such a current, a real one
  stays (assumed).
- 2026-12-17: fall back to 0 V and 0 A as in 179 (assumed).
