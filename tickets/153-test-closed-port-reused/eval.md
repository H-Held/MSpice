# 153 - Test helper `closed_port()`: port can go to a parallel test - Eval

## Setup

`cargo test --release --locked -p lohuwika-cli --test esp32_demo --test cosim`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | bind a listener to the port while the test holds it | bind fails |
| C2 | R2 | positive | connect to the port | connection refused |
| C3 | R3 | positive | `esp32_demo` and `cosim` | all pass, no expected value changed |

## Required tests

- C1 and C2 as tests, in addition to all fast tests. CI on all three systems.

## Done when

- All checks and required tests pass.
