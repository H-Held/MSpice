# 076 - Getting started guide - Eval

## Setup

`cargo build --release --locked`. Windows and Linux.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | run the docs command test on Linux | all `sh` blocks pass |
| C2 | R1, R2 | positive | same on Windows | all `powershell` blocks pass |
| C3 | R2 | negative | temp copy with one wrong command | test fails, prints block and output |
| C4 | R3 | negative | grep `coming soon`, `TODO`, `TBD` | none |
| C5 | R3 | positive | every option used in the guide exists in `lohuwika --help` | test passes |
| C6 | R4 | positive | README link check | link valid, in first 15 lines |
| C7 | R4 | negative | temp copy with broken link | link check fails |

## Required tests

- `all`

## Done when

- All checks pass on Linux and Windows.
