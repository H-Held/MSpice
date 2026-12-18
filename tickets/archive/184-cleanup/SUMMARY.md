# 184 - Summary

- Result: done. Review of 165, 166, 167, 175, 176: 13 findings fixed (F1 to F13), 6 bugs
  as new tickets (B1 to B6: 185 to 190), 6 kept with reason (K1 to K6; K1 as ticket 191).
  167 has no code on `dev`, 175 no findings. Table with file, kind and result:
  [review report](../../../docs/reviews/2026-12-18-184-cleanup.md).
- Bugs: 185 (`--thin` without + 1e-6), 186 (failed spill read gives zeros), 187 (`--reuse`
  with `.tran` start gives other `.meas`, reproduced), 188 (cache key misses library
  dependencies), 189 (cache entries not private), 190 (suite50 tool exit code, file name).
- Skipped (locked by 008, 163): cli `lib.rs`, core `circuit/settings.rs`, `circuit/mod.rs`,
  `circuit/compiled/`, `CHANGELOG.md`. For the next cleanup: K2 (`file_extra` in `lib.rs`),
  eviction order test (K6).
- Merged into: `dev`
- Version impact: Z (internal only)
- Last complete progress: none, work done in one session.
- Base commit: `3472733`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: review report, every finding with file, kind and result |
| C2 | pass: every changed file has a finding: `table_file.rs` F1 to F4, F10; `table.rs` F5, F13; `cache.rs` F6; `cache.md` F7; tool `main.rs` F8, F9; `compact_results.rs` F11, F12; plus review report and ticket files |
| C3 | partly: see Tests; `cargo deny check` not run here (CI runs it; `Cargo.lock` unchanged) |
| C4 | pass: negative tests of the 5 tickets in the full run, same texts (`compact_results.rs`, `cache.rs`, `stream_output.rs`, tool tests) |
| C5 | pass: suite50 `same` against `3472733`: 50 of 50 byte-identical, also with `--threads 1`; `convert` of a binary file: same CSV with old and new reader; `--reuse` gives the CSV of a new run. Bugs have tickets 185 to 190 |
| C6 | pass: no test merged or removed |
| C7 | pass: no expected value, tolerance, skip or golden file changed; 5 tests added, 1 assertion added (F12, stricter) |
| C8 | pass: no file of the Affected areas of 008 or 163 changed |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1677 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| `cargo test --locked`, `cargo clippy --all-targets --locked -- -D warnings` in `scripts/bench/suite50/tool` | 12 passed; clippy clean (first time, F9) |

## Test changes

None.

## Not verified, open points

- Windows: only by CI.
- The 14 ignored tests.
- suite50 `same` uses fixed files in `lohuwika-perf/same/`: two runs at the same time disturb
  each other (seen here as false differences). Noted for 190.
