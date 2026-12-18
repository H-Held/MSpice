# 206 - Summary

- Result: done. The run count of the `.step` lines is a product with `checked_mul`
  (`Count = Option<u128>`, `None`: more than 10^30); a linear line with 10^30 values or more
  is no longer E1053 `too many values` but E1050. Past the limit `dec`/`oct` count with
  `points * ln(stop/start) / ln(base)` (crate `ln`) instead of naming 10001.
- E1050 text: `.step gives <n> runs, limit 10000`, `<n>` = `more than 10^30` when it is that
  large (docs/api/step.md).
- Merged into: `dev`
- Version impact: Z
- Last complete progress: none, work done in one session.
- Base commit: `9f81563`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: three lines `0 9007199254740991 1`: exit 1, E1050 `more than 10^30`, no CSV (`step_errors`, `huge_counts_are_e1050`); before: exit 0 |
| C2 | pass: `.step param R 1 1e31 1`: E1050 |
| C3 | pass: `.step dec param R 1 1e6 3000` names 18001; also dec 1667 points: 10003, oct 1 1024 2000: 20001; 1666 points: 9997 runs built |
| C4 | pass: `.step param R 1 10000 1`: 10000 runs |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1731 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| suite50 `same` against `baa5475` | 50 of 50 |

## Test changes

None.
