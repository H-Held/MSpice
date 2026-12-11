# 131 - Ferrite bead: libcheck accepts 0 Hz in `z_vs_frequency`, the engine rejects it - Eval

## Setup

Commands from `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | all | positive | positive tests of "Edge cases and errors" in `rd.md` | pass |
| C2 | all | negative | negative tests of "Edge cases and errors" in `rd.md` | pass with exact code and message; fail on `dev` before the fix |
| C3 | all | positive | all commands in `docs/TESTING.md` | pass |

## Required tests

- all

## Done when

- All checks and required tests pass.
