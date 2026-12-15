# 147 - Progress

Updated: 2026-12-15 22:00 UTC

## State

Cause confirmed, tests written (failed before the fix), fix in `session.rs` and `transport.rs` done.

## Next step

Repeat runs, merge `origin/dev`, full test run, lints, `SUMMARY.md`.

## Decisions and assumptions

- 2026-12-15: only messages allowed in the current state may stand before the `bye`; else E1028.

## Tests

| Command | Result (summary line) |
|---|---|
| before the fix: `cargo test --release -p lohuwika-cosim --test session_bye` | 1 passed; 3 failed |
| before the fix: `cargo test --release -p lohuwika-cli --test cosim` | 21 passed; 1 failed; 2 ignored |

## Test changes

None.

## Open problems

None.
