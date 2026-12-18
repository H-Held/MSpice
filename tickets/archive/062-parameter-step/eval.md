# 062 - Parameter step `.step` - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | RC, `.step param R 1k 3k 1k` | 3 steps, column `step` 1..3, `R` column 1000/2000/3000, τ per step matches R·C ±1 % |
| C2 | R1 | positive | `list 1k 4.7k` and `dec` variant | step counts 2 and as computed |
| C3 | R1 | positive | 2 nested `.step` (2 × 3) | 6 runs |
| C4 | R3 | negative | (if 054 merged) `.check` fails only in step 2 | exit 3, table marks step 2 `FAIL` |
| C5 | R4 | positive | `--jobs 4` vs `--jobs 1` | CSV byte-identical |
| C6 | - | negative | step over 20 000 values | exit 1, `error E1050: .step gives 20000 runs, limit 10000`, no CSV |
| C7 | R1 | negative | `.step param X ...` without `.param X` | exit 1, `E1051` |
| C8 | - | negative | step value that makes circuit non-convergent | other steps in CSV, row with error, exit 1 |
| C9 | R2 | negative | netlist without `.step` | CSV has no `step` column, byte-identical to before |
| C10 | R3 | positive | (if 054 merged) all steps pass | exit 0, one table row per step |
| C11 | R4 | negative | `--jobs 0` | exit 2, `error E1052: --jobs needs 1 or more` |
| C12 | R5 | positive | 3 steps | 3 progress lines `step i/3: R=...` |
| C13 | R5 | negative | no `.step` | no progress line |

## Required tests

- `all`

## Done when

- All checks pass.
