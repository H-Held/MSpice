# 176 - suite50 tool: errors instead of a panic, `null` memory, no ignored options

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 174 (review)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/176-suite50-tool-robust
- Merge into: dev
- Needs: 162
- Related: 161, 162, 174
- Decision: none
- Version impact: none (developer tool)

## Goal

The measurement tool of `scripts/bench/suite50/tool` stops with a clear error, never
with a panic, and refuses options it does not use.

## Findings

From reading the code at `5778d1b` (not run):

- `compare.rs` (about line 106): a CSV row with fewer cells than the header panics on
  `r[i]` or `b[i]`.
- `main.rs` `json_number`: `"peak_rss_bytes":null` (allowed by `docs/api/timing.md`, for
  example macOS) makes `case` fail with "no peak_rss_bytes".
- `main.rs` `options`: `same` takes `--runs`, `speed` takes `--threads`, and both
  ignore them silently.

162 rewrites `compare.rs` and `main.rs`: check the findings again on the result of 162.

## Requirements

- R1: A short or long CSV row gives an error with file and line, exit 1, no panic.
- R2: `peak_rss_bytes` `null` is accepted; the memory column shows "unknown".
- R3: An option a command does not use is an error with the usage text, exit 2.

## Edge cases and errors

- Empty CSV, header only: error as R1.

## Affected areas

- `scripts/bench/suite50/tool/src/`, `scripts/bench/suite50/README.md`.

## Out of scope

- The engine and its CSV and timing formats.

## Decisions and assumptions

- none
