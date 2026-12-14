# 044 - Golden test Linux list - Eval

## Setup

Linux or WSL: `cargo test --release --locked -p lohuwika-core --test golden`.
Windows GNU with MSYS2 linker (see `docs/TESTING.md`) for C5.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | golden test on Linux | pass; output lists the 4 cases with their error |
| C2 | R2 | negative | temporary copy: ceiling of `correctness_led_ladder1` 4e-7 | fails, names the case and its error |
| C3 | R2 | negative | temporary copy: golden value of `correctness_led_ladder1` replaced by the Linux result | fails with `golden case correctness_led_ladder1 now matches; remove it from the Linux list (LoHuWiKa#044)` |
| C4 | R3 | negative | temporary copy: one other case off by 1e-8 | fails as before |
| C5 | R3 | positive | golden test on Windows GNU | pass, no list used (73 of 73 with 1e-9) |
| C6 | R5 | positive | CI on the ticket branch | `fmt + clippy + test (ubuntu-latest)` green |
| C7 | R4 | positive | grep `TC-044-1` | found in test comment, `docs/TEST_CHANGES.md`, `SUMMARY.md`, board, commit |

## Required tests

- all.

## Done when

- All checks pass on Linux and Windows.
