# 055 - Progress

Updated: 2026-12-09

## State

Code, tests and docs done; all tests pass locally. Next: CI, SUMMARY, merge.

Done:

- `crates/mspice-cli/src/report.rs` (new): formats, JSON object, JUnit
  writer with own attribute escaping, codes.
- `run_command`: option `--report <format> <file>` (repeatable); the run is
  now `simulate()` returning exit code, measurement outcomes and coded
  errors; reports written after the run. `measure_cmd::report` also returns
  the outcomes.
- `docs/api/report.md`, `docs/api/report.schema.json`, usage text,
  CHANGELOG, `crates/README.md`, ARCHITECTURE, link from `measurements.md`.
- Dev-dependency `roxmltree` 0.20.0 (MIT OR Apache-2.0, no dependencies) for
  the well-formed XML checks; entry in `THIRD_PARTY.md`.

## Decisions and assumptions

- 2026-12-09: E1012 (assumed) for netlist errors without own code (file not
  readable, invalid line) and E1013 (assumed) for a failed simulation or an
  unwritable `-o` CSV file, so every report error has a code (C5 wants
  `<error message="E....`). The ticket left E1012 and E1013 free; errors with
  own codes (E1000, E1002 to E1004) keep them.
- 2026-12-09: E1001 (`<n> of <m> checks failed`) is also an entry of
  `errors` when checks fail (status `failed`).
- 2026-12-09: `result` in JSON uses the table values `PASS`, `FAIL`, `-`;
  `value` and limits in full precision. JSON keys sorted (serde_json default).
- 2026-12-09: `duration_ms` = wall time from after the argument check to
  after the measurements (whole ms).
- 2026-12-09: JUnit: `classname` = suite name; error text of several
  diagnostics joined with `; `; no `.check`: `tests="0"`.
- 2026-12-09: E1011 does not stop the other report files; exit 1.
- 2026-12-09: E1010 and E1014 written as `mspice: error E10nn: ...` plus the
  usage hint (like other usage errors).
- 2026-12-09: JSON Schema validated in the test by a small validator of the
  keywords the schema uses (no new crate); C12 shows it rejects a report
  without `status`.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 864 passed, 4 ignored |
| `cargo test -p mspice-cli --test report` | 12 passed (C1 to C12) |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

Manual negative check: `&` not escaped (C9 fails), status of exit 3 as
`ok` (C2 fails), failure counter not raised (C4 fails).

C9 on Windows: `<`, `>`, `"` are not allowed in file names, so the path has
`&` and `'`, the check name has `&<"`.

## Test changes

None.

## Open questions

None.

## Next step

Push, CI, SUMMARY, merge. Then 056.
