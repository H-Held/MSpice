# 142 - Run report 1.1: time of each measurement - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run --report json` on a netlist with `find`, `max`, `trig/targ`, `avg` | `report_version` `"1.1"`, every measurement has `time` |
| C2 | R2 | positive | same netlist, known times | `find` time = `at`; `max` time = time of the peak (±1 sample step); `trig/targ` time = targ crossing (same interpolation as the value); `avg` time `null` |
| C3 | R2 | negative | `targ not reached` | value `null`, time `null` |
| C4 | R3 | positive | report validated against `report.schema.json` | valid; a report without `time` is invalid for 1.1 |
| C5 | R4 | positive | text table and JUnit of the 055 tests | unchanged |

## Required tests

- Fast test run of the workspace.

## Done when

- All checks pass.
