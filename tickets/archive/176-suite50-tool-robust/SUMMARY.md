# 176 - Summary

- Result: R1 to R3 met. The three findings of rd.md were still there after 162 (checked on
  `ccdc06f`): a short row panicked in `one_way`, a long row in `Line::range`;
  `"peak_rss_bytes":null` stopped `case`; `same --runs` and `speed --threads` were ignored.
- Merged into: `dev`
- Version impact: none (developer tool)
- Last complete progress: none, work done in one session.
- Base commit: `ccdc06f` (lock on `dev`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-18 | Three kinds of failure: usage (exit 2, usage text of the command after the error), run failed (exit 2, as before), CSV cannot be compared (exit 1) | R1 asks exit 1, R3 exit 2; the README already had "exit 1: a comparison failed" |
| 2026-12-18 | Any word with `--` is checked, also after the netlists and for `case` and `accuracy` | Otherwise an unknown option is taken as a netlist and fails later as a run |
| 2026-12-18 | A missing or unreadable CSV file is also exit 1 | It belongs to the comparison, like a bad row |
| 2026-12-18 | Only `peak_rss_bytes` may be `null`; `compute_s` and `samples` stay required | `docs/api/timing.md` allows `null` only for the memory |

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `compare` with one cell less in row 3: `...short.csv: line 3: 1 cells, the header has 2`, exit 1; test `a_short_or_long_row_is_an_error_with_its_line` (also a cell more) |
| C2 | pass: `compare ref.csv ref.csv`: exit 0, `v(a),0e0,0e0` |
| C3 | pass: test `null_peak_memory_is_unknown` (`rss unknown`); not run with an engine that writes `null` (Linux writes a number) |
| C4 | pass: `same a a --runs 3 ...` and `speed a a --threads 2 ...`: exit 2, `unknown option ...` and the usage line; test `an_option_of_another_command_is_a_usage_error` |
| C5 | pass: `same --threads 2` on 3 netlists: `same: 3 of 3 equal`, exit 0; `speed --runs 3`: runs, exit 1 by its limit (same binary, factor about 1) |

Proof that the C1 test finds the bug: without the cell count check the test fails.

## Tests

| Command | Result |
|---|---|
| `cargo test --locked` in `scripts/bench/suite50/tool` | 12 passed, 0 failed |
| `cargo test --workspace --release -- --skip speed_medium --skip speed_slow` | 1667 passed, 0 failed (run for 175 on `dd7c645`; outside `scripts/bench/suite50/` and `tickets/` the same tree) |
| `cargo fmt --check` (rust 1.100) in the tool | clean |

## Test changes

None (5 new tests; `other_signals_are_rejected` reads the message from the new error type).

## Not verified, open points

- `cargo clippy` in the tool (not in CI) reports `f64::ln` and `f64::exp` in
  `geometric_mean` (disallowed methods of the root `clippy.toml`, LoHuWiKa#009). Already so
  before 176; the tool uses the standard library only. For the next cleanup.
