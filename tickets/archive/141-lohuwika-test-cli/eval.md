# 141 - `lohuwika test`: run the `[[tests]]` of a project, JSON test report 1.0 - Eval

## Setup

```sh
cargo build --release -p lohuwika-cli
```

Fixture `crates/lohuwika-cli/tests/fixtures/test_cmd/rc.lohuwika.toml` (R11):
RC low pass, step 0 V to 1 V at t = 0, tau = 1 ms, `stop = "5 ms"`. Tests:
`settles` (`v(out)`, `over = "4 ms..5 ms"`, `min = "0.98 V"`) and
`too fast` (`v(out)`, `at = "1 ms"`, `min = "0.9 V"`; true value 0.632 V).
Further fixtures per check below, each a copy with one change.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | open `docs/api/test.md` | has sections command line, `[[tests]]` keys, text output, JSON 1.0, exit codes, codes E1440 to E1443; says INT-09 may add `[[tests]]` keys, must not change or remove them; every relative link resolves |
| C2 | R1 | negative | copy of `docs/api/test.md` with one link changed to a missing file, run the repo link check | link check reports exactly that link |
| C3 | R2, R3 | positive | `lohuwika test rc.lohuwika.toml` | runs `settles`, then `too fast`; exit 3 |
| C4 | R2 | positive | `lohuwika test <fixture dir>` (one project file) | same output as C3 |
| C5 | R2 | negative | directory with two `*.lohuwika.toml` | exit 1, same code and text as `lohuwika report` for this case |
| C6 | R3 | positive | `--test settles` | only `settles` runs, exit 0 |
| C7 | R3 | negative | `--test nope` | exit 2, stderr `E1441 unknown test 'nope'`, no simulation started, no file written |
| C8 | R4 | positive | fixture with `at`, `over`, `min`, `max`, `i(R1)` in `A`, `ms`/`mV` prefixes | all parse, exit 0 or 3 as expected per check |
| C9 | R4 | negative | one fixture each: no `name`; name twice; unknown key `foo`; `analysis = "ac"`; `at` and `over`; neither; no `min`/`max`; `min = "0.98"`; `min = "0.98 A"` on `v(out)`; `over = "5 ms..4 ms"`; `at = "9 ms"` | each: exit 1, stderr `E1440 invalid test in <file> line <n>: <problem>` with the right line, no test runs |
| C10 | R5 | positive | `--json` on rc fixture | `too fast`: `failure.check` `v(out) min`, `time` 0.001, `value` 0.632 ± 0.005, `unit` `V`; fixture with `over` band left first at 2 ms: `time` = first sample >= 2 ms outside the band |
| C11 | R5 | negative | test with two failing expect entries | only the first entry in file order is reported |
| C12 | R6 | positive | text run of C3 | lines `PASS settles (<ms> ms)`, `FAIL too fast: v(out) min = 0.632 V at 0.001 s (<ms> ms)`, last line `1 passed, 1 failed, 0 errors` |
| C13 | R6 | negative | probe `v(nonode)` in text mode | line `ERROR <name>: E1442 unknown probe 'v(nonode)' in test '<name>'`, other tests still listed |
| C14 | R7 | positive | `--json` on C3 | stdout parses as JSON, `test_report_version` `"1.0"`, 2 entries, `failure` `null` for `settles`, nothing else on stdout |
| C15 | R7 | negative | `--json` with probe `v(nonode)` | entry `status` `error`, `message` starts with `E1442`, no `failure` object; stdout still valid JSON |
| C16 | R8 | positive | `--test settles -o out.csv` | `out.csv` written, header and columns equal to `lohuwika run -o` on the same netlist |
| C17 | R8 | negative | `-o out.csv` without `--test`; with two `--test` | exit 2, stderr `E1443 -o needs exactly one --test`, `out.csv` not created; existing `out.csv` byte-identical after a test with status `error` |
| C18 | R9 | positive | all pass / one fail / no `[[tests]]` | exit 0 / 3 / 0 (text `no [[tests]] in <file>`, JSON `tests: []`) |
| C19 | R9 | negative | three tests, second with a netlist error | exit 1; first and third have `pass` or `fail`; second `error` with the code of `lohuwika run` |
| C20 | R10 | positive | code table tests of the repo | list E1440 to E1443 with `explain` text |
| C21 | R10 | negative | remove the fixture of E1442 in a temp copy | the "every code has a negative test" check fails |
| C22 | R11 | positive | `cargo test --release -p lohuwika-cli --test test_cmd` | all pass |
| C23 | R11 | negative | change `min = "0.9 V"` in `too fast` to `min = "0.6 V"` in a temp copy | the test asserting `fail` for `too fast` fails |
| C24 | out of scope | negative | `lohuwika report` and `lohuwika run` tests | unchanged and pass |

## Required tests

- `cargo test --release -p lohuwika-cli --test test_cmd`
- `cargo test --release -p lohuwika-cli --test pdf_report`
- code table tests (`code_table_is_sorted_and_complete` and the CLI codes tests)

## Done when

- All checks and required tests pass, plus all fast tests.
- `docs/TASKS.md` INT-09: `[[tests]]` and `lohuwika test` done by 141, rest open.
- `CHANGELOG.md` entry, impact Y.
