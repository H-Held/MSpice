# 146 - Co-simulation events file: report write errors, `dead_ps` as documented - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Endpoint: the scripted one
of `crates/lohuwika-cosim/tests/support/fake.rs`, as in
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | Linux: `--events /dev/full`, one `edge` | exit 1, the exact E1027 line with the system reason, endpoint got `bye` |
| C2 | R1 | positive | `--events` on a writable file | exit 0, all events in the file |
| C3 | R2 | positive | `pwm` with `dead_ps` 10000000, with and without `pin_n` | `"dead_ps":10000000` in both lines |
| C4 | R2 | negative | `pwm` with `pin_n` and `dead_ps` 0 | no `dead_ps` in the line |
| C5 | R3 | positive | the events tests of 057 | pass unchanged |

## Required tests

- One test per check; C1 only on Linux (`cfg`).
- Fast test run of the workspace.

## Done when

- All checks and required tests pass.
