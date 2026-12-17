# 179 - Operating point: voltage held only by the helper conductance is taken as real - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `.tran`: 1 uA into 10 nF, 1 ms, general and compiled solver | end voltage 0.1 V within 1 %, warning of R1 |
| C2 | R1 | positive | integrator regulator, supply ramps up after 0.1 ms | output 5 V within 1 %; fails on `b7f5c07` with 24 V |
| C3 | R2 | negative | `.op`: 1 uA into 10 nF | exit 1, exact text of R2, no CSV |
| C4 | R3 | negative | 1 mA into 5 MOhm; 20 kV source with divider | 5 kV and 10 kV kept, no warning, both solvers |
| C5 | R4 | positive | golden tests; suite50 CSV against `b7f5c07` | all pass; 50 of 50 byte-identical |

## Required tests

- `all`

## Done when

- All checks and required tests pass.
