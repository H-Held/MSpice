# 007 - Progress

Updated: 2026-12-08 07:00 UTC

## State

Lock set. Base `296d788` measured (callgrind, Docker `rust:1.100-slim-bookworm`).

Base, Linux, callgrind Ir:

| Case | Total | memcpy+memmove | malloc+free+realloc+_int_* | Checksum |
|---|---|---|---|---|
| bench_rc_ladder_10 | 18,779,099 | 831,070 | 3,140,734 | efdb8e705b16caf4 |
| bench_rc_ladder_100 | 623,849,516 | 168,660,243 | 4,531,621 | c274d44d218c6472 |
| bench_diode_chain_20 | 45,490,876 | 1,309,894 | 2,230,993 | 40ca10fe1d997f11 |
| bench_mos_bank_4 | 333,919,249 | 7,837,667 | 29,615,433 | e2cbd93d2e12a28e |
| bench_mos_bank_32 | 3,792,647,707 | 698,319,446 | 37,890,287 | a3d27e7f3e76b3ee |

Where memcpy comes from (caller tree, `bench_rc_ladder_100`): `dense_factor`
`lu.extend_from_slice` 83.2 M, `factor` (inlined in `Engine::step`)
`original.extend_from_slice` 83.4 M. valgrind counts `rep movsb` per byte, so one
n x n copy costs about 8 Ir per entry. Allocations: mostly `State::clone`
(97,024 calls in `bench_mos_bank_4`) and `calloc` of `vec![0.0; n]`.

## Next step

Implement plan below, measure, eval checks.

## Plan

- `LinearSolver`: keep `original` as sorted (index, value) list of entries whose
  bits are not `+0.0`, captured in the same pass that loads `lu`. No n x n
  `memcpy`. `matches` walks the list, zero runs checked vectorised. Plan
  fallback rebuilds dense `lu` from the list (exact bits, `-0.0` kept).
- `solve_in_place` (crate-internal); `solve(Vec)` wraps it. Plan path keeps one
  reusable RHS copy, no `to_vec`/`clone`.
- `Engine::step` writes into a caller buffer (`out`), Newton buffers (guess,
  rhs, charges) reused. Run loop swaps states instead of cloning.

## Decisions and assumptions

- 2026-12-08: `solve_in_place` is `pub(crate)`, not public. R5: no new public
  API needed.

## Rejected approaches

- Swap engine matrix with `original`: removes one copy only; `lu` copy stays,
  R2 (25 %) not reachable.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
