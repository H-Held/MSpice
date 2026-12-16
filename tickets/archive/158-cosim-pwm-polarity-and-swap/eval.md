# 158 - Co-simulation: dead time when polarity or pin order of a PWM changes - Eval

## Setup

`cargo build --release --locked`. Scripted endpoint of
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R3 | negative | case 1, both directions | no edge on either pin |
| C2 | R2 | positive | 50 %, then swapped 100 % and 0 % | gap 5 us |
| C3 | R4 | negative | tests of 149 | pass, none changed |

## Required tests

- Unit test and CLI test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
