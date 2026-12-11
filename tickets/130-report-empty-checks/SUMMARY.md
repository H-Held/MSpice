# 130 - Summary

## Result

- `--checks ""`, `--checks ","` (any list without a name): usage error, exit 2,
  `mspice: error: option --checks needs at least one name or pattern`, no PDF
  (R1). Was E1306 `all excluded`.
- `[report] checks = []` in the project file: E1306 says
  `report selects no check (empty check list)` instead of `(all excluded)`.
- `docs/api/report.md`: option table and E1306 row.

## Tests

- New: `empty_checks_option_is_a_usage_error` (`""`, `","`, `" , "`: exact
  text, exit 2, no PDF; `--checks v_tau` still selects one check),
  `empty_checks_in_project_gives_e1306_empty_list`.
- `cargo test --release -p mspice-cli --test pdf_report`: 25 passed.
- Full run: see below.

## Decisions

- 2026-12-11: usage error instead of "select nothing": an empty selection
  cannot make a report, and exit 2 tells the user the command line is wrong.
- 2026-12-11: `--exclude ""` stays allowed (empty exclude list = nothing
  excluded; overrides `[report] exclude`), so no change there.
- 2026-12-11: `[report] checks = []` gets the same misleading text; fixed
  with its own E1306 reason (small extension, same code, exit 1 unchanged).

## Test changes

- none.

## Version impact

- Z.
