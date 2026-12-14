# 045 - Summary

- Result: done. New crate `lohuwika-trace`: one JSON line per tool call
  (arguments redacted, answer size, estimated tokens, time, error), rotation by
  day and 100 MB, `store_results` opt-in. CLI: `--trace <dir>`, env
  `LOHUWIKA_TRACE`, `lohuwika trace stats`, `lohuwika trace compare
  [--fail-above <percent>]`. Rule for `detail`, paging and `truncated` in
  `docs/api/trace.md`.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`52eb9a0`),
  replaced by this summary.

## Decisions and assumptions (2026-12-09)

- `serde_json` as runtime dependency of `lohuwika-trace` and `lohuwika-cli`:
  already in `Cargo.lock`, MIT OR Apache-2.0, no licence exception.
- CLI record: `tool` = command (`run`, `trace stats`, `version`, `help`),
  `args` = argv after global options, `result_bytes` = bytes on standard
  output, `error_code` = `exit <code>`, `error_text` = standard error.
- Config `<dir>/trace.toml` with `store_results`; unknown lines: warning.
- `args_bytes` before redaction. `t_start` `YYYY-MM-DDTHH:MM:SS.mmmZ`.
- Redaction keys and credential prefixes: `docs/api/trace.md`. Stored
  `result` is not redacted (opt-in). Free-text secrets are not found
  (documented limit).
- Repeat: same tool and args, neighbours at most 60 s apart. Error loop: same
  tool and `error_code` 3 times in a row.
- `--fail-above`: total or median `result_bytes` of a tool in both traces;
  growth from 0 counts as infinite.

## Rejected approaches

- Lazy args closure in `Trace::call`: borrowed `&Value` already makes off
  free.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `7d9ec5c`) | 716 passed, 0 failed, 4 ignored |
| CI run 48285593164 (`52eb9a0`) | ubuntu-latest, windows-latest (fmt, clippy, all tests), cargo deny: success |
| `cargo test ... --target x86_64-pc-windows-gnu -p lohuwika-trace -p lohuwika-cli` (Wine) | all ok |

Eval: C1 to C11 each have a test; map in the last `PROGRESS.md`. C5 uses
`run` (032 not on `dev`). C10 read-only directory and late write error:
Unix only; "trace path is a file" runs everywhere.

## Test changes

None. C5 was corrected before the merge (CI checks out below the home
directory, so `args` shows `~/...`); own unmerged test, no TC entry.

## Other changes

- `serde`, `serde_core`, `serde_derive` 1.0.229 -> 1.0.230: 1.0.229 yanked,
  `cargo deny` was red on `dev` too.

## Open points

- LoHuWiKa#021: `lohuwika-eda serve --trace <dir>` uses this crate.
- Layout tools (032 to 036) report `detail` and `paged` to the trace.
