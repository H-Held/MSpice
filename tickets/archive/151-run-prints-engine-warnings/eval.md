# 151 - `lohuwika run` prints the warnings of the engine - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | netlist with a coarse `--fixed-step` | exit 0, exactly one line `warning: ...` with the engine text, CSV as before |
| C2 | R1 | positive | netlist without operating point, start from 0 V | as C1 with that text |
| C3 | R2 | positive | C1 with `--cosim` and the scripted endpoint | warning once |
| C4 | R3 | positive | `lohuwika test` with the netlist of C1 | warning names the test |
| C5 | R4 | negative | all example netlists, old and new binary | standard error and CSV byte-identical where the engine gives no warning |
| C6 | R1 | negative | warning, then a simulation failure | warning line, then the known error, exit 1 |

## Required tests

- CLI tests for C1 to C4 and C6, in addition to all fast tests.

## Done when

- All checks and required tests pass.
