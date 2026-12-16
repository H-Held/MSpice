# 157 - Co-simulation: inputs and outputs in the last window - Eval

## Setup

`cargo build --release --locked`. Scripted endpoint of
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | case 1 | exit 0, byte 65, the answer is in the events file |
| C2 | R2 | positive | case 2 with `edge`, and with a UART byte | notice once, exit 0 |
| C3 | R2 | negative | case 2, sender first, and with `checkpoint` | input arrives, no notice |
| C4 | R3 | negative | tests of `cosim.rs` | pass, none changed |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
