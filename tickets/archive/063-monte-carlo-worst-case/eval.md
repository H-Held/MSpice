# 063 - Tolerance analysis: Monte Carlo and worst case - Eval

## Setup

`cargo build --release --locked`. Divider 10 V, 2 × 1 kΩ 1 %.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `--mc 1000 --seed 1`, `.meas` of `v(mid)` | mean 5.000 V ±0.01, all values within 4.95–5.05 V |
| C2 | R2 | positive | same seed twice, Windows and Linux CI | CSV byte-identical |
| C3 | R2 | negative | different seed | CSV differs |
| C4 | R3 | positive | `--wc` | min 4.950 V, max 5.050 V ±0.001 (2 elements → 4 corners) |
| C5 | R4 | negative | `.check vmid min=4.98 max=5.02`, `--mc 1000` | yield < 1000/1000, exit 3 |
| C6 | R1 | positive | no `.tol` for C, RC circuit, `--wc` | C varied by 10 % |
| C7 | - | negative | `--mc 10 --wc` | exit 2, `error E1060: choose --mc or --wc` |
| C8 | - | negative | `--mc 0` | exit 2, `E1061` |
| C9 | R1 | negative | `.tol R99 5` | exit 1, `E1062` |
| C10 | R3 | negative | `--wc` with 11 toleranced elements | method `sensitivity` named, run count ≤ 24 |
| C11 | R4 | positive | `--mc 100`, wide limits | yield `100/100`, exit 0 |
| C12 | R5 | positive | `--mc 10` | one column per toleranced element |
| C13 | R5 | negative | `.tol R1 0` | R1 column constant at nominal |

## Required tests

- `all`

## Done when

- All checks pass on Linux and Windows CI.
