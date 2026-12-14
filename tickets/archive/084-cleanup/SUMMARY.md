# 084 - Summary

- Result: done. Review of 045, 032, 036, 046, 054: 52 findings, 15
  refactors without behaviour change, 11 new tests; 9 bugs in new tickets
  087 to 091.
- Merged into: `dev`
- Version impact: none
- Base commit: `06bc718`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`97fefbb`), replaced by this summary.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| T1 | `lohuwika-trace/src/redact.rs` | bug | `Authorization...` string values never redacted (`take(12)`, word has 13) | new ticket 087 |
| T2 | `lohuwika-trace/src/redact.rs` | bug | home path replaced inside other paths (`/tmp/home/al/x` -> `/tmp~/x`) | new ticket 087 |
| T3 | `lohuwika-cli/src/trace_cmd.rs` | bug | record `detail` from any `--detail summary`, layout uses the last | new ticket 088 |
| T4 | `lohuwika-cli/src/trace_cmd.rs` | bug | `--version x` recorded as tool `version` though dispatch fails | new ticket 088 |
| T5 | `lohuwika-cli/src/trace_cmd.rs` | bug | `result_bytes` from lossy UTF-8 text with `store_results` | new ticket 088 |
| T6 | `lohuwika-trace/src/lib.rs` | duplication | write error text built in two places | fixed: `write_error` |
| T7 | `lohuwika-trace/src/lib.rs` | duplication | "on and not failed" check three times | fixed: `active()` |
| T8 | `lohuwika-cli/src/trace_cmd.rs` | duplication | `grew_above` filter repeats the inner checks | kept: the filter makes the intent readable, cost is tiny |
| T9 | `lohuwika-trace/src/stats.rs` | duplication | two identical map builds in `compare` | fixed: `stats_by_tool` |
| T10 | `lohuwika-trace/src/stats.rs` | naming | `ms_text` also formats seconds and byte medians | fixed: `decimal_text` |
| T11 | `lohuwika-trace/src/stats.rs` | other | comments say "closer than"/"less than 60 s", code and spec: at most | fixed: comments |
| T12 | `lohuwika-trace/src/lib.rs` | other | doc of `file()` says "if on" | fixed: doc |
| T13 | `lohuwika-trace/tests/common/mod.rs` | other | doc of `sized` names parameters that do not exist | fixed: doc |
| T14 | `lohuwika-trace/tests/off_alloc.rs` | duplication | own scratch dir instead of `common` | kept: that test runs in its own process with its own allocator; changing it is a test change for no gain |
| T15 | trace tests | missing test | growth from 0 with `--fail-above`; repeat at exactly 60 s; `--trace=<dir>` | fixed: 3 new tests. Kept for 087/088: redaction prefixes, record fields. Kept: oversize record and day rotation (need a time seam) |
| L1 | `lohuwika-layout/src/lib.rs` | bug | unchanged board not `same` in `--compare` (baseline rounded, now not) | new ticket 089 |
| L2 | `lohuwika-layout/src/lib.rs` | bug | numbers in keyless lists not compared | new ticket 089 |
| L3 | `lohuwika-layout/src/lib.rs` | bug | `--detail summary` does not cut nested lists | new ticket 089 |
| L4 | `lohuwika-layout/src/lib.rs` | duplication | common output fields inserted twice | fixed: `with_body` |
| L5 | `lohuwika-layout/src/lib.rs` | duplication | E0706 for `info` built by hand next to `usage` | fixed |
| L6 | `lohuwika-layout/src/lib.rs` | dead code | `both_int` guard repeats its pattern | fixed |
| L7 | `lohuwika-layout/src/board.rs` | duplication | `segment` and `arc` build `Track` the same way | fixed: `track()` |
| L8 | `lohuwika-cli/src/layout_cmd.rs` | duplication | 7 copies of the option value match | fixed: one arm |
| L9 | `lohuwika-layout/src/config.rs` | unclear structure | `[dc]` lower limit chosen by a second compare | fixed: `(slot, min, what)` |
| L10 | `lohuwika-layout/src/config.rs`, `geom.rs`, `sexpr.rs` | naming | `TOOL_SECTIONS` only lists entry tools; `hypot` in doc does not exist; lossy UTF-8 on a `&str` slice | fixed: `ENTRY_TOOLS`, doc, `text[pos..end]` |
| L11 | `lohuwika-layout/src/sexpr.rs` | dead code | `Sx::has_atom` only used by its test | kept: public API |
| L12 | layout tests | missing test | E0708 had no test | fixed: `baseline_that_cannot_be_written_is_e0708` |
| L13 | layout tests | missing test | `--save-baseline` with `--compare`, `better`/`worse`, baseline 0 | kept for 089 (same code) |
| L14 | layout tests | missing test | outlines from arcs, circles, polygons, footprints; stackup thickness; rule areas in `info` | kept: needs new fixtures, next cleanup or a test ticket |
| L15 | `lohuwika-layout/tests/doc.rs` | duplication | three code scanners | fixed: `codes(dirs, prefix)`, same dirs and assertions |
| D1 | `lohuwika-layout/src/dc/mod.rs` | bug | via inside a pad joins no layers (pad overwrites the land): E0900 | new ticket 090 |
| D2 | `lohuwika-layout/src/field/mod.rs` | bug | zone outlines on `F&B.Cu`/`*.Cu` missing in the viewer | new ticket 091 |
| D3 | `lohuwika-layout/src/field/mod.rs` | bug | `results.pads` lists area ports | new ticket 091 (decision Henry) |
| D4 | `lohuwika-layout/src/dc/raster.rs` | bug | two-nets warning counts paint events | new ticket 090 |
| D5 | `lohuwika-layout/src/dc/mod.rs` | duplication | `range_of` copies `Grid::range` | fixed: `Grid::range` `pub(crate)` |
| D6 | `lohuwika-spice/src/measure.rs` | unclear structure | `duty` builds a dummy `Edge`, rescans for each rise (quadratic) | fixed: `crossings()` iterator |
| D7 | `lohuwika-spice/src/measure.rs` | dead code | `reason = None` block never changes anything | fixed |
| D8 | `lohuwika-layout/src/dc/mod.rs` | unclear structure | `paint()` returns `Result` but never fails | fixed |
| D9 | `lohuwika-layout/src/dc/mod.rs` | naming | edge direction as magic `u8` 0/1/2 | fixed: `enum Face` |
| D10 | `dc/mod.rs`, `field/mod.rs` | duplication | same current comparator three times | fixed: `by_abs_current` |
| D11 | `dc/mod.rs`, `field/mod.rs` | duplication | two `write_file` differing only in the code | fixed: `write_coded` |
| D12 | `lohuwika-layout/src/dc/raster.rs` | dead code | `pad_names`, unused return values of `paint`/`paint_point` | kept: public API |
| D13 | `lohuwika-spice/src/import/measure.rs` | dead code | `c.name.clone_from(&name)` | fixed |
| D14 | `lohuwika-spice/src/import/measure.rs` | duplication | `get` and unit choice repeated | fixed: `get`, `unit_of` |
| D15 | `lohuwika-layout/src/field/viewer.js` | duplication | cell index to layer/column/row four times | fixed: `cellXY` |
| D16 | `lohuwika-cli/tests/measure.rs` | missing test | `simulation_error_prints_no_table` stops at E1000, no real simulation failure test | fixed: new `failed_simulation_prints_no_table`; old test kept (still a valid E1000 check, renaming is a test change) |
| D17 | dc tests | missing test | E0904; warnings; fixed-voltage source; via in pad | fixed: E0904 test. Via in pad: 090. Kept: warnings and voltage source for the next cleanup |
| D18 | field tests | missing test | E0942 for `--png-dir`; `--ref-net` over config; zones; area ports | fixed: 2 tests. Zones, ports: 091 |
| D19 | measurement tests | missing test | `v(a,b)`, `i(<source>)`, `.measure`, upper case, `integ` units, `rms`, `pp`, `min`, `fall`, `cross` through the CLI | fixed: 2 tests |
| D20 | measurement tests | missing test | `checked twice`; `from` before `tstart` | fixed: 1 test. Kept: `value not finite` (no netlist found that gives it) |

No duplicate tests found.

## Tests

CI run 48411539745: fmt + clippy + test on ubuntu-latest and
windows-latest, cargo deny: success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 850 passed, 4 ignored (base: 839; 11 new tests) |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

C4: the negative tests of 045, 032, 036, 046, 054 pass unchanged (same codes
and texts). C7: no expected value, tolerance, skip or golden file changed;
only new tests and the test helper `codes()` in `doc.rs` (same assertions).

## Test changes

None (no test merged or removed).

## Skipped files

None: no other ticket was locked.

## For the next cleanup

- Kept items T8, T14, L11, L14, D12, D17 (warnings, voltage source), D20
  (`value not finite`), T15 (oversize record, day rotation).
