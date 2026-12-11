# 061 - DC operating point analysis `.op` - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | divider 10 V, 1 kΩ / 1 kΩ, `.op` | `v(mid)` 5.000 V, `i(V1)` −5.000 mA |
| C2 | R1 | positive | diode + 1 kΩ from 5 V | `v(a)` within 1 % of transient value at t = 0 |
| C3 | R2 | positive | `.op` + `.tran`, `--op-out op.csv` | transient CSV unchanged vs. without `.op`, `op.csv` exists |
| C4 | R4 | positive | 5 golden circuits | OP equals transient t = 0 within 1e-9 rel |
| C5 | R3 | positive | circuit that needs gmin stepping | exit 0, `notice: op converged with gmin stepping` |
| C6 | - | negative | circuit without DC solution (two ideal voltage sources in parallel, different values) | exit 1, existing error text unchanged |
| C7 | R1 | negative | crafted non-convergent circuit | exit 1, `error E1040: operating point did not converge (...)` |
| C8 | R2 | negative | `.op` + `.tran` without `--op-out` | stdout has only the transient CSV |
| C9 | R3 | negative | divider (no aid needed) | no `notice: op converged with` line |
| C10 | R4 | negative | temp copy: OP value changed by 1e-6 in compare data | compare test fails |

## Required tests

- `all`

## Done when

- All checks pass, golden transient results unchanged.
