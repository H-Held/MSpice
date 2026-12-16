# 158 - Summary

- Result: done. R1 to R4 met, eval C1 to C3 pass.
- Merged into: `dev`
- Version impact: Z

## Fix

- `run.rs` `apply_output`: a running pair is found with the pins in either order;
  `PwmRun::swapped` exchanges the roles.
- `pins.rs` `PwmRun::next`: after a change of the polarity nothing waits.
- `docs/api/cosim.md`, `CHANGELOG.md`. No protocol change.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `2f93ade` (157 and 158 together) | 1514 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |

3 new tests; both CLI tests fail on the old code.

## Test changes

None.

## Open points

- Change of the polarity with other levels: no dead time (R3, assumed). Real timers change
  the polarity while stopped.
