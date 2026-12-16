# 152 - Summary

- Result: done. Review of 058, 145, 144, 147, 146 (and 148 in `run.rs`):
  11 findings, 1 bug (new ticket 154), 4 fixed without behaviour change, 6 kept
  with reason. Table with file, kind and result:
  [review report](../../../docs/reviews/2026-12-16-152-cleanup.md).
- Bug: [154](../../154-cosim-uart-input-before-frame-end/rd.md), UART input byte
  decoded before the frame is complete, wrong bytes for the firmware.
- Merged into: `dev`
- Version impact: Z (internal only)
- Last complete progress: none, work done in one session, code commit `f3d28a9`.
- Base commit: `e2efac9`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass |
| C2 | pass: `run.rs`, `pins.rs`; plus CHANGELOG, review report, ticket files |
| C3 | partly: see Tests; `cargo deny check` not run here (CI runs it; `Cargo.lock` unchanged) |
| C4 | pass: negative tests of the 5 tickets are in the full run, same texts |
| C5 | pass: output of all runs in `tests/cosim.rs` identical to base, except random port and temporary folder name |
| C6 | pass: no test merged or removed |
| C7 | pass: no test file changed |
| C8 | pass: no other ticket locked |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `f3d28a9` | 1487 passed, 0 failed, 13 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 35 files, 0 errors, 0 warnings |

## Test changes

None.

## Not verified

- The 13 ignored tests (real lohuwika-emu among them).

## Skipped files

None. 010 is not part of this cleanup: it counts for the next one. The open
points K9 to K11 of 143 (files locked by 010 then) are free now.
