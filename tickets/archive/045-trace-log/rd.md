# 045 - Trace log for tool calls and runs (`lohuwika-trace`): size, tokens, time, stats

- Status: done
- Difficulty: medium (small crate, JSONL format, redaction, stats and compare commands)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/045-trace-log
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#021 (MCP server uses it), LoHuWiKa#026, LoHuWiKa#027, LoHuWiKa#032, emu#012 (protocol trace)
- Decision: none
- Version impact: Y

## Goal

See what tools return and what it costs. Every call of a tool (CLI now, MCP
from LoHuWiKa#021) can be written to a trace: arguments, answer size, estimated
tokens, time, errors. A stats command shows which tools eat context without
use (huge answers, the same call again and again, error loops). Base for
making agent and tool communication cheaper. **No hard size limit:** long
answers stay allowed; the trace only measures and reports.

## Requirements

- R1: New crate `crates/lohuwika-trace/`. API `Trace::call(tool, args) -> Guard`;
  guard records result on drop. Thread safe. Off: near zero cost (no
  allocation per call, checked by a test with a counting allocator).
- R2: Record, one JSON line per call, file `<dir>/trace-<UTC date>-<pid>.jsonl`:
  `seq`, `t_start` (UTC, ms), `duration_ms`, `client` (`cli`, `mcp`, name of
  MCP client if known), `tool`, `args` (JSON, redacted R3), `args_bytes`,
  `result_bytes`, `result_tokens_est` (bytes / 4, rounded up, marked
  estimate), `detail` (`summary`, `full` or `none`), `paged` (bool),
  `error_code` (or null), `error_text` (first 200 characters).
  `store_results = true` (config) adds `result` (full answer); default off.
- R3: Redaction: tokens, `Authorization`, values of keys named `token`,
  `password`, `secret`, `key` become `"<redacted>"`. Absolute paths below the
  user's home become `~/...`. Test: no secret string in any trace file.
- R4: Switch on: `--trace <dir>` on `lohuwika` commands, env `LOHUWIKA_TRACE=<dir>`,
  later `lohuwika-eda serve --trace <dir>` (LoHuWiKa#021). Off by default. When
  on: one stderr line `trace on: <file>`.
- R5: `lohuwika trace stats <file|dir> [--json]`: per tool calls, total and max
  `result_bytes`, estimated tokens, median time, error count; top 10 largest
  answers; repeated identical calls (same tool and args within 60 s,
  assumed) with count; error loops (same error 3 times in a row).
- R6: `lohuwika trace compare <old> <new> [--json] [--fail-above <percent>]`:
  per tool change of total and median `result_bytes`. Without
  `--fail-above` only a report (exit 0). With it: exit 1 when any tool grew
  more than that. CI uses report mode only (job summary), no hard limit.
- R7: Rule for all tools that can return much data (layout, board read,
  simulation results): argument `detail` = `summary` or `full`, and paging
  (`page`, `page_size`) only when the caller asks. Answers are never cut
  silently: if a tool shortens, the answer says `truncated: true` and how to
  get the rest. Documented in `docs/api/trace.md`.
- R8: Rotation: new file per day and process; no file over 100 MB (assumed):
  then new file with suffix `-2`.

## Edge cases and errors

- Trace dir not writable: warning `cannot write trace <path>: <reason>; trace off`, tool still works.
- Corrupt line when reading: `skipped corrupt line <n> in <file>`, rest is used.
- `compare` with a tool only in one file: listed as `new` or `gone`, no error.

## Affected areas

- `crates/lohuwika-trace/` (new), `crates/lohuwika-cli/` (`--trace`, `trace stats`, `trace compare`), `docs/api/trace.md`, `CHANGELOG.md`, `THIRD_PARTY.md` if a crate is added.

## Out of scope

- MCP server itself (LoHuWiKa#021). Activity log of KiCad events (LoHuWiKa#026). Undo log (LoHuWiKa#027). Sending traces anywhere: local files only.

## Decisions and assumptions

- 2026-12-08: Henry: extended logging wanted, as an early ticket. No hard answer size limit (whole boards must stay readable); measure and report instead. `summary` mode wanted.
- (assumed) Token estimate bytes / 4. Good for trends, not exact.
