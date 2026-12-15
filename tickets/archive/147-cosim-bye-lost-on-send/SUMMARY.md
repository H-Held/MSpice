# 147 - Summary

- Result: done. An endpoint `bye` followed by a close is reported as E1023, also
  when the next send of the engine fails. Without a valid `bye`: E1028, same text.
- Merged into: `dev` (by the main session)
- Version impact: Z
- Last complete `PROGRESS.md`: `4818269`

## Cause

Confirmed. `Session::send` turned every write error into E1028 and closed; the
`bye` was still unread in the receive buffer. TCP: the first write after the
close succeeds and triggers a reset, the second fails (`edge`, then `advance`).
Unix socket: already the first write fails.

## Fix

- `session.rs` `send`: after a write error, read the rest (`unread_bye`). Valid
  `bye`: E1023, same code path as a `bye` received as reply (`stopped`). Else E1028
  with the write error, as before.
- `transport.rs` `Wire::read_rest`: all reads after the failed send together wait
  at most 1 s (`T_REST`), also inside a frame.

## eval.md checks

| # | Result |
|---|---|
| C1, C2 | pass: `bye_before_a_failed_send_is_reported` in `lohuwika-cli/tests/cosim.rs` (20 runs per `bye`) and in `lohuwika-cosim/tests/session_bye.rs` (TCP and Unix socket, clean close and reset) |
| C3, C4 | pass: `close_without_bye_is_a_lost_connection`, `close_without_valid_bye_is_a_lost_connection`; half-open connection: `half_open_connection_*` |

No timing: session tests hold both ends and close before the engine sends. CLI
tests: second endpoint answers only after the first one has closed.

## Tests

| Command | Result |
|---|---|
| before the fix: `session_bye` | 1 passed; 3 failed (E1028 instead of E1023) |
| before the fix: `cosim` | 21 passed; 1 failed; 2 ignored |
| repeated under load: `session_bye` 200 times, new `cosim` tests 100 times | 0 failures |
| `cargo test --workspace --release --locked --no-fail-fast` on `01514f9` (with `dev` `c62f165`) | 1397 passed, 0 failed, 13 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| same for `lohuwika-cosim`, `lohuwika-cli`, targets `x86_64-pc-windows-gnu` and `-msvc` | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 35 files, 0 errors, 0 warnings |

Not verified: test run on Windows (CI) and macOS; `cargo deny check` (not
installed, `Cargo.lock` unchanged); the 13 ignored tests, among them the real
lohuwika-emu ones.

## Decisions

- 2026-12-15: before the `bye` only messages allowed in the current state are
  skipped; a protocol error before it gives E1028. Reason: same order as normal receiving.
- 2026-12-15: Windows drops received data on a TCP reset. There the TCP tests accept
  E1023 or E1028 `connection lost` (edge case in `rd.md`); all other systems: only E1023.

## Open points

- macOS (no CI): setting a read timeout on a closed socket may fail there; then
  still E1028.

## Test changes

None. `tests/support/fake.rs` got two options (`last_words`, `wait_for`); no
existing test changed.
