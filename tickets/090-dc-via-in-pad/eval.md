# 090 - Layout `dc`: a via inside a pad joins the layers; count of cells with two nets - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | fixture via in pad, `dc` | exit 0, total current 1 A through the via |
| C2 | R1 | negative | same fixture without the via | E0900 as today |
| C3 | R2 | positive | thermal array of 4 vias | 4 entries in `results.vias`, currents sum to the total |
| C4 | R3 | positive | cell painted by 3 nets | warning counts 1 cell |
| C5 | R3 | negative | board without conflicts | no warning |

## Required tests

- `all`

## Done when

- All checks pass, all existing tests unchanged and green.
