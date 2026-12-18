# 193 - CSV writer: `auto` never slower than `--threads 1`

- Status: in-progress
- Difficulty: medium (measure, then a rule for the writer threads)
- Task: none
- Requested by: Henry (2026-12-18, gap of 161, decision 008)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/193-csv-writer-auto-not-slower
- Merge into: dev
- Needs: none (008 done)
- Related: 008, 161, 162
- Decision: [008 speed goal](../../decisions/closed/2026-12-18-008-speed-goal.md) (closed)
- Version impact: Z

## Goal

Since 161 `run -o` formats the CSV on several threads (`--threads`, default `auto`). 161
never compared `auto` with one thread. Measured in 008 (2026-12-18, i7-9850H): chain of 2000
RC sections, `-o /dev/null`, `solve_s` 0.068 s with `--threads 1`, 0.13 to 0.15 s with
`--threads 6`. `auto` must never cost time.

## Requirements

- R1: `run -o <file>` with `auto` is at least 0.98 times as fast (wall time, median of 7) as
  with `--threads 1` on every suite50 netlist and on the RC chain of 2000 sections.
- R2: The same with the solver threads of 008 (`auto` takes both), on the same netlists.
- R3: CSV byte-identical for every thread count (161 R1 stays).

## Edge cases and errors

- One core available: `auto` = 1 thread for both.
- `-o /dev/null` and a slow disk: measured, noted.

## Affected areas

- `crates/lohuwika-cli/src/table_file.rs`, `crates/lohuwika-cli/src/cores.rs`, maybe
  `lib.rs` (how writer and solver share the cores).

## Out of scope

- Solver threads of 008 themselves.

## Decisions and assumptions

- 2026-12-18, Henry: follow-up ticket to 161.
- 0.98 as "not slower" within measuring noise (assumed).
