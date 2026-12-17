# 183 - Summary

- Result: done. Review of 162, 168, 179, 180, 181, 182 and of the findings 174 kept for the
  cleanup after 162: 16 findings, 9 fixed, 5 kept with reason, 2 resolved by 162, 168
  without findings. Table with file, kind and result:
  [review report](../../../docs/reviews/2026-12-18-183-cleanup.md).
- Bugs: none.
- Merged into: `dev`
- Version impact: Z (internal only)
- Last complete progress: commit `1d1db6b`, `tickets/183-cleanup/PROGRESS.md`
- Base commit: `4fce354`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: review report |
| C2 | pass: every changed file has a finding (F1 to F9), plus CHANGELOG, review report, ticket files |
| C3 | partly: see Tests; `cargo deny check` not run here (CI runs it; `Cargo.lock` unchanged) |
| C4 | pass: negative tests of the 6 tickets are in the full run, same texts |
| C5 | pass: suite50 50 of 50 CSV byte-identical to `4fce354`; 58 netlists of a user project, same measured values |
| C6 | pass: no test merged or removed (F7 moves 2 tests into one module, unchanged) |
| C7 | pass: no expected value, tolerance, skip or golden file changed; 1 test added (F8) |
| C8 | pass: no ticket locked |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux container, Chromium) | 1626 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| `cargo test --locked` in `scripts/bench/suite50/tool` | 7 passed |
| `lohuwika-libcheck check --deny-warnings library/` | 0 errors, 0 warnings |

## Test changes

None.

## Not verified

- Windows: only by CI.
- The 14 ignored tests.
