# 180 - Operating point: DC voltage across an ideal inductor gives 1e9 A - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Netlists: "Findings" in [rd.md](rd.md).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `.tran` netlist, both solvers | `i(Vm)` 0 A at t = 0, 1 A within 1 % at 1 ms, warning of R1; fails on `45c4e32` |
| C2 | R2 | negative | `.op`, 1 V across 1 mH | exit 1, exact text of R2, no CSV |
| C3 | R3 | negative | 1 uOhm in series | 1e6 A within 1 %, no warning |
| C4 | R1 | negative | 0 V source across 1 mH | 0 A, no warning |
| C5 | R4 | positive | golden tests; suite50 CSV against Base | all pass; byte-identical |

## Required tests

- `all`

## Done when

- All checks and required tests pass.
