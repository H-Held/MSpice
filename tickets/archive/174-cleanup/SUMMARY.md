# 174 - Summary

- Result: done. Review of 157, 158, 159, 106, 161: 20 findings, 2 bugs and 1 tool bug
  (new tickets), 6 fixed without behaviour change, 11 kept with reason, 1 ticket without
  findings (159). Table with file, kind and result:
  [review report](../../../docs/reviews/2026-12-17-174-cleanup.md).
- Bugs: [175](../../175-streamed-output-keeps-file/rd.md) (B1, B2),
  [176](../../176-suite50-tool-robust/rd.md) (B3).
- Kept for the cleanup after 162: findings in `stream.rs`, `lib.rs`, `timing.rs`,
  `transient.rs` and the suite50 tool (K2 to K4, K6 to K8, K10, K11), because 162
  rewrites these files.
- Merged into: `dev`
- Version impact: Z (internal only)
- Last complete progress: none, work done in one session, code commit `ed6c08f`.
- Base commit: `5778d1b`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass |
| C2 | pass: `linear_solver.rs` (F3, F4), `sparse_lu.rs` (F6), `protocol.rs` (F2), `run.rs` (F5), `power.rs` (F1); plus CHANGELOG, review report, ticket files |
| C3 | partly: see Tests; `cargo deny check` not run here (CI runs it; `Cargo.lock` unchanged) |
| C4 | pass: negative tests of the 5 tickets are in the full run, same texts |
| C5 | pass: no behaviour change; B1 to B3 link tickets 175 and 176 |
| C6 | pass: no test merged or removed |
| C7 | pass: no expected value, tolerance, skip or golden file changed; 3 tests added |
| C8 | pass: files of 168 (locked) not touched, see Skipped files |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1569 passed, 0 failed, 14 ignored |
| `cargo test --locked -p lohuwika-core -p lohuwika-cosim -p lohuwika-spice` (debug, with the `debug_assert` of F4) | all passed |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 39 files, 0 errors, 0 warnings |

## Test changes

None.

## Not verified

- The 14 ignored tests (real lohuwika-emu among them).
- Windows clippy only in CI.

## Skipped files

Locked by 168: `crates/lohuwika-cli/tests/cosim.rs`, `crates/lohuwika-cli/tests/interference.rs`,
`crates/lohuwika-cosim/tests/support/fake.rs`, `docs/TEST_CHANGES.md`.
