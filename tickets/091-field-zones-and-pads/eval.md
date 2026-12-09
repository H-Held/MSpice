# 091 - Layout `field`: zone outlines on `F&B.Cu`/`*.Cu` in the viewer; area ports in `results.pads` - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | fixture zone on `F&B.Cu`, `--view` | outline on both layers in the data |
| C2 | R1 | negative | zone on `F.Cu` only | outline on F.Cu only |
| C3 | R2 | positive | `two_layer_small` with area source and sink | `results.areas` has `in`, `out`; `results.pads` has none of them |
| C4 | R2 | negative | pad source | pad in `results.pads`, not in `areas` |

## Required tests

- `all`

## Done when

- All checks pass, all existing tests unchanged and green.
