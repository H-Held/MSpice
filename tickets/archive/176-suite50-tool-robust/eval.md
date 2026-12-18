# 176 - suite50 tool: errors instead of a panic, `null` memory, no ignored options - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | compare with a test CSV that has one cell less in one row | exit 1, error names file and line, no panic |
| C2 | R1 | positive | compare two equal CSV files | exit 0 as before |
| C3 | R2 | positive | `case` with a timing line that has `"peak_rss_bytes":null` | no error, memory "unknown" |
| C4 | R3 | negative | `same ... --runs 3 ...`, `speed ... --threads 2 ...` | exit 2 with the usage text |
| C5 | R3 | positive | `same ... --threads 2 ...`, `speed ... --runs 3 ...` | as before |

## Required tests

- unit tests in the tool for C1, C3, C4
