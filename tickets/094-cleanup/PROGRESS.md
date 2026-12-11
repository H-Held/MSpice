# 094 - Progress

Updated: 2026-12-11 10:40 UTC

## State

Lock set. Base `d8e9422`. Review of 020, 059, 061, 076, 073 done; 6
refactors done; full test run next.

## Next step

Full test run, clippy, SUMMARY, merge.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| V1 | `mspice-cli/src/lib.rs` | unclear structure | `version_json` finds the bad argument with `enumerate().find(k > 0 || a != "--json")` | fixed: slice `match` on `rest`, same first bad argument |
| V2 | `mspice-core/src/version.rs` | dead code | `check_compat`, `CompatError`, `RPC_INCOMPATIBLE` have no caller outside tests | kept: public API for the JSON-RPC server (INT-14), documented in `docs/api/VERSION.md` |
| X1 | `examples.rs`, `docs_commands.rs`, `support/mod.rs` | duplication | three unique temp folder helpers (pid + counter): `Scratch::new`, `TempExamples::new`, `work_dir` | fixed: `support::unique_temp_dir(tag)` |
| X2 | `mspice-cli/tests/docs_commands.rs` | duplication | `guide()` and `guide_links_resolve` repeat `support::repo_doc` and `support::broken_links` | fixed: use the helpers; same links checked (`://` and empty targets skipped as before) |
| O1 | `mspice-cli/src/lib.rs` | duplication | `cannot write '<file>'` message and outcome written four times (`-o`, `--op-out`, with and without `.tran`) | fixed: `cannot_write()` |
| O2 | `mspice-core/src/sim/circuit/mod.rs` | duplication | `branch <k>` fallback name built twice in `operating_point` | fixed: `map`/`filter`/`unwrap_or_else` |
| O3 | `mspice-core/src/sim/circuit/transient.rs` | other | `operating_point` builds the engine twice (direct probe, then continuation) | kept: R4 of 061 needs the continuation bit-identical to the transient start |
| O4 | `mspice-core` (`OpOutcome::NotConverged`) | missing test | no test for a branch unknown as `at` (`i(<source>)` or `branch <k>`) | kept: no circuit found whose largest Newton update is a branch current; note for the next cleanup |
| O5 | `mspice-cli/tests/op.rs` | duplicate test | `c2_...` checks 1 % and then exact equality | kept: 1 % is the C2 limit of the ticket, equality is R4; merging asserts is a test change |
| D1 | `mspice-cli/tests/docs_commands.rs` | other | PowerShell blocks need their `mspice` call last (exit code of the last native command) | kept: documented in the test and the 076 SUMMARY |
| S1 | `scripts/site_images.py` | other | output depends on the installed Pillow and font version | kept: images are committed; the script is for updates by hand |
| R2 | `mspice-cli/src/report.rs` | other | from cleanup 092 (R2): `diagnostic()` slices `m[1..5]` by bytes of a `str`; `E123ä:` panics | fixed: byte compare, then the slices are on char boundaries; new unit test panics on the old code; messages that can reach it (lower-cased names) give the same result |

No bugs found that need a new ticket. No test merged or removed.

## Skipped files

None (no other ticket locked).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (before R2) | 951 passed, 0 failed, 4 ignored |

## Test changes

None.

## Open problems

None.
