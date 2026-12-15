# 144 - Co-simulation: run does not end, or fails, at the stop time - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Endpoint: the scripted one
of `crates/lohuwika-cosim/tests/support/fake.rs`, as in
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `.tran 1u 200u`, `10n 3u`, `10u 10m`, each adaptive and `--fixed-step`, limit 20 s per run | exit 0, last CSV time = stop, endpoint got `bye` `done` |
| C2 | R2 | positive | `.tran 1n 0.3333333333333u`, `edge` at 333334 ps, `--events` | exit 0, the edge is in the events file |
| C3 | R1 | negative | `.tran 1u 200u`, endpoint gives no reply to the last `advance`, `timeout_ms = 200` | exit 1, `lohuwika: error E1022: endpoint <name>: no reply within 200 ms` |
| C4 | R2 | negative | `edge` with `t` 1 ps after `until` of the last window | exit 1, E1028, same text as before |
| C5 | R3 | positive | `.tran 1u 1m` and `1u 3m`, base binary against new binary | CSV, events file, standard error byte-identical |

## Required tests

- One test per check, hang tests with a time limit.
- Fast test run of the workspace.

## Done when

- All checks and required tests pass.
