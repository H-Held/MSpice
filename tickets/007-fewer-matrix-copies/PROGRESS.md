# 007 - Progress

Updated: 2026-12-08 08:40 UTC

## State

Code done (`de0bce4`). R1 to R5 pass. Merge waits for
[decision 2026-12-08-007](../../decisions/open/2026-12-08-007-negative-checks-c7-c9.md):
negative checks C7 and C9 cannot pass as written, because the branch is far below
the limits of R3 and R4. Ticket `paused`, lock released.

## Next step

After Henry's answer: lock again, merge `dev`, run tests, write `SUMMARY.md`,
merge. If C7/C9 change: run them as answered (setup below, about 10 min each).

## What changed

- `LinearSolver` keeps the factored matrix sparse: ascending positions and
  values, every other entry `+0.0`. No `n x n` copy into `original`.
  `matches` walks this list (zero runs checked without early exit).
- `lu` built from the sparse copy: rows zeroed, then scatter. No `n x n` copy
  into `lu`.
- Crate-internal `factor_sparse`, `matches_sparse` (`O(nnz)` with the sorted
  stamp positions of the engine), `solve_in_place`. Public API unchanged.
- `solve` (plan path): one reusable RHS copy, no `to_vec`/`clone`, no new `x`.
- `Engine::step` writes into a caller `State`; Newton buffers reused. Run loop
  swaps states instead of `clone`.

## Results (callgrind, Docker `rust:1.100-slim-bookworm`, Base `296d788`)

Ratio branch / Base. Limits: memcpy `<= 0.25` for `rc_ladder_100` and
`mos_bank_32`, else `<= 1.00`; alloc `<= 0.50`; total `<= 1.00`.

| Case | Total | memcpy+memmove | malloc+free+realloc+_int_* | Checksum (Base = branch) |
|---|---|---|---|---|
| bench_rc_ladder_10 | 0.871 | 0.374 | 0.178 | efdb8e705b16caf4 |
| bench_rc_ladder_100 | 0.748 | 0.009 | 0.169 | c274d44d218c6472 |
| bench_diode_chain_20 | 0.979 | 0.193 | 0.090 | 40ca10fe1d997f11 |
| bench_mos_bank_4 | 0.944 | 0.314 | 0.053 | e2cbd93d2e12a28e |
| bench_mos_bank_32 | 0.844 | 0.014 | 0.037 | a3d27e7f3e76b3ee |

Base absolute Ir (total / memcpy / alloc): rc_ladder_10 18,779,099 / 831,070 /
3,140,734; rc_ladder_100 623,849,516 / 168,660,243 / 4,531,621; diode_chain_20
45,490,876 / 1,309,894 / 2,230,993; mos_bank_4 333,919,249 / 7,837,667 /
29,615,433; mos_bank_32 3,792,647,707 / 698,319,446 / 37,890,287.

Base shares memcpy: 4.4 %, 27.0 %, 2.9 %, 2.3 %, 18.4 %. Branch shares: 1.9 %,
0.3 %, 0.6 %, 0.8 %, 0.3 %.

Cache and branch simulation (`--cache-sim=yes --branch-sim=yes`,
`mos_bank_32`, variant with one `memset`): data reads -48 %, writes -37 %, D1
misses -27 %, branches -27 %, mispredicts -6 %.

Wall time (Linux, release, `taskset`, minimum of 21 runs, machine under
foreign load of about 8 to 10): `rc_ladder_100` 30.5 ms Base, 30.3 ms branch;
`mos_bank_4` 20.3 / 20.7 ms; `mos_bank_32` 184 / 190 ms. Not reliable: load
varied, code layout alone moves about 9 points (006 rd). No speed claim
beyond the instruction counts.

## Eval checks

| # | Result |
|---|---|
| C1 | Linux pass (table). Windows not run. |
| C2 | pass: first resistor stamped last, `mos_bank_4` `8973b5a347c76b99`, `mos_bank_32` `d29976f6e58db049` differ |
| C3 | Linux: golden same 4 known failures as Base, identical numbers; `mspice-cli` 14 passed |
| C4 | pass (table) |
| C5 | pass: Base against itself 1.00 (same file) |
| C6 | pass (table) |
| C7 | **not passed**: `let _v = vec![0.0f64; n];` per Newton iteration gives alloc ratio vs Base 0.230 to 0.313, not `> 0.50`. Against the branch: 1.35 to 8.45 |
| C8 | pass (table) |
| C9 | **not passed**: `let _c = self.mna_a.clone();` per Newton iteration gives total vs Base 0.881 in `rc_ladder_100`, not `> 1.00`. Against the branch: 1.179, memcpy 57x |
| C10 | pass: no file under `crates/*/tests` changed; only `pub(crate)` lines added |
| C11 | pass: unit test `plan_failure_in_solve_falls_back_to_dense_bits` |
| C12 | pass: unit tests `failing_sparse_factor_reports_and_does_not_match`, `wrong_rhs_size_in_place_is_rejected` |

## Decisions and assumptions

- 2026-12-08: `solve_in_place`, `factor_sparse`, `matches_sparse` are
  `pub(crate)`. R5: no new public API.
- 2026-12-08: engine passes the stamp positions sorted (`mna_nonzero`, sorted
  again only when `mna_touched` grows). Outside them the matrix is `+0.0`:
  `mna_a` starts zero and only touched entries are written.
- 2026-12-08: `lu` zeroed row by row. One `memset` is the same speed, but
  valgrind counts `rep stosb` per byte: `diode_chain_20` total 1.044, R4 fails.

## Rejected approaches

- Swap engine matrix with `original`: removes one copy only, R2 not reachable.
- Fused loop `lu[i] = m[i]` plus list of non-zeros: `diode_chain_20` total
  1.067 (small `memcpy` is cheap).
- Write only non-zero LU entries (branch per entry): Ir 0.97 to 0.73, but wall
  time `mos_bank_32` +12 %, `rc_ladder_100` +4 % (mispredicts).
- Back substitution with `split_at_mut` and `zip`: no gain, kept index loop.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `de0bce4`) | 627 passed, 1 failed, 4 ignored |
| same on Base `296d788` (own `CARGO_TARGET_DIR`) | 621 passed, 1 failed, 4 ignored |
| `cargo test --release --locked -p mspice-cli` | 14 passed, 0 failed |
| `cargo test --release --locked -p mspice-core --lib linear_solver` | 6 passed (new) |
| `cargo clippy -p mspice-core -p mspice-cli -p mspice-spice --all-targets --locked -- -D warnings` | pass, also `--target x86_64-pc-windows-gnu` for `mspice-core` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (local clippy 1.97) | Base fails: 4 `needless_range_loop` in `transient.rs` (lines 280, 387, 389, 1083). Branch fixes them (same float order). Branch still fails on `manual_range_contains` in `crates/mspice-libformat/src/part/params.rs:308`, untouched file |
| `cargo fmt --all --check` | pass |

The 1 failure is `all_golden_cases_match_cpp_engine`, the 4 known Linux cases
of decision 2026-12-01-001, same values as Base.

## Test changes

None.

## Open problems

- C7, C9: decision above.
- Windows: tests and checksums not run (no Windows machine here).
- Clippy `manual_range_contains` in `mspice-libformat` with local clippy 1.97;
  not in "Affected areas", not changed. CI toolchain may differ.
