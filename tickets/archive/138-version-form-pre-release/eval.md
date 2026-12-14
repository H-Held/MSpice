# 138 - Version tests: one pre-release rule in CLI and core - Eval

## Setup

Commands from `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `cargo test --release -p lohuwika-cli --test version` and `-p lohuwika-core --test core_version` | `1.0.0-rc-1`, `1.2.3-rc.1` accepted by both checkers |
| C2 | R2 | negative | same tests | `0.1.0-a..b`, `0.1.0-dev.` rejected by both with exact text; the CLI cases fail on `dev` before the fix |
| C3 | all | positive | all commands in `docs/TESTING.md` | pass |

## Required tests

- all

## Done when

- All checks and required tests pass.
