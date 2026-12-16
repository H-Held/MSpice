# 168 - Tests: sporadic co-simulation failure on Windows, path with spaces - Eval

## Setup

Windows and Linux. `cargo test --release -p lohuwika-cli --test cosim --no-run`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `close_without_bye` tests 200 times on Windows, 200 times on Linux | 0 failures |
| C2 | R1 | negative | the same on Base, Windows, 40 times | at least one failure with `connection lost while waiting for a reply` |
| C3 | R1, R2 | negative | test build that reports E1023 instead of E1028 | test fails |
| C4 | R3 | positive | `cargo test --release -p lohuwika-cli --test interference` in `C:/tmp/a b/repo` | all pass |
| C5 | R3 | negative | the same on Base | failures with the cut path |

## Required tests

- all

## Done when

- All checks and required tests pass.
