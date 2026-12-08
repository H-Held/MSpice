# 006 - Progress

Updated: 2026-12-08 09:30 UTC

## State

Base: `dev` `a5bd45b` (lock commit; code = `296d788`). 007 not merged yet
(paused, decision 2026-12-08-007): rebase or merge 007 later, re-measure then.

Done: `crates/mspice-core/src/sim/sparse_lu.rs` (own sparse LU), backend choice
in `linear_solver.rs`, stats in `transient.rs`/`mod.rs`, tests
`crates/mspice-core/tests/sparse_lu.rs` (R3 and checks C2, C4, C11 to C13).

## Next step

Golden pins `Dense` (TC-006-1), R4b test, measure `N_MIN`/`D_MAX`, callgrind
of bench and golden circuits, docs.

## Design

- Column order: minimum degree on `A + A^T` (explicit elimination graph).
- `analyze`: left-looking LU (Gilbert-Peierls), threshold partial pivoting,
  diagonal kept while `>= 0.1 * max` of its column. Explicit zeros stay in the
  structure.
- `refactor`: same pivot order and structure, no graph search. Bad pivot:
  `< 0.01 * max` of its column, `< 1e-20`, or not finite.
- `LinearSolver`: new pattern or bad pivot -> analysis (counted in
  `symbolic_analyses`); analysis fails -> dense LU (counted in
  `sparse_fallbacks`).
- `Auto`: sparse for `n >= SPARSE_N_MIN` and density `<= SPARSE_DENSITY_MAX`.
  `Klu`: always sparse (assumed: closest meaning of "KLU").

## Decisions and assumptions

- 2026-12-08: `LinearBackend::Klu` = always own sparse LU, dense only as
  fallback. Before it was dense LU. Reason: the name asks for sparse LU.
- 2026-12-08: singular limit `|pivot| < 1e-20` as dense LU.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p mspice-core --test sparse_lu` | 7 passed; 235 matrices, worst residual 1.31e-16 |

## Test changes

None yet. Planned: TC-006-1 (golden `Dense` pins, approved by Henry 2026-12-02).

## Open problems
