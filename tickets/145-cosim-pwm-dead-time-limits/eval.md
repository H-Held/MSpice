# 145 - Co-simulation: PWM with dead time at 0 % and 100 % duty - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Endpoint: the scripted one
of `crates/lohuwika-cosim/tests/support/fake.rs`, as in
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `high_ps` = `period_ps`, `dead_ps` 10 % of the period, 1 kOhm loads | after the start both nets constant: `pin` high, `pin_n` low |
| C2 | R2 | positive | `high_ps` = 0, same `dead_ps` | `pin` constant low, `pin_n` constant high |
| C3 | R1 | positive | C1 with `polarity` `low` | levels swapped, constant |
| C4 | R3 | negative | `high_ps` = `period_ps` - 1 and 1 | still patterns with dead time, equal to the segments before the change |
| C5 | R1 | negative | `2 * dead_ps > period_ps` | E1028 with the same text as before |

## Required tests

- Unit tests next to `pwm_segments`, one CLI test for C1.
- Fast test run of the workspace.

## Done when

- All checks and required tests pass.
