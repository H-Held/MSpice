# 055 - Run report as JSON and JUnit XML - Eval

## Setup

`cargo build --release --locked`. Netlists from 054 test data.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R4, R5 | positive | `lohuwika run rc_check_pass.cir --report json r.json` | exit 0, `r.json` validates against `report.schema.json`, `status` `ok` |
| C2 | R1, R4 | negative | `rc_check_fail.cir --report json r.json` | exit 3, `status` `failed`, failing entry has `result` `FAIL` |
| C3 | R2 | positive | `rc_check_pass.cir --report junit r.xml` | well-formed XML, `tests="1" failures="0"` |
| C4 | R2, R4 | negative | `rc_check_fail.cir --report junit r.xml` | exit 3, one `<failure message="value ... outside [...]"/>` |
| C5 | R2, R4 | negative | broken netlist, `--report junit r.xml` | exit 1, testcase `simulation` with `<error message="E....` |
| C6 | R3 | positive | both options in one call | both files exist and agree on values |
| C7 | - | negative | `--report yaml x` | exit 2, `error E1010: unknown report format 'yaml'; known: json, junit` |
| C8 | - | negative | `--report json /nonexistent/dir/r.json` | exit 1, `error E1011: cannot write report ...`, CSV on stdout still complete |
| C9 | - | negative | netlist with `<`, `&`, `"` in check name or path | XML still well-formed (parser test) |
| C10 | - | positive | clippy as in 054 | exit 0 |
| C11 | R3 | negative | `--report json a.json --report junit a.json` | exit 2, `error E1014: --report path a.json given twice`, no file written |
| C12 | R5 | negative | validate a report without `status` against schema | validation fails |

## Required tests

- `all`

## Done when

- All checks pass, docs and schema exist.
