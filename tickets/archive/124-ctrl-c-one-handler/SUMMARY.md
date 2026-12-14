# 124 - Summary

- Result: done. R1 to R3.
- Merged into: `dev` (by the main session)
- Version impact: Z

## Changes

- New `crates/lohuwika-cli/src/interrupt.rs`: one `ctrlc` handler per process
  (`Once`), one flag. `begin()` installs the handler once, resets the flag,
  returns it.
- `route_cmd.rs`: `run(.., interrupt::begin())`; own handler removed.
- `pdf_report/mod.rs` `watch`: polls `interrupt::begin()`; own handler
  removed.
- `lohuwika_cli::request_stop()`: does what Ctrl+C does (for library callers;
  the test uses it on non-Unix systems).
- `lohuwika_route::STOP` removed: only the CLI used it (no other repository
  uses `lohuwika-route`).

## Tests

- `crates/lohuwika-cli/tests/interrupt.rs` (own binary, process-wide handler):
  in one process `route` with Ctrl+C after pass 1 (exit 130, state saved, no
  board), then `route` again (exit 0, board written), then `report --watch`:
  Ctrl+C ends it with exit 0 within 2 s. On Unix a real SIGINT (`kill -INT`
  to the test process), elsewhere `request_stop`.
- Fails on `dev` (code before the fix, same test file).

- Full run (`cargo test --workspace --release --locked --no-fail-fast`,
  Linux, `origin/dev` of 21:00 merged): 1177 passed, 0 failed, 8 ignored.
  After merging the later `origin/dev` (121, 123; only CHANGELOG conflict):
  `lohuwika-cli` tests again. fmt ok; clippy Rust 1.100 (Docker) ok.
  Not verified: Windows and macOS (CI; there the test uses `request_stop`).

## Decisions

- Real SIGINT in the test instead of a hook: tests the `ctrlc` path itself.
  Sent only after the handler is installed (else it ends the test process).
- `request_stop` public: small API addition; lets library callers (Studio)
  stop a watch or route without a signal.
- `lohuwika_route::STOP` removed instead of kept unused (crate-internal API).
