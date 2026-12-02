# Ticket board

Last updated: 2026-12-02. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 001 | [Rust rewrite R0 to R4](001-rust-rewrite/rd.md) | blocked | expert | - | rust | none |
| 002 | [Rust takeover](002-rust-takeover/rd.md) | blocked | hard | - | main via dev | 001: R4 accepted |
| 003 | [Missing test pairs](003-test-pairs/rd.md) | blocked | medium | - | dev | 002: accepted Rust code on `dev` |
| 004 | [SIL-00 part 1: protocol draft](004-protocol-draft/rd.md) | ready | hard | - | dev | none |
| 005 | [Own maths library](005-math-library/rd.md) | ready | expert | - | dev | none |
| 006 | [Own sparse LU as default solver](006-sparse-lu/rd.md) | ready | expert | - | dev | none |
| 007 | [Fewer matrix copies and allocations](007-fewer-matrix-copies/rd.md) | ready | medium | - | dev | none |
| 008 | [Several CPU cores inside one run](008-threads-in-one-run/rd.md) | blocked | expert | - | dev | 006: own sparse LU on `dev` |

## Can start now

- 005: one of the first (Henry, 2026-12-01). Its merge waits until the golden
  test is green on Linux, see 001.
- 004
- 006, 007: exception from `Needs: MSpice#002` (Henry, 2026-12-02). Merge
  early, both change `linear_solver.rs`.

## Waiting (and why)

- 001: code is done, acceptance is not. Golden test fails on Linux, decision
  open. Handled by teammate, claim pending. No one else starts it.
- 002: code is already on `dev` and `main`. Needs the acceptance of 001 and a
  decision.
- 003: needs the accepted Rust code from 002 on `dev`.
- 008: needs the own sparse LU from 006 on `dev`.

New feature tickets get `Needs: MSpice#002`. Exceptions:
[product plan](../docs/PRODUCT_PLAN.md#order), 005 (Henry's order,
2026-12-01), 006 to 008 (Henry's order, 2026-12-02).

## Stale locks

None.

## Open decisions

- 001: [golden data on Linux](../decisions/open/2026-12-01-001-golden-linux.md)

## Test changes

Entries stay after archiving.

- 001: TC-001-1, CLI golden test, see [TEST_CHANGES.md](../docs/TEST_CHANGES.md)
