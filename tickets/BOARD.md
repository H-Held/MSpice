# Ticket board

Last updated: 2026-12-02. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 003 | [Missing test pairs](003-test-pairs/rd.md) | ready | medium | - | dev | none (002 done) |
| 004 | [SIL-00 part 1: protocol draft](004-protocol-draft/rd.md) | ready | hard | - | dev | none |
| 005 | [Own maths library](005-math-library/rd.md) | ready | expert | - | dev | none |
| 006 | [Own sparse LU as default solver](006-sparse-lu/rd.md) | ready | expert | - | dev | none |
| 007 | [Fewer matrix copies and allocations](007-fewer-matrix-copies/rd.md) | ready | medium | - | dev | none |
| 008 | [Several CPU cores inside one run](008-threads-in-one-run/rd.md) | blocked | expert | - | dev | 006: own sparse LU on `dev` |

## Can start now

- 005: one of the first (Henry, 2026-12-01). Option C chosen (2026-12-02): merges
  together with the engine ticket that switches to it, see its `rd.md`.
- 003, 004
- 006, 007: merge early, both change `linear_solver.rs`.

## Waiting (and why)

- 008: needs the own sparse LU from 006 on `dev`.

LoHuWiKa#002 is done (2026-12-02). New feature tickets need no `Needs: LoHuWiKa#002`.

## Stale locks

None.

## Open decisions

None.

## Test changes

Entries stay after archiving.

- 001: TC-001-1, CLI golden test, see [TEST_CHANGES.md](../docs/TEST_CHANGES.md)
