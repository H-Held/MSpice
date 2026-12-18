# 204 - Solver team: a failing core counts twice, the panic text is lost

- Status: in-progress
- Difficulty: hard (use after free after a core failed, threads)
- Task: none
- Requested by: cleanup 203 (2026-12-18)
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/204-team-failure-handling
- Merge into: dev
- Needs: none
- Related: 008, 203
- Decision: none
- Version impact: Z

## Goal

Found by cleanup 203 (A1, A2). In `compiled/team.rs` a worker that has finished its job
and waits for the next round panics in `wait` when another core failed; its `Guard` then
adds 1 to `finished` a second time. With 3 or more cores `settle` returns while a third core
still works in the memory of the job, and the leader frees it (use after free). Shown with
the pattern of the test of review P1 and 4 parts: "memory dropped while a core worked in it".
Also every panic in the team path, of the leader too, becomes `worker thread failed`
without its text; on one core the same bug panics.

## Requirements

- R1: `finished` counts each core once per job: a core counts itself only while it runs a job (normal end or panic inside the job).
- R2: After a core failed, `all`/`run_guarded` return only when no other core works in the memory of the job; test with 4 parts: core 1 done, core 2 panics, core 3 still working, leader waits for core 3.
- R3: The error names the failing core's panic text: `Error::Solver("a core of the solver failed: <text>")`; a panic of the leader gives its own text.

## Edge cases and errors

- Panic payload not a string: text `unknown panic`.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/compiled/team.rs`, `run.rs`.

## Out of scope

- Other changes of the cleanup 203.

## Decisions and assumptions

- 2026-12-18: found by cleanup 203; details and reproduction in `tickets/archive/203-cleanup/SUMMARY.md`.
