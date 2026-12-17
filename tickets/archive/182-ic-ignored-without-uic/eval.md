# 182 - `.ic` without `uic` is ignored - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Netlists: "Findings" in [rd.md](rd.md).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | netlists A and B, both solvers | formula values within 0.1 %; fails on `45c4e32` |
| C2 | R3 | positive | 1 kOhm from held node (5 V) to y, 1 kOhm y to ground | `v(y)` 2.5 V at t = 0 |
| C3 | R1 | negative | `.ic v(in)=5` at a 1 V source | `v(in)` 1 V, exact notice text |
| C4 | R1 | positive | 1 uA into 10 nF, `.ic v(x)=2` | 2 V at t = 0, 2.1 V at 1 ms, no warning |
| C5 | R4 | negative | netlist B with `uic`; golden tests; suite50 netlists without `.ic` | byte-identical to Base |

## Required tests

- `all`

## Done when

- All checks and required tests pass.
