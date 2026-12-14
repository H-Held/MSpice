# 096 - PDF report with chosen checks and automatic regeneration - Eval

## Setup

`cargo build --release --locked`. Test project: an example from `examples/`
with at least 3 `.check` lines, run once with `lohuwika run`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika report <example> --pdf out.pdf --date 2026-01-01T00:00:00Z` | exit 0; PDF opens (`pdfinfo` or a Rust PDF parser in the test): page size A4, fonts embedded, summary table names every check with PASS/FAIL |
| C2 | R1 | negative | same with `--pdf` into a read-only folder | exit 1, `error E1301: cannot write report '...': ...`, no file created |
| C3 | R2 | positive | config `checks = ["vout_*"]` | PDF holds only checks starting with `vout_` |
| C4 | R2 | negative | config `checks = ["nope_*"]` | exit 1, `error E1300: report check pattern 'nope_*' matches no check` |
| C5 | R2 | positive | `--checks a,b --exclude b` | only `a`; notice `notice: check 'b' excluded` |
| C6 | R3 | positive | project with run results and `layout kelvin` JSON | title page lists both sources with file name |
| C7 | R3 | negative | project without any results | exit 1, `error E1302: no check results found; run the project first` |
| C8 | R4 | positive | `--list-checks` | sorted names with source, exit 0 |
| C9 | R5 | positive | `--watch`, then change a `.check` limit in the netlist and rerun | new PDF within 2 s after the change; line `report: regenerated ...` |
| C10 | R5 | negative | `--watch`, then make the netlist invalid | old PDF unchanged (hash equal), line `report: regeneration failed: ...`, process still running |
| C11 | R6 | positive | two runs with the same `--date` | files byte-identical |
| C12 | R6 | negative | two runs, one check limit changed | files differ |
| C13 | R7 | positive | link check `docs/api/report.md` | all links valid |
| C14 | R7 | negative | temp copy with one broken link | link check fails and names it |
| C15 | - | positive | `cargo deny check` | exit 0 with the new dependencies |
| C16 | R4 | negative | `--list-checks` on a project without results | exit 1, `error E1302: no check results found; run the project first` |

## Required tests

- `all`

## Done when

- All checks pass; new dependencies in THIRD_PARTY.md; CHANGELOG entry (Y).
