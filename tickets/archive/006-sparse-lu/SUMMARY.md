# 006 - Summary

- Result: done. Own sparse LU `crates/lohuwika-core/src/sim/sparse_lu.rs` (no
  dependency): minimum degree order on `A + A^T`, left-looking LU
  (Gilbert-Peierls) with threshold partial pivoting (`PIVOT_TOL` 0.1),
  refactor with fixed pivot order (`REFACTOR_TOL` 0.01). `LinearBackend::Auto`
  uses it for `n >= 8` and density `<= 0.2`, else dense LU; `Klu` always
  sparse. New pattern or bad pivot: new analysis; analysis fails: dense LU.
  Stats `sparse_symbolic_analyses`, `sparse_fallbacks`, backend `sparse-LU`.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`8193fbc`),
  replaced by this summary.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-08 | `LinearBackend::Klu` = always own sparse LU, dense only as fallback | the name asks for sparse LU |
| 2026-12-08 | `SPARSE_N_MIN` 8, `SPARSE_DENSITY_MAX` 0.2 | measured: below 8 gain under 0.2 us per factor and BJT golden circuits (n 6) move 4.6e-6 against dense; above density 0.2 fill-in loses (1.4 to 4 times) |
| 2026-12-08 | Golden cases pin `Dense` through a thread-local override in the `run` helper (TC-006-1); R4b test runs all circuits with `Auto` | same circuits, no copy of the 73 builders |
| 2026-12-08 | C9b one process per circuit | heap state of a long test process moves small circuits by up to 3 % |
| 2026-12-08 | Merge with 007: sparse path stores the factored matrix with `capture_original` and solves in place | 007 keeps the factored matrix sparse and has no `original` copy |
| 2026-12-08 | `settings.rs` doc of `prefer_sparse`, `transient.rs` stats wiring, `sim.rs` module line | needed for R6 stats; outside "Affected areas" by one line each |

## Rejected approaches

- `SparsePlan` as default: Henry's choice (rd).
- Fill guard (dense when `nnz(L+U)` large): density limit enough for MNA.

## Measurements after merge of `dev` (007), callgrind, Docker `rust:1.100-slim-bookworm`

Base `dev` `1626016` (code of `28b3b84`), branch `e73d60f`. Total Ir ratio
branch / Base.

| Case | Ratio | Limit (C9) |
|---|---|---|
| bench_rc_ladder_10 | 1.015 | 1.02 (dense) |
| bench_rc_ladder_100 | 0.317 | 0.40 |
| bench_diode_chain_20 | 0.601 | 1.02 |
| bench_mos_bank_4 | 1.011 | 1.02 (dense) |
| bench_mos_bank_32 | 0.504 | 0.60 |

C9b (73 golden circuits, one process each, branch with `Auto`): max 1.0156
(`bench_rc_ladder_10`, dense), 0 over 1.02; sparse circuits
`bench_rc_ladder_100` 0.314, `correctness_led_ladder6` 0.455,
`bench_mos_bank_32` 0.503, `bench_diode_chain_20` 0.596. The dense overhead
rose from 0.8 % to 1.5 % because 007 made Base cheaper (density count per
factor stays). C10 (temp copy `Auto` -> dense): `rc_ladder_100` 1.000.
Before the merge (Base `296d788`): 1.008, 0.369, 0.620, 1.008, 0.508.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `e73d60f`) | 636 passed, 1 failed, 4 ignored; the failure is the golden test with the 4 known Linux cases (decision 2026-12-01-001, LoHuWiKa#044), same values as Base |
| `cargo test --release --locked -p lohuwika-core --test sparse_lu` | 7 passed |
| `cargo fmt --all --check` | pass |
| CI run 48066935837 on `e73d60f` | windows-latest success (fmt, clippy, all tests incl. golden 73/73 and R4b); ubuntu-latest fmt and clippy success, test fails only on the known golden cases; cargo deny success |

Checks C1 to C8c, C11 to C13 pass (last `PROGRESS.md`); C9, C9b, C10 again
after the merge (above).

## Test changes

- TC-006-1: golden cases pin `LinearBackend::Dense` (`docs/TEST_CHANGES.md`,
  board). Proof: without the pin of `bench_rc_ladder` the test fails on
  `sparse_symbolic_analyses` (C8).

## Not verified, open points

- Windows: CI only (no desktop Windows run); instruction counts Linux only.
- Point-wise relative error of `Auto` against dense for sensitive circuits:
  BJT circuits stay dense through `SPARSE_N_MIN`.
