# 142 - Summary

- Result: done. Run report 1.1: every entry of `measurements` has `time` (s, full precision, or `null`), meaning per function as R2. Schema `docs/api/report.schema.json` 1.1, docs `docs/api/report.md` (meaning table, version history). Text table, CSV, JUnit and all values unchanged.
- Merged into: dev
- Version impact: Y
- Last complete progress: none (one session, no `PROGRESS.md`)

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | `Outcome` (`lohuwika-spice::measure`) gets public field `time: Option<f64>`; `compute` returns value and time together | time from the same computation as the value (same window, same interpolation) |
| 2026-12-14 | R2 as written. `max`/`min`: first window point with exactly the value; window ends are interpolated points, so a max at a window end gets that end time | rd: "interpolated as the value itself is" |
| 2026-12-14 | value not finite also gives `time` `null` | R2: value `null` -> `time` `null` |
| 2026-12-14 | schema only 1.1 (enum `["1.1"]`, `time` required); 1.0 in version history of `report.md` | C4; `lohuwika report` still reads 1.0 files (checks only that `report_version` exists) |
| 2026-12-14 | test change commit before the code commit | own commit for the test change; c1 fails between the two commits |

## Rejected approaches

- Second search for the time after the value: could differ from the value's interpolation.
- Schema for 1.0 and 1.1 (`if`/`then`): test validator does not support it; C4 wants `time` required.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 1345 passed, 0 failed, 5 ignored |
| `cargo test -p lohuwika-cli --test report` | 18 passed (055 C1 to C12, 142 C1 to C5) |
| `cargo test -p lohuwika-spice --lib measure` | 7 passed |
| `cargo fmt --all --check`; clippy (Rust 1.100, Docker, Linux) | pass |

Eval: C1 `report_version` `1.1`, all 7 entries of `times.cir` have `time`. C2 `find` 1 ms = `at`; `max` 2 ms; `min` flat window 4.2 ms (window start); `trig/targ` 1.5 ms, between samples 1.5005 ms (= trig 0.5 ms + value); `avg` `null`. C3 `targ not reached`: value and time `null`. C4 valid; without `time`: `$.measurements[1]: required 'time' missing`; version `1.0` and time as text rejected. C5 table exact, same with and without `--report`.

Against the `dev` binary (`983d250`), 14 netlists with `.meas`: CSV, stderr and exit code, JUnit (without `time` attribute), JSON (without `time`, `report_version`, `duration_ms`) byte-identical.

Manual negative check (mutations of `measure.rs`): trig/targ time = trig time, max/min last point, `find` time `null`: `t142_c2` fails; undefined value with time 0: `t142_c3` fails.

## Test changes

- TC-142-1: `c1_passing_run_json_validates` expects `report_version` `"1.1"` instead of `"1.0"`. Row in `docs/TEST_CHANGES.md`, trailer on its commit, board row at merge.
- No test change: unit test helper `outcome()` in `crates/lohuwika-cli/src/report.rs` sets the new field `time: None` (compile only).

## Not verified, open points

- Windows build and tests: only in CI.
- `Outcome` has a new public field: struct literals outside the workspace must add `time`.
