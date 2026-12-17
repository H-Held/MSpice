# 168 - Summary

- Result: done. Both tests no longer fail without a fault.
  - R1, R2: `close_without_bye_is_a_lost_connection` takes, for each of its three last
    words, exactly the text of a failed send or the text of a failed receive of the same last
    words, on every system (Henry, option A). The receive texts are fixed by the new test
    `close_after_advance_gives_the_receive_text` (fake option `close_on_advance`). Test
    change TC-168-1.
  - R3: `interference.rs` writes `.include "<path>"`, also in the copy of the EMC example:
    paths with spaces work.
- Decision: [Linux text](../../../decisions/closed/2026-12-17-168-linux-lost-connection-text.md),
  option A.
- Merged into: `dev`
- Version impact: none (tests only)
- Last complete progress: none, work done in one session.
- Base commit: `62366e6` (lock).

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: CI with 200 repeats of both tests on `e422d90` (`ticket/168-windows-test-fixes--repeat2`, `e211acf`): 0 failures on ubuntu and windows |
| C2 | not reproduced in CI: 40 repeats on Base on the GitHub Windows runner (`--base-repeat`, `2489048`) all passed. Rests on Henry's 40 runs on Windows 11 with 11 failures on `ee0ae70`. On Linux the old test failed once in 600 CI runs (`--repeat`, `3598006`) |
| C3 | pass: engine with E1023 instead of E1028: both tests fail (Linux) |
| C4 | pass on Linux in `.../a b/repo`: 28 of 28 (Windows: in CI paths have no space, not run in `C:/tmp/a b`) |
| C5 | pass on Linux: Base 25 of 28 fail with the cut path |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, before the merge of `dev`) | 1554 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, clippy Rust 1.100 (Docker, Linux) | pass |
| CI of the branch | see merge |

## Test changes

- TC-168-1, see [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Not verified

- C4 on Windows in a folder with a space.

## Evidence branches (not to merge)

- `ticket/168-windows-test-fixes--repeat` (`3598006`), `--repeat2` (`e211acf`),
  `--base-repeat` (`2489048`).
