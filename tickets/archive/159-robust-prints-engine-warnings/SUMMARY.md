# 159 - Summary

- Result: done. R1 to R3 met, eval C1 to C3 pass.
- Merged into: `dev`
- Version impact: Y

## Change

- `robust_cmd.rs`: `run_with_warning` as in `run` and `test`; each warning as
  `<run>: warning: <text>` on standard error, order of the table, independent of
  `--threads`. `<run>`: `base`, or part and fault (`R1 open`, `R4 drift +5%`).
- `docs/api/robust.md`, `CHANGELOG.md`.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `1f89821` | 1516 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |
| table and JSON against the program before the change, 9 netlists | byte-identical |

2 new tests. The test of C1 also covers a run that fails after its warning and a baseline that
fails its check.

## Test changes

None.

## Open points

None.
