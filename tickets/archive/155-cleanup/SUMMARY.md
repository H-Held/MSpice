# 155 - Summary

- Result: done. Review of 154, 151, 091, 153, 149: 14 findings, 6 bugs (new tickets), 6
  fixed without behaviour change, 1 kept, 1 moved to a ticket. Table with file, kind and
  result: [review report](../../../docs/reviews/2026-12-16-155-cleanup.md).
- Bugs: [156](../../156-cosim-late-uart-byte-answered/rd.md),
  [157](../../157-cosim-inputs-in-last-window/rd.md),
  [158](../../158-cosim-pwm-polarity-and-swap/rd.md). Output change, no bug:
  [159](../../159-robust-prints-engine-warnings/rd.md).
- Merged into: `dev`
- Version impact: Z (internal only)
- Last complete progress: none, work done in one session, code commit `d4c7a80`.
- Base commit: `87e3ee4`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass |
| C2 | pass: `run.rs`, `fake.rs`, `tests/cosim.rs`; plus CHANGELOG, review report, ticket files |
| C3 | partly: see Tests; `cargo deny check` not run here (CI runs it; `Cargo.lock` unchanged) |
| C4 | pass: negative tests of the 5 tickets are in the full run, same texts |
| C5 | pass: output of all runs in `tests/cosim.rs` identical to base, except random port and temporary folder name |
| C6 | pass: no test merged or removed |
| C7 | pass: no expected value changed. 2 tests added; `uart_pwl` and `pwm_change` give the same input as before |
| C8 | pass: no other ticket locked |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `d4c7a80` | 1509 passed, 0 failed, 13 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 35 files, 0 errors, 0 warnings |

## Test changes

None.

## Not verified

- The 13 ignored tests (real lohuwika-emu among them).

## Skipped files

None.
