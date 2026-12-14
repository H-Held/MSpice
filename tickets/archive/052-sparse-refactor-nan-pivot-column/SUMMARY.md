# 052 - Summary

- Result: done. `SparseLu::refactor` treats a non-finite candidate below the pivot as `bad pivot`; the solver falls back like for any bad pivot.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: `PROGRESS.md` on the ticket branch (`3e5fb46`),
  replaced by this summary.

## Decisions and assumptions

- 2026-12-09: test matrix (4x4, row-major): analysed with normal values, then
  refactored with `l = 2` below the pivots of columns 0 and 1 and `-1e308`,
  `1e308` above the pivot of column 2. Row 3 of column 2 becomes
  `0 + inf - inf = NaN` while the pivot stays 1. All inputs finite.
- 2026-12-09: C3 uses `b = [1, 2, 0, 4]`: exact solution `[1, 2, 0, -2]`
  is finite, so dense LU succeeds and the sparse backend must give the same.
  Before the fix `Klu` gave `non-finite MNA result`. `Auto` is dense LU at
  n = 4; tested for equality anyway.
- 2026-12-09: R2 (re-analysis and dense fallback) needed no change: the
  existing `bad pivot` path of `LinearSolver` handles it.

## Tests

CI run 48424490593: fmt + clippy + test on ubuntu-latest and
windows-latest, cargo deny: success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 871 passed, 4 ignored (golden test included) |
| `cargo test -p lohuwika-core --test sparse_refactor_nan` | 3 passed; with the old `sparse_lu.rs` all 3 fail |
| `bench_circuits` 5 cases | sample counts and checksums as base (C4) |

## Test changes

None.

## Open points

None.
