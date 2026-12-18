# 205 - Summary

- Result: done. `Sim::step` keeps why it failed in `failure` (`Failure::Newton`,
  `Singular` with pivoting, `Source` check in `accept`); `continuation` shortens the
  operating point step only after `Failure::Newton`, as `continuation` of the general
  solver (`newton_failure`). `first_state()` split out of `time_loop` for the tests.
- Assumption: no compiled circuit was found that fails the source check in the operating
  point (4 ill-conditioned dividers tried, all converge); C2 uses a step that is singular
  also with pivoting (`B a 0 V=v(a)`), which takes the same branch (no retry).
- Merged into: `dev`
- Version impact: Z
- Last complete progress: none, work done in one session.
- Base commit: `8d0cec4`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `a_newton_failure_retries_with_a_shorter_step` (inverting stage, gain 1e7, limit 10 V): `Failure::Newton`, retries > 0 (5) |
| C2 | pass: `a_singular_step_is_not_retried`: `Failure::Singular`, 0 retries, 1 iteration; without the fix 5 retries, 6 iterations (test fails). Whole run of that circuit: same error and warning (`Operating point not found; ...`) on both solvers |
| C3 | pass: suite50 `same` against `3cb336f`: 50 of 50, default and `--threads 1` |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1729 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |

## Test changes

None.
