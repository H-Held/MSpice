# 149 - Summary

- Result: done. R1 to R3 met, eval C1 to C5 pass.
- Merged into: `dev`
- Version impact: Z

## Fix

- `pins.rs`: `PwmRun` keeps the segments of a running `pwm` pair and when each pin was last
  active. `PwmRun::next`: a pin that becomes constantly active waits until `dead_ps` after
  the other one turned off. Patterns start with the dead time already: unchanged.
- `run.rs` `apply_output`: keeps the running pairs. Any other output on one of the pins ends
  a pair.
- `docs/api/cosim.md`, `CHANGELOG.md`. No protocol change.

## Decisions

- The pin pair counts, not `channel`: the draft has the channel name for display only.
- After an `edge`, `pulses`, `uart` or a `pwm` with other pins in between there is no wait:
  the ticket covers the change from `pwm` to `pwm` only.
- Pin on already: no gap, also when the new dead time is longer.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `22d3597` (with 153) | 1507 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |
| C5: 6 runs with 4 `pwm` messages each, old and new code | CSV, events, messages, standard error identical |

After `22d3597` only `unwrap` to `expect` in the new unit tests changed. Without the wait the
3 new tests fail. C3: three messages in a row, period 6 ps, every duty and dead time.

## Test changes

None. 3 new tests.

## Open points

- Half bridge with real firmware (LEDC, MCPWM): not run.
