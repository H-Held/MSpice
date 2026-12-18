# 204 - Summary

- Result: done. A worker counts itself finished once per round (`Guard::counted`): a core
  that finished its job and then sees the failure of another core no longer counts twice, so
  the leader waits for every core that still works in the memory of the job. Every worker
  catches its own panic and keeps the first text; the error is
  `a core of the solver failed: <text>` (first failing core, else the leader's own text,
  `unknown panic` for a payload without text).
- Not changed: on one core there is no team; a panic there goes up as in the general solver
  (R1 to R3 ask nothing for it).
- Merged into: `dev`
- Version impact: Z
- Last complete progress: none, work done in one session.
- Base commit: `89e386b`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `a_finished_core_counts_once_when_another_fails` (4 cores: 1 done, 2 fails after 5 ms, 3 writes after 300 ms): no memory dropped while a core works, error returned; 30 of 30 runs |
| C2 | pass: the same test on dev before the fix fails 3 of 3 (`memory dropped while a core worked in it`) |
| C3 | pass: `a_failed_worker_gives_a_solver_error` gives `a core of the solver failed: worker failed on purpose`; `a_failed_leader_gives_its_own_text`; `a_panic_without_text_is_named_unknown` |
| C4 | pass: suite50 `same` against `800c329`: 50 of 50 default, `--threads 1`, `--threads 4` |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1727 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| `cargo deny check` | ok |

## Test changes

- TC-204-1: expected text of `a_failed_worker_gives_a_solver_error` (R3), trailer on `e78bf61`.
