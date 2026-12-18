# 175 - `run -o`: streamed CSV keeps mode and links of the output file, no part file left

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 174 (review)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/175-streamed-output-keeps-file
- Merge into: dev
- Needs: none
- Related: 161, 162, 174
- Decision: none
- Version impact: Z

## Goal

Since 161, `lohuwika run -o <file>` writes `<file>.part-<pid>` and renames it over
`<file>`. Base truncated `<file>` in place. The CSV bytes are the same, the file is not.

## Findings

- 2026-12-17, checked: existing `out.csv` with mode 600 and a hard link. Base `dev`
  before 161: mode 600, 2 links. After 161: mode 644, 1 link. Owner and group of a shared
  file change the same way.
- Ctrl+C during a streamed run: no handler, `Drop` of `StreamFile` does not run, the
  part file stays (not tried, from reading `stream.rs`).

## Requirements

- R1: After `run -o <file>` an existing `<file>` keeps mode, owner, group and hard links
  (Linux; Windows: attributes and ACL as before 161).
- R2: A failed run keeps the old content of `<file>` (as 161) or leaves the state of Base;
  decide and document in `docs/api/` which.
- R3: Ctrl+C during a streamed run leaves no part file.
- R4: CSV byte-identical to 161.

## Edge cases and errors

- `<file>` read-only, folder read-only, `<file>` a symlink: same exit code and text as Base.

## Affected areas

- `crates/lohuwika-cli/src/stream.rs`, `lib.rs`, `tests/stream_output.rs`.

## Out of scope

- 162 may replace `stream.rs`: if 162 is merged first, apply the requirements there.

## Decisions and assumptions

- none
