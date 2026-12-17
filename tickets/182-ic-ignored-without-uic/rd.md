# 182 - `.ic` without `uic` is ignored

- Status: in-progress
- Difficulty: hard (constraint in the operating point of both solvers)
- Task: ENG-02 (part: `.ic` as constraint of the operating point)
- Requested by: Lucas
- Locked by: Livadlol (Claude Code)
- Base: dev
- Branch: ticket/182-ic-ignored-without-uic
- Merge into: dev
- Needs: none
- Related: 061, 179
- Decision: none
- Version impact: Z

## Goal

`.ic v(x)=5` without `uic` has no effect and gives no message. Simulations start from the
wrong state. In SPICE the value holds the node while the operating point is computed; the
transient then starts from it.

## Findings

Measured 2026-12-17 on `45c4e32`, Linux container. Reference: ngspice 39, same netlist.

```spice
* A: charge from 0 V
V1 in 0 1
R1 in x 1k
C1 x 0 1u
.ic v(x)=0
.tran 10u 1m
.end
```

```spice
* B: discharge from 5 V
R1 x 0 1k
C1 x 0 1u
.ic v(x)=5
.tran 10u 1m
.end
```

| Netlist | `v(x)` | `dev` | ngspice | formula |
|---|---|---|---|---|
| A | t = 0 | 1 V | 0 V | 0 V |
| A | 1 ms | 1 V | 0.6321 V | 0.6321 V |
| B | t = 0 | 3.4e-86 V | 5 V | 5 V |
| B | 1 ms | 1.3e-86 V | 1.8394 V | 1.8394 V |
| B with `uic` | 1 ms | 1.8394 V | 1.8394 V | 1.8394 V |

- `.ic` is read and checked (unknown node is an error), then used only as the first guess
  of the operating point; the continuation overwrites it.

## Requirements

- R1: Without `uic`, `.ic v(net)=value` holds the net at the value while the operating point
  of `.tran` is computed. The hold is gone from the first time step on. Same in the general
  and in the compiled solver.
- R2: Netlists A and B give the formula values within 0.1 % at t = 0 and 1 ms.
- R3: Other nodes are solved consistently with the held ones (resistor divider behind a
  held node).
- R4: With `uic`: unchanged. Netlists without `.ic`: byte-identical.

## Edge cases and errors

- `.ic` on a net fixed by a voltage source with another value: the source wins, one line on
  standard error `notice: .ic v(<net>)=<value> ignored: the net is held by a voltage source`.
- `.ic` on a node without a DC path: the held value is the start, no warning of 179.
- Two values for one net: the last one counts, as today with `uic`.
- `.op`: unchanged, `.ic` not used; the docs say so.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/transient.rs`, `compiled/`,
  `crates/lohuwika-spice/src/import/directives.rs`.
- Tests; `docs/api/operating-point.md`, `docs/api/transient.md`, `CHANGELOG.md` (results of
  netlists with `.ic` and without `uic` change).

## Out of scope

- `start = zero` and `ramp`, gmin and source stepping (rest of ENG-02). `.nodeset`.

## Decisions and assumptions

- 2026-12-17: `.ic` acts as a constraint of the operating point, as ENG-02 already says.
- 2026-12-17: `.op` does not use `.ic` (assumed).
- 2026-12-17: notice instead of an error at a voltage source (assumed).
