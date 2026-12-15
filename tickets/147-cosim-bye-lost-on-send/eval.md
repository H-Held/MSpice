# 147 - Co-simulation: endpoint `bye` lost when the next send fails - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Endpoint: the scripted one
of `crates/lohuwika-cosim/tests/support/fake.rs`, as in
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | fake endpoint sends `stopped` and `bye` `P0014` in one write, closes; the engine has an input edge and `advance` to send; 20 runs | every run: exit 1, E1023 with the `P0014` text |
| C2 | R1 | positive | same with `bye` `done` | E1023 `endpoint <name> stopped: done` |
| C3 | R2 | negative | same without `bye`, only close | E1028 `connection lost`, CSV up to the accepted time |
| C4 | R2 | negative | endpoint sends broken data, then closes | E1028, no hang |

## Required tests

- One test per check; the close must lie before the second send (signal from the fake endpoint, no sleep as proof).
- Fast test run of the workspace.

## Done when

- All checks and required tests pass.
