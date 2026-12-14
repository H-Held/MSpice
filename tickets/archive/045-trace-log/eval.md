# 045 - Trace log - Eval

## Setup

`cargo build --release --locked --workspace`. Test tool in the test code that
returns answers of fixed size (1 KB, 100 KB) and an error.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | trace on, 3 calls of the test tool | 3 lines, all fields of R2, `seq` 1 to 3, `result_bytes` exact |
| C2 | R1 | negative | trace off, 1000 calls, counting allocator | no allocation from `lohuwika-trace` |
| C3 | R3 | negative | call with args `{"token":"abc123","path":"<home>/x"}` | file contains `<redacted>` and `~/x`; string `abc123` not in any file |
| C4 | R2 | positive | `store_results = true` | `result` field equals the answer |
| C5 | R4 | positive | `lohuwika --trace <dir> layout info <board>` (or any CLI command if 032 not on `dev`) | stderr `trace on: <file>`; file has the call |
| C6 | R5 | positive | stats on a fixture trace with 5 identical calls in 10 s and 3 equal errors | repeat listed with count 5; error loop listed; top 10 sorted by bytes |
| C7 | R6 | positive | compare fixture old/new, tool A +50 % | report shows +50 %, exit 0 |
| C8 | R6 | negative | same with `--fail-above 20` | exit 1, text names tool A and +50 % |
| C9 | R7 | positive | doc check `docs/api/trace.md` | rule for `detail`, paging, `truncated` present |
| C10 | edge | negative | trace dir read-only | warning `cannot write trace <path>: <reason>; trace off`; command result unchanged |
| C11 | edge | negative | trace file with one corrupt line | `skipped corrupt line <n> in <file>`; stats from the other lines |

## Required tests

- all tests of `lohuwika-trace` and `lohuwika-cli`.

## Done when

- All checks pass on Windows and Linux.
