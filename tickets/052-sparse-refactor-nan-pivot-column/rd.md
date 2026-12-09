# 052 - Sparse LU refactor rejects a NaN below the pivot

- Status: in-progress
- Difficulty: medium (numerics, fallback path)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 048)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/052-sparse-refactor-nan-pivot-column
- Merge into: dev
- Needs: none
- Related: 048 (finding F26)
- Decision: none
- Version impact: Z

## Goal

`SparseLu::refactor` computes the column maximum `amax` with `f64::max`,
which skips NaN. A NaN below a finite pivot (finite inputs, overflow in the
update, for example entries near 1e308) is then not `bad pivot`: the refactor
succeeds with NaN in `L`, and `LinearSolver` reports `non-finite MNA result`
instead of taking the new analysis and the dense fallback. `analyze` already
rejects non-finite candidates.

## Requirements

- R1: `refactor` returns `bad pivot` when any candidate in the pivot column is
  NaN or infinite, like `analyze`.
- R2: `LinearSolver` then takes its existing path after `bad pivot` (new
  analysis, dense fallback); the run gives the same result as the dense
  backend or the dense error text.
- R3: Results of all existing circuits unchanged (golden, bench checksums).

## Edge cases and errors

- Pivot itself NaN: already `bad pivot` (unchanged).

## Affected areas

- `crates/mspice-core/src/sim/sparse_lu.rs` (`refactor`).
- `crates/mspice-core/tests/sparse_lu.rs`.

## Out of scope

- Pivot tolerance `REFACTOR_TOL`, `PIVOT_MIN`.

## Decisions and assumptions

- 2026-12-08: found by review, not reproduced in a circuit (assumed
  reachable only with extreme magnitudes).
