# 154 - Co-simulation: UART input byte decoded before the frame is complete - Eval

## Setup

`cargo build --release --locked`. Scripted endpoint of
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | case of the goal, with and without `checkpoint` | the endpoint keeps one byte, 65 |
| C2 | R1 | positive | sender and reader as two endpoints, both orders | same |
| C3 | R2 | negative | case of the goal | no `dropped` notice |
| C4 | R2 | negative | same with the stop bit low | exactly one `dropped` notice |
| C5 | R3 | negative | test `c17`, and byte 65 as one `uart` message | messages and CSV byte-identical to base |
| C6 | R4 | negative | case of the goal with `checkpoint` | no notice with `(no checkpoint)` |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
