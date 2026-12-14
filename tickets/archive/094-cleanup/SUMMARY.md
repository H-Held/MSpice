# 094 - Summary

- Result: done. Review of 020, 059, 061, 076, 073: 12 findings, 6 refactors
  without behaviour change (one from cleanup 092 R2), 1 new unit test; no
  new bug ticket.
- Merged into: `dev`
- Version impact: none
- Base commit: `d8e9422`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`5dea0dc`), replaced by this summary.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| V1 | `lohuwika-cli/src/lib.rs` | unclear structure | `version_json` finds the bad argument with `enumerate().find(k > 0 || a != "--json")` | fixed: slice `match` on `rest`, same first bad argument |
| V2 | `lohuwika-core/src/version.rs` | dead code | `check_compat`, `CompatError`, `RPC_INCOMPATIBLE` have no caller outside tests | kept: public API for the JSON-RPC server (INT-14), documented in `docs/api/VERSION.md` |
| X1 | `examples.rs`, `docs_commands.rs`, `support/mod.rs` | duplication | three unique temp folder helpers (pid + counter): `Scratch::new`, `TempExamples::new`, `work_dir` | fixed: `support::unique_temp_dir(tag)` |
| X2 | `lohuwika-cli/tests/docs_commands.rs` | duplication | `guide()` and `guide_links_resolve` repeat `support::repo_doc` and `support::broken_links` | fixed: use the helpers; same links checked (`://` and empty targets skipped as before) |
| O1 | `lohuwika-cli/src/lib.rs` | duplication | `cannot write '<file>'` message and outcome written four times (`-o`, `--op-out`, with and without `.tran`) | fixed: `cannot_write()` |
| O2 | `lohuwika-core/src/sim/circuit/mod.rs` | duplication | `branch <k>` fallback name built twice in `operating_point` | fixed: `map`/`filter`/`unwrap_or_else` |
| O3 | `lohuwika-core/src/sim/circuit/transient.rs` | other | `operating_point` builds the engine twice (direct probe, then continuation) | kept: R4 of 061 needs the continuation bit-identical to the transient start |
| O4 | `lohuwika-core` (`OpOutcome::NotConverged`) | missing test | no test for a branch unknown as `at` (`i(<source>)` or `branch <k>`) | kept: no circuit found whose largest Newton update is a branch current; note for the next cleanup |
| O5 | `lohuwika-cli/tests/op.rs` | duplicate test | `c2_...` checks 1 % and then exact equality | kept: 1 % is the C2 limit of the ticket, equality is R4; merging asserts is a test change |
| D1 | `lohuwika-cli/tests/docs_commands.rs` | other | PowerShell blocks need their `lohuwika` call last (exit code of the last native command) | kept: documented in the test and the 076 SUMMARY |
| S1 | `scripts/site_images.py` | other | output depends on the installed Pillow and font version | kept: images are committed; the script is for updates by hand |
| R2 | `lohuwika-cli/src/report.rs` | other | from cleanup 092 (R2): `diagnostic()` slices `m[1..5]` by bytes of a `str`; `E123ä:` panics | fixed: byte compare, then the slices are on char boundaries; new unit test panics on the old code; messages that can reach it (lower-cased names) give the same result |

No bugs found that need a new ticket. No test merged or removed.

## Skipped files

None (no other ticket locked).

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 952 passed, 0 failed, 4 ignored (Linux; base 951, 1 new) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| CI of `ticket/094-cleanup` (run 48761291852) | Linux, Windows, cargo deny green |
| new test `diagnostic_with_multibyte_text_after_e_is_not_coded` on the old `diagnostic()` | panics (proof that it detects the old fault) |

## Test changes

None.

## For the next cleanup

- O4: a test for `OpOutcome::NotConverged` at a branch unknown, if a
  circuit is found.
