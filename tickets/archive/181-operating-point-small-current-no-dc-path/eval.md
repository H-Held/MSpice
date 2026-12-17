# 181 - Operating point: false voltage below 1 kV on a node without a DC path - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Netlists: "Findings" in [rd.md](rd.md).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `.tran` netlist, both solvers | 0 V at t = 0, 0.05 V within 1 % at 1 ms, warning of R1; fails on `45c4e32` |
| C2 | R2 | negative | `.op`, 0.5 nA into 10 pF | exit 1, exact text of R2, no CSV |
| C3 | R3 | negative | node between two blocking diodes, 325 V | same value as on `45c4e32`, no warning |
| C4 | R3 | negative | two 1 nF in series, source 0 V, step to 10 V | no warning, 5 V after the step |
| C5 | R4 | positive | golden tests; suite50 CSV against Base | all pass; byte-identical |

## Required tests

- `all`

## Done when

- All checks and required tests pass.
