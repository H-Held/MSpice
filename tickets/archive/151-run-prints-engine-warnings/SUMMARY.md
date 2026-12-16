# 151 - Summary

- Result: done. R1 to R4 met, eval C1 to C6 pass.
- Merged into: `dev`
- Version impact: Y

## Change

- `lohuwika run`, also with `--cosim`: each engine warning as `warning: <text>` on
  standard error, before a simulation error. `lohuwika test`: `<test name>: warning: <text>`.
- Engine: `Circuit::run_with_warning` gives the warning also when the run fails
  (needed for C6). The coarse-step warning is set at the start, not at the end.
- Two warnings in one run: before, the coarse step replaced "Operating point not
  found". Now `SimResult::warning` holds both, one per line. Texts and
  conditions unchanged.
- `docs/api/transient.md`, `docs/api/test.md`.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `2939204` | 1494 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |
| C5: 99 netlists of the repo, adaptive and `--fixed-step`, old and new binary | 198 of 198: exit code, CSV, standard error identical |

No netlist of the repo gets a warning.

## Deviations

- C4 uses the netlist of C2, not of C1: `lohuwika test` always runs adaptive, so a coarse
  fixed step cannot occur there.

## Test changes

None. 7 new tests (`crates/lohuwika-cli/tests/run_warnings.rs`).

## Open points

- `lohuwika robust` does not print the engine warnings (not in this ticket).
