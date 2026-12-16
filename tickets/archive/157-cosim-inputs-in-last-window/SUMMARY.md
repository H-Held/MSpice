# 157 - Summary

- Result: done. R1 to R3 met, eval C1 to C4 pass.
- Merged into: `dev`
- Version impact: Z

## Fix (`run.rs`)

- When a late UART byte waits for the last ps, the engine lands 1 ps before the stop time
  too, not only the endpoints. An output event there has a state to go back to.
- At the end of the run: one notice per pin for the first input that an endpoint without
  `checkpoint` never got. A whole lost pulse counts too.
- `docs/api/cosim.md`, `CHANGELOG.md`. No protocol change.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `2f93ade` (157 and 158 together) | 1514 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |

2 new tests, both fail on the old code.

## Test changes

None. `fake.rs`: new option `on_uart`, off by default.

## Open points

- A run that waits for a late byte in the last window has one more sample, 1 ps before the
  stop time.
