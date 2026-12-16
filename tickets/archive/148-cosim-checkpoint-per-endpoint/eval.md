# 148 - Co-simulation: checkpoints per endpoint, also for `adc` pins - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Endpoint: the scripted one
of `crates/lohuwika-cosim/tests/support/fake.rs`, as in
`crates/lohuwika-cli/tests/cosim.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R2 | positive | case of the goal, A first and B first | both: last `value` for 108 us within 1 mV of 3.2195 V |
| C2 | R1 | positive | `in` pin on A, only A offers `checkpoint` | A gets `checkpoint`, B does not; no error |
| C3 | R3 | negative | case of the goal, A without `checkpoint` | exit 0, the exact notice once |
| C4 | R4 | negative | one endpoint, only `out` pins, offers `checkpoint` | no `checkpoint` in the log, CSV byte-identical to base |
| C5 | R2 | negative | `edge` of B at 109 us (after the sample) | A gets 0 V, no notice |

## Required tests

- One test per check.
- Tests c08 and c18 of `cosim.rs` unchanged.
- Fast test run of the workspace.

## Done when

- All checks and required tests pass.
