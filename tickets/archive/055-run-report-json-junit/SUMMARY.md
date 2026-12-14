# 055 - Summary

- Result: done. `lohuwika run --report json|junit <file>` (repeatable), also
  on failed checks and errors; schema `docs/api/report.schema.json`, docs
  `docs/api/report.md`; codes E1010 to E1014.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`75696ff`),
  replaced by this summary.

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
- 2026-12-09: E1010 and E1014 written as `lohuwika: error E10nn: ...` plus the
  usage hint (like other usage errors).
- 2026-12-09: JSON Schema validated in the test by a small validator of the
  keywords the schema uses (no new crate); C12 shows it rejects a report
  without `status`.

## Tests

CI run 48414820746: fmt + clippy + test on ubuntu-latest and
windows-latest, cargo deny: success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 864 passed, 4 ignored |
| `cargo test -p lohuwika-cli --test report` | 12 passed (C1 to C12) |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

Manual negative check: `&` not escaped (C9 fails), status of exit 3 as
`ok` (C2 fails), failure counter not raised (C4 fails).

C9 on Windows: `<`, `>`, `"` are not allowed in file names, so the path has
`&` and `'`, the check name has `&<"`.

## Test changes

None.

## Open points

- Assumptions to confirm by Henry: E1012/E1013 for errors without own code;
  E1001 also in `errors`; `result` `-` for unchecked measurements.
- 056 and 071 can start.
