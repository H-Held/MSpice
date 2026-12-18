# 206 - `.step`: run count overflows, wrong count for dec/oct - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | three lines `0 9007199254740991 1` | exit 1, E1050, no output |
| C2 | R1 | negative | `.step param R 1 1e31 1` | E1050, not E1053 |
| C3 | R2 | negative | `.step dec param R 1 1e6 3000` | text names 18001 |
| C4 | R1 | positive | `.step param R 1 10000 1` | 10000 runs |

## Required tests

- `all`

## Done when

- All checks pass on Linux and Windows CI.
