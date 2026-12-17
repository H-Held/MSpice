# 179 - Operating point: voltage held only by the helper conductance is taken as real

- Status: in-progress
- Difficulty: hard (start of every transient, golden data must stay)
- Task: ENG-01
- Requested by: Lucas
- Locked by: Livadlol (Claude Code)
- Base: dev
- Branch: ticket/179-operating-point-without-dc-path
- Merge into: dev
- Needs: none
- Related: 061, 160, 162, 169
- Decision: none
- Version impact: Z

## Goal

A current into a node without a DC path (integrator of a regulator model) has no
operating point. The engine adds 1e-12 S from every node to ground. The current then
flows through this helper: 1 uA gives 1e6 V. The transient starts from that voltage and
is wrong without a warning.

## Findings

Measured 2026-12-17 on `b7f5c07`, Linux container. Reference: ngspice 39.

| Netlist | Value | `dev` | before 162 (`1ae3c99`) | ngspice |
|---|---|---|---|---|
| 1 uA into 10 nF, 1 ms | end voltage | 999998 V | 999998 V | 0.1 V |
| integrator regulator, 5 V | output | 24 V | 24 V | 5.000 V |
| buck 5 V, load step (CI of a user project) | output before the step | 23.32 V | 5.218 V | 5.218 V |

- Old fault in both solvers. Before 162 Newton failed for the buck, the run started from
  0 V with a warning and was right by luck. The compiled solver finds the false point:
  integrator node at 1.197e8 V.
- Not found by tests: no test circuit has a current into a node without a DC path; 162
  was compared mostly with the old solver, which has the same fault; the residual check
  passes, because the helper conductance is part of the equations.

## Requirements

- R1: An operating point that exists only because of the helper conductance is not taken.
  `.tran`: `warning: Operating point not found; transient starts from 0 V.`, start at 0 V.
  Same in the general and in the compiled solver.
- R2: `.op` on such a circuit: exit 1, E1013 text
  `simulation failed: operating point: a current flows into a node without a DC path`.
- R3: Real operating points above 1 kV stay.
- R4: Golden data and all other results unchanged.

## Edge cases and errors

- Nodes up to 1 kV, or up to 10 times the largest voltage source at t = 0: not checked.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/transient.rs`, `compiled/run.rs`.
- Tests in `lohuwika-core` and `lohuwika-cli`; `docs/api/operating-point.md`,
  `docs/api/transient.md`, `CHANGELOG.md`.

## Out of scope

- The other start modes of ENG-02, Newton failures of 160, 169, 170.
- Currents of ideal inductors across a DC voltage, `.ic` in the operating point
  (findings in `SUMMARY.md`).

## Decisions and assumptions

- 2026-12-17: test with ten times the helper conductance: a node held by it moves, a node
  with a DC path does not (assumed).
- 2026-12-17: limit 1 kV: small leakage nodes of real circuits keep their operating point
  (assumed).
