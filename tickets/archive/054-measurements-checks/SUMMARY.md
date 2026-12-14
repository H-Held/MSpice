# 054 - Summary

- Result: done. `.meas tran` (`max`, `min`, `avg`, `rms`, `pp`, `integ`,
  `find`, `trig`/`targ`, `duty`) and `.check` in the netlist; table on
  standard error, exit code 3 and `error E1001` on a failed check; CSV
  unchanged. Codes E1000 to E1004, `docs/api/measurements.md`.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`9b22278`),
  replaced by this summary.

## Decisions and assumptions

- 2026-12-09: evaluation in `lohuwika-spice` (module `measure`), not in
  `lohuwika-core`: it needs the parsed directives and only reads `SimResult`.
- 2026-12-09: curves are straight lines between samples (like a CSV plot):
  window ends, `find` and crossings interpolated; `rms` integrates the square
  of each straight segment exactly.
- 2026-12-09: `rise=<n>`: segment from below `val` to at least `val`; `fall`
  the mirror; `cross` both. `trig`/`targ` search the whole `.tran` range (the
  ticket gives them no `from`/`to`).
- 2026-12-09: `duty`: between the first and the last rise through `val` in
  the window; fewer than 2 rises: undefined, reason `period not reached
  (fewer than 2 rises)` (C8 wants `not reached`).
- 2026-12-09: `i(<element>)`: the currents of the CSV (V, L, B, LED) and
  resistors as `(v(a) - v(b)) / R`. Other currents (e.g. capacitor): E1000
  `unknown signal` (documented).
- 2026-12-09: one `.check` per measurement; a second is E1002 `checked twice
  (lines a, b)`. `min` above `max`: E1002. Bounds included.
- 2026-12-09: error lines keep the importer form `<file>:<line>: error
  E1000: ...`; E1002 also has `(line <n>)` as the ticket says.
- 2026-12-09: table with 6 significant digits, columns padded, separator
  ` | `; warnings before the table; no table without `.meas`.

## Tests

CI run 48383393672: fmt + clippy + test on ubuntu-latest and
windows-latest, cargo deny: success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 839 passed, 4 ignored |
| `cargo test -p lohuwika-cli --test measure` | 16 passed (C1 to C20) |
| `cargo test -p lohuwika-spice --lib measure` | 6 passed |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

Eval: C1 `vmax` 5 V; C3 3.1606 V (5 (1 - 1/e) = 3.1606); C5 2.1972 ms
(ln 9 ms = 2.1972 ms); C7 25.0 %; C14 and C18 CSV byte-identical; all
others as in `eval.md`.

Manual negative check: four changes of `measure.rs` (crossing time at the
segment start, `avg` without division, `min` bound exclusive, duty high
time without crossing time) each make tests fail. The two that the CLI
tests missed (1 ns edges, 10 µs steps stay within the tolerance) are now
caught by the new unit test `duty_of_a_triangle_uses_the_crossing_times`
and `crossings_count_by_direction`.

## Test changes

None.

## Open points

- Assumptions to confirm by Henry: `i(...)` only for V, L, B, LED and
  resistors; one `.check` per measurement; `trig`/`targ` over the whole
  `.tran` range.
- 055 (report files) can start.
