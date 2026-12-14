# 139 - Route: boards with more than 63 copper layers - Eval

## Setup

Commands from `docs/TESTING.md`. Test boards are made in the test from
`tests/fixtures/small.kicad_pcb` with extra `In<k>.Cu signal` rows.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | route and `check_board` on a 65-copper-layer board | E1360 with the exact text, exit 1, no output files; fails on `dev` before the fix (exit 3, unrouted nets) |
| C2 | R2 | positive | route `small`, `dense`, `four` with `--threads 1`; 32-layer board | output byte-identical to `dev`; 32-layer board reads |
| C3 | R1 | negative | 64 copper layers with a through via | behaviour of the decision, tested exactly |
| C4 | all | positive | all commands in `docs/TESTING.md` | pass |

## Required tests

- all

## Done when

- All checks and required tests pass.
