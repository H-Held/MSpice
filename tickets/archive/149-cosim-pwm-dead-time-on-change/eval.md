# 149 - Co-simulation: no dead time when a running PWM changes to 0 % or 100 % - Eval

## Setup

`cargo build --release --locked`. Scripted endpoint of `tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | 50 % duty, dead time 1 us, then 100 % while `pin_n` is on | `pin` turns on 1 us after `pin_n` turned off |
| C2 | R1 | positive | same to 0 % while `pin` is on | `pin_n` turns on 1 us after `pin` turned off |
| C3 | R1 | negative | every change of duty over a small period (ps grid) | never both active, gap >= `dead_ps` |
| C4 | R2 | negative | change to 100 % while `pin` is already on | no gap in `pin` |
| C5 | R3 | negative | `dead_ps` 0, and no `pin_n` | CSV and events byte-identical to base |

## Required tests

- Unit tests for C1 to C4, CLI test for C1 and C5, in addition to all fast tests.

## Done when

- All checks and required tests pass.
