# 141 - Summary

## Result

- `lohuwika test <project> [--test <name>]... [--json] [-o <csv>]` (R2, R3).
  Project resolved by `pdf_report/project.rs` `load` (module now
  `pub(crate)`, `lohuwika report` unchanged). Code:
  `crates/lohuwika-cli/src/test_cmd.rs`; dispatch and help in `lib.rs`.
- `[[tests]]` keys `name`, `run = { analysis = "tran", stop }`, `expect`
  (`probe` `v()`/`i()`, `at` or `over`, `min`/`max`), units with SI prefixes
  (R4). Check semantics, text lines, JSON test report 1.0, `-o`, exit codes
  as rd (R5 to R9). Codes E1440 to E1443 (R10).
- Spec `docs/api/test.md` (R1), linked from `docs/api/measurements.md` and
  `docs/TASKS.md` (INT-09 in progress, `[[tests]]` and `lohuwika test` done).
- Tests `crates/lohuwika-cli/tests/test_cmd.rs` (27), fixtures
  `crates/lohuwika-cli/tests/fixtures/test_cmd/` (R11).
- Version impact: Y.

## Tests

- `cargo test --workspace --release --locked -- --skip speed_medium --skip
  speed_slow`: 1369 passed, 0 failed, 5 ignored.
- `--test test_cmd`: 27 passed. `--test pdf_report`: 26 passed. `--test
  report`: 13 passed. `code_table_is_sorted_and_complete`: ok (libformat
  table unchanged; CLI codes live in `docs/api/*.md` tables).
- clippy Rust 1.100 (Docker, `-D warnings`): 0. `cargo fmt --all --check`: ok.
- Not checked locally: Windows, macOS (CI).

## Test changes

None. No expected value of an existing test changed.

## Decisions

- Each test simulates the netlist on its own; `run.stop` replaces the `.tran`
  stop, step and tolerances stay from `.tran`/`.options`; `.meas`/`.check`
  not evaluated. Reason: tests may have different stops. Sharing one run per
  equal `stop` is a later optimisation.
- Units by the part library parser (`units::parse_quantity`): case-sensitive
  SI prefixes (`m` milli, `M` mega), unit required. Rd said "as in netlist
  values"; SPICE `M` = milli clashes with `1 MV`. Documented.
  Henry confirmed 2026-12-15 (mail to Dennis).
- `over = "0..5 s"`: bare number before `..` takes the unit of `t2`
  (example in `KICAD_FORK.md` section 8 and Studio's `TEST_RUNNER.md`).
- Eval C8 `i(R1)`: resistors have no current column in `lohuwika run` (only
  V sources and inductors). Fixture uses `i(V1)` in `mA`; `i(R1)` is E1442.
- Eval C19: all tests share the project netlist, so a netlist error hits
  every test (tested, code of `run`: E1012). Per-test case: simulation failure
  that depends on `stop` (diode driven to 100 V fails at 1.08 ms; stop 0.5 ms
  tests run), E1013 with the text of `run`.
- Stderr of the new codes: `lohuwika: error <code> <text>` (no colon after
  the code, as rd texts). E1441/E1443 add the usage hint like other exit-2
  errors. E1303 printed exactly as `lohuwika report` (C5).
- No project file (netlist without sidecar): E1303 `no project file
  (*.lohuwika.toml)`. Tests without `netlist` key: E1304 `no netlist; [[tests]]
  need the key netlist`.
- Text output: value 3, time 6 significant digits (C12 `0.632 V at 0.001 s`);
  JSON full precision, one line, keys in spec order.
- `over` checks samples; window without sample checks the value at `t1`.
  Extra E1440 problems: `min is greater than max`, empty `expect`, missing
  `run`/`stop`/`expect`, bad probe syntax.
  Henry confirmed 2026-12-15 (mail to Dennis): `min` greater than `max` stays an error.
- C21: one fixture `negative/<code>_*.lohuwika.toml` per code with header
  `# args`, `# exit`, `# stderr`/`# stdout`; `negative_fixtures` runs them all,
  `c21_*` shows a removed fixture is found.

## For studio#019

- No `--threads` yet (008): passing it is exit 2 `unknown option`.
- Exit 1 with status `error` still prints a valid JSON report; its `message`
  beats the last stderr line.
- Exit 2: last stderr line is the hint `Run 'lohuwika --help' for usage.`;
  the error is the line before.
- `failure` is `null` (not missing) for `pass`/`error`; `duration_ms` always
  set; `failure.time` always a number for `fail`.
- Probes only `v()`/`i()`, units `V`/`A`; `fan.speed` is E1440.
- Names `lohuwika test`, `*.lohuwika.toml` (old `.mspice.toml` still found).

## Eval

C1 to C24 pass (C8 with `i(V1)` instead of `i(R1)`; C19 per-test case as a
simulation failure, see Decisions). C24: `report`, `pdf_report`, `cli` and all
`run` tests unchanged and pass.
