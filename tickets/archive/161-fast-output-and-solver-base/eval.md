# 161 - Faster CSV and general solver, same bytes - Eval

## Setup

`cargo build --release --locked`, once on Base and once on the ticket branch.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | run every `scripts/bench/suite50/netlists/*.cir` with both binaries, compare SHA-256 of the CSV | 50 of 50 equal |
| C2 | R1 | negative | change one digit in one CSV, run the same comparison | comparison names this file and fails |
| C3 | R2 | positive | five netlists with `--threads 1`, `2`, `4`, `12`, `auto` | equal SHA-256 |
| C4 | R2 | negative | `lohuwika run --threads 0 x.cir -o out.csv` | exit 2, `lohuwika: error: option --threads needs a positive integer or 'auto'`, no `out.csv` |
| C5 | R3 | positive | `lohuwika run --timing x.cir -o out.csv` | last stderr line is valid JSON with all keys of `docs/api/timing.md` |
| C6 | R3 | negative | the same without `--timing` | stderr has no JSON line, CSV equal |
| C7 | R4 | positive | suite tool, 5 runs, long class | geometric mean at least 2.0, none below 0.95 |
| C8 | R4 | negative | suite tool with Base as both binaries | factor 1.0 within 5 %, C7 would fail |
| C9 | R5 | positive | follow the README on a clean checkout | suite runs |
| C10 | R2 | negative | output to a path in a folder that does not exist | exit 1 within 10 s, error text of Base |

## Required tests

- all

## Done when

- All checks and required tests pass.
