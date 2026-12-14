# 056 - GitHub Action and Docker image for circuit tests in CI - Eval

## Setup

Linux machine or WSL with Docker. `cargo build --release --locked`. For action tests: `act` or a test repository fork; local binary via input `binary`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R3, R6 | positive | action with `binary: target/release/lohuwika`, glob `examples/ci/pass/*.cir` | step succeeds, output `failed` = 0, one `.xml` and one `.json` per netlist |
| C2 | R3, R6 | negative | glob over `examples/ci/` (pass + fail) | step fails, `failed` = 1, reports for all netlists exist |
| C3 | R2 | positive | action with a published `version` (after first release, else test against a local file server with the same layout) | checksum ok, run succeeds |
| C4 | R2 | negative | `SHA256SUMS` with wrong hash (local file server) | step fails, `lohuwika-action: checksum mismatch for ...`, `lohuwika` not executed |
| C5 | R1 | negative | glob `nothing/*.cir` | step fails, `lohuwika-action: no netlist matches 'nothing/*.cir'` |
| C6 | R4 | positive | `docker build -t lohuwika .` then `docker run --rm -v "$PWD:/w" -w /w lohuwika run examples/ci/pass/rc.cir` | exit 0, CSV on stdout |
| C7 | R4 | negative | same with failing netlist | container exit code 3 |
| C8 | R5 | positive | link check on `docs/ci.md` | all links valid |
| C9 | - | positive | `git diff --name-only origin/dev -- .github` | empty |
| C10 | R5 | positive | link check `docs/ci.md` | all links valid |
| C11 | R5 | negative | temp copy of `docs/ci.md` with one broken link, link check | check fails and names the link |

## Required tests

- `all`

## Done when

- All checks pass, no file under `.github/` changed.
