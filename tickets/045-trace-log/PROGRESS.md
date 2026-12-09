# 045 - Progress

Updated: 2026-12-09 09:40 UTC

## State

- Crate `crates/mspice-trace/` exists: `Trace`, `Guard`, redaction, rotation, `stats`, `compare`.
- CLI: global `--trace <dir>`, env `MSPICE_TRACE`, `trace stats`, `trace compare`.
- Smoke test by hand OK. Integration tests for C1 to C11 not yet written.

## Next step

- Tests C1 to C11, `docs/api/trace.md`, CHANGELOG, THIRD_PARTY, TESTING.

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
| `cargo test -p mspice-trace` | unit tests ok |

## Test changes

None.

## Open problems

None.
