# 059 - Basic examples: RC, buck converter, LED PWM, op-amp - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2, R4 | positive | `lohuwika run examples/<x>/circuit.cir` for all four | exit 0 each, each < 10 s |
| C2 | R1 | positive | compare README values with run | within the tolerance the README states |
| C3 | R3 | positive | `cargo test --release --locked examples_run` | passes |
| C4 | R3 | negative | temp copy with a broken netlist folder | `examples_run` fails and names the folder |
| C5 | R1 | negative | temp copy with folder without README | `examples_run` fails, message names missing `README.md` |
| C6 | R5 | positive | if 054 merged: grep `.check` | at least one per example |
| C7 | R2 | negative | temp copy with `.tran` of 100 s in one example | `examples_run` fails, names folder and time |
| C8 | R4 | negative | temp copy using unknown part | run exit 1 with existing unknown-part error; `examples_run` fails |
| C9 | R5 | negative | (if 054 merged) temp copy without `.check` | `examples_run` fails and names folder |

## Required tests

- `all`

## Done when

- All checks pass.
