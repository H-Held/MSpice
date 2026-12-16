# 091 - Summary

- Result: done. R1, R2 met, eval C1 to C4 pass.
- Merged into: `dev`
- Version impact: Y

## Change

- `layout field`: source and sink areas in `results.areas` (`name`, `current_a`),
  `results.pads` holds pads only (decision Henry: A). `areas` is always there, empty
  without areas.
- Viewer: zone layers resolved like in `dc` (`F&B.Cu`, `*.Cu`), outline on each.
- `docs/api/layout.md`, `CHANGELOG.md`.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `8ee8f53` | 1503 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |

Both new tests fail on the old code.

## Test changes

None. 2 new tests in `crates/lohuwika-layout/tests/field.rs`.

## Open points

- A zone with several single layer names: outlines now in stackup order, not in file order.
