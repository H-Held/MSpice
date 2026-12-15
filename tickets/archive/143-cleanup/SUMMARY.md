# 143 - Summary

- Result: done. Review of 043, 029, 138, 139, 057, 142, 141: 35 findings,
  5 bugs (new tickets 144 to 148), 17 fixed without behaviour change, 13 kept
  with reason. Report with all findings:
  `docs/reviews/2026-12-15-143-cleanup.md`.
- Most serious: 144, `lohuwika run --cosim` never ends for some `.tran` values.
- Merged into: `dev` (by the main session)
- Version impact: none (CHANGELOG entry `(Z)`: internal only)
- Base commit: `8c6a38c`.

## Findings

Full table (file, kind, result for each): review report.

| # | File | Kind | Result |
|---|---|---|---|
| B1 | `lohuwika-cosim/src/run.rs` | bug | new ticket 144: no end, or E0354, at the stop time |
| B2 | `lohuwika-cosim/src/pins.rs` | bug | new ticket 145: PWM dead time at 0 % and 100 % |
| B3 | `lohuwika-cosim/src/run.rs`, `lohuwika-cli/src/cosim_cmd.rs` | bug | new ticket 146: events file errors dropped, `dead_ps` |
| B4 | `lohuwika-cosim/src/session.rs` | bug | new ticket 147: endpoint `bye` lost when a send fails |
| B5 | `lohuwika-cosim/src/run.rs` | bug | new ticket 148: old `adc` voltage, checkpoint per endpoint |
| F1 to F4 | `lohuwika-core/src/sim/circuit/`: `stepwise.rs`, `stepwise/pins.rs`, `transient.rs` | duplication, other | fixed |
| F5 to F11 | `lohuwika-cosim/src/`: `run.rs`, `session.rs`, `protocol.rs`, `value.rs`, `config.rs` | dead code, duplication, unclear structure, other | fixed |
| F12 to F14 | `lohuwika-cli/src/`: `cosim_cmd.rs`, `route_cmd.rs`, `pdf_report/mod.rs`, `pdf_report/project.rs` | duplication, other | fixed |
| F15 to F17 | tests: `core_version.rs`, `protocol_endpoint_error.rs`, `cosim.rs`, `fake.rs`, `measure.rs`, `fixed_step_small_currents.rs`, `esp32_power.rs`, `support/mod.rs` | duplication, dead code, other | fixed |
| K1 to K13 | see report | duplication, unclear structure, naming, duplicate test, other | kept, reason in the report |

Question for Henry (K4): should `lohuwika run` print `SimResult::warning`
(coarse fixed step; operating point not found, start from 0 V)? Not printed today.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: 35 findings, each with file, kind, result |
| C2 | pass: every changed code and test file has a finding; plus CHANGELOG, review report, ticket files |
| C3 | partly: see Tests; `cargo deny check` not run (not installed here; `Cargo.lock` and `deny.toml` unchanged) |
| C4 | pass: negative tests of the 7 tickets are in the full run, same texts |
| C5 | pass: 90 runs, base binary against branch binary identical (CSV, standard error, exit code, events file, protocol messages); each bug has its ticket |
| C6 | pass: no test merged or removed |
| C7 | pass: no expected value, tolerance, skip or golden file changed; same test names as base |
| C8 | pass: no file of 010 or 058 changed except `CHANGELOG.md` (shared, one entry) |

## Tests

| Command | Result |
|---|---|
| base `8c6a38c`: `cargo test --workspace --release --locked --no-fail-fast` | 1381 passed, 0 failed, 10 ignored |
| branch `9d40a73`: same command | 1381 passed, 0 failed, 10 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 35 files, 0 errors, 0 warnings |

Not verified: Windows, macOS (CI); the 10 ignored tests (among them the real
lohuwika-emu ones); `cargo deny check`. No benchmark, no speed claim.

## Test changes

None.

## Skipped files

Locked by 010, for the next cleanup: `crates/lohuwika-cli/src/lib.rs` (K10),
`crates/lohuwika-cli/src/csv.rs`, `crates/lohuwika-spice/src/measure.rs` (K9, K11).

## Decisions

- 2026-12-15: bugs only written down; 144 to 148 all in `lohuwika-cosim`,
  144, 146 and 148 share `run.rs`: one after the other, 144 first.
- 2026-12-15: rd.md status `done` on the branch; archive, INDEX, board and
  lock at the merge by the main session.
