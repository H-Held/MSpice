# 045 - Progress

Updated: 2026-12-09 11:05 UTC

## State

- All requirements R1 to R8 built. Eval checks C1 to C11 have tests, all green on Linux;
  `mspice-trace` and `mspice-cli` tests also green for `x86_64-pc-windows-gnu` under Wine (not a
  Windows proof).
- Docs: `docs/api/trace.md` (new), CHANGELOG (Y), THIRD_PARTY, `crates/README.md`,
  `docs/ARCHITECTURE.md`.

## Next step

- CI run 48284585018 (`7d9ec5c`): windows-latest green; ubuntu red in C5 (test bug, see Open
  problems), cargo deny red (`serde_core` 1.0.229 yanked, also on `dev`). Both fixed; new CI run,
  then merge.

## Decisions and assumptions

- 2026-12-09: `serde_json` as runtime dependency of `mspice-trace` and `mspice-cli`. Already in
  `Cargo.lock` (dev-dependency of libcheck), MIT OR Apache-2.0, no licence exception. Writing and
  reading JSON lines by hand is more code and more risk.
- 2026-12-09: CLI record: `tool` = command (`run`, `trace stats`, `version`, `help`), `args` = argv
  after global options as JSON array, `result_bytes` = bytes on standard output, `error_code` =
  `exit <code>` for exit code not 0, `error_text` = standard error. `detail` `none`, `paged` false.
- 2026-12-09: Config `store_results` in `<dir>/trace.toml` (`store_results = true`). Lines not
  understood: warning, ignored.
- 2026-12-09: `t_start` as `YYYY-MM-DDTHH:MM:SS.mmmZ`; `duration_ms` number with 3 decimals.
- 2026-12-09: `args_bytes` = compact JSON of the arguments before redaction (cost of the call).
- 2026-12-09: Redaction keys (case ignored): `token`, `password`, `secret`, `key`,
  `authorization`, `apikey`, `passwd`, `credentials`, and names ending in `_`/`-` + `token`,
  `password`, `secret`, `key`. String values starting with `Bearer `, `Basic `, `Authorization`,
  `ghp_`, `gho_`, `ghs_`, `ghu_`, `github_pat_`, `sk-` are redacted whole. Home = `HOME`, else
  `USERPROFILE`. Stored `result` is not redacted (opt-in, full answer wanted).
- 2026-12-09: Repeat = same tool and same args JSON, neighbours at most 60 s apart. Error loop =
  same tool and same `error_code` at least 3 times in a row (time order).
- 2026-12-09: `compare --fail-above`: fails when total or median `result_bytes` of a tool in both
  traces grew more than the limit. Growth from 0 counts as infinite.

## Ideas

## Rejected approaches

- Lazy args closure in `Trace::call`: not needed; borrowed `&Value` already makes off free.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, rustc 1.97) | 716 passed, 0 failed, 4 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100-slim-bookworm`, as CI) | clean |
| `cargo clippy ... --target x86_64-pc-windows-gnu` (1.97) | clean for `mspice-trace`, `mspice-cli` (libformat: known 1.97-only finding) |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |
| `cargo test --release --locked --target x86_64-pc-windows-gnu -p mspice-trace -p mspice-cli` (Wine) | all ok (trace_log 13: 2 tests are Unix-only) |

Eval map: C1 `c1_three_calls_give_three_complete_records`; C2 `off_alloc.rs` (positive and
counter check); C3 `c3_secrets_and_home_paths_never_reach_the_file`; C4
`c4_store_results_keeps_the_full_answer`; C5 `c5_trace_option_records_a_run` (`run`, because
032 is not on `dev`); C6 `c6_repeats_error_loops_and_top_10` and negative
`c6_no_repeat_or_loop_where_there_is_none`; C7 `c7_compare_*`; C8
`c8_fail_above_exits_1_and_names_the_tool`; C9 `doc_rule.rs`; C10 `c10_*` (trace path is a
file: all systems; read-only dir and later write error: Unix); C11 `c11_*`.

## Test changes

None.

## Open problems

- Fixed 2026-12-09: C5 expected the raw netlist path in `args`. CI checks out below the home
  directory (`/home/runner/...`), so the trace shows `~/...` as R3 demands. The test now expects
  the redacted path. Own new test, not merged before: no test change in the sense of WORKFLOW.md.
  Checked locally with `HOME` above the checkout.
