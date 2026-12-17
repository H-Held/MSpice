# 162 - Progress

- Base commit: `7ae4f29` (`dev` with the lock).
- 2026-12-17: reference branch (`bd9c713`) merged, commit `4fe8370`. Conflicts and how
  they were resolved: see its commit message. Changes of `transient.rs` since `ee0ae70`
  checked against `compiled/run.rs`:
  - 151 warnings: the coarse fixed step is not compiled (`fixed step` is unsupported); the
    warning without an operating point is set by `compiled/run.rs` (`NO_OPERATING_POINT`).
    New: `compiled::run` and `table::run` pass the warning on, also after a failed run.
  - 106 load drivers: drivers are unsupported (`pin drivers`), so the general solver runs.
  - 161: in the reference already.
- Full test run after the merge: 1587 passed, 0 failed, 14 ignored.
- Test changes: TC-162-1 (tests of `stream_rows` removed with it).
