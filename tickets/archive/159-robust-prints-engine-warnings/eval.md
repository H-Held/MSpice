# 159 - `lohuwika robust` prints the warnings of the engine - Eval

## Setup

`cargo build --release --locked`. Scripted endpoint of
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | netlist without operating point | one line per run with that warning |
| C2 | R2 | negative | same, report against base | identical |
| C3 | R3 | negative | existing robust tests | pass, none changed |

## Required tests

- CLI tests for C1 and C2, in addition to all fast tests.

## Done when

- All checks and required tests pass.
