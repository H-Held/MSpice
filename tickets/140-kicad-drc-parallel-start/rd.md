# 140 - KiCad DRC tests: parallel first start of kicad-cli fails

- Status: in-progress
- Difficulty: easy (one lock in the test helper)
- Task: none
- Requested by: DennisPockrandt (found by the first `kicad-drc` CI run, on 133)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/140-kicad-drc-parallel-start
- Merge into: dev
- Needs: none
- Related: 107, 133
- Decision: none
- Version impact: none

## Goal

The `kicad-drc` CI job (active since 2026-12-13) passes on a fresh runner.
Its first run (ticket/133-cleanup, run 49270629164) failed all 4 tests:
4 `kicad-cli` processes start at once, each creates its config folders
(`~/.config/kicad`, `~/.local/share/kicad/...`), the losers end with
`Directory ... couldn't be created (error 17: File exists)` and write no
DRC report.

## Requirements

- R1: `crates/mspice-route/tests/common/mod.rs` `kicad_drc` runs one
  `kicad-cli` at a time (process-wide lock), so the 4 tests pass with a
  fresh `HOME` and default test threads.
- R2: Results unchanged: same boards, same checks, no test removed or
  weakened.

## Edge cases and errors

- A test panics while holding the lock: the next test still runs
  (poisoned lock is taken over).

## Affected areas

- `crates/mspice-route/tests/common/mod.rs`.

## Out of scope

- `.github/workflows/kicad-drc.yml`.

## Decisions and assumptions

- 2026-12-14: lock in the test helper instead of `--test-threads=1` in the
  workflow (protected file not needed).
