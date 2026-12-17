# 175 - `run -o`: streamed CSV keeps mode and links of the output file - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `out.csv` mode 600 with a hard link, `run -o out.csv` | mode 600, 2 links, CSV as 161 |
| C2 | R1 | negative | the same on `dev` after 161 | mode 644, 1 link |
| C3 | R2 | positive | run that fails in the middle (`--max-steps`), existing `out.csv` | as documented |
| C4 | R3 | positive | Ctrl+C (SIGINT) during a long streamed run | no `out.csv.part-*` |
| C5 | R4 | positive | suite50 `same` against 161 | 50 of 50 |

## Required tests

- all
