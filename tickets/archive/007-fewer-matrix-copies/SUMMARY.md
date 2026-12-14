# 007 - Summary

- Result: done. `LinearSolver` keeps the factored matrix sparse (no `n x n`
  copy into `original` or `lu`), crate-internal `factor_sparse`,
  `matches_sparse`, `solve_in_place`; `Engine::step` writes into a caller
  `State`, Newton buffers reused, run loop swaps states. Public API unchanged.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: `PROGRESS.md` on the ticket branch (`194ac11`),
  replaced by this summary.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-08 | `solve_in_place`, `factor_sparse`, `matches_sparse` are `pub(crate)` | R5: no new public API |
| 2026-12-08 | Engine passes the stamp positions sorted; outside them the matrix is `+0.0` | `mna_a` starts zero, only touched entries are written |
| 2026-12-08 | `lu` zeroed row by row, not one `memset` | valgrind counts `rep stosb` per byte: `diode_chain_20` total 1.044, R4 fails |
| 2026-12-08 | Henry, decision 2026-12-08-007 option A: C7 and C9 compare the worse copy with the branch (C7 alloc `> 1.30` every case, C9 total `> 1.10` in `rc_ladder_100`); R3, R4 unchanged | [decision](../../../decisions/closed/2026-12-08-007-negative-checks-c7-c9.md) |

## Rejected approaches

- Swap engine matrix with `original`: removes one copy only, R2 not reachable.
- Fused loop `lu[i] = m[i]` plus list of non-zeros: `diode_chain_20` total 1.067.
- Write only non-zero LU entries (branch per entry): Ir 0.97 to 0.73, but wall
  time `mos_bank_32` +12 %, `rc_ladder_100` +4 % (mispredicts).
- Back substitution with `split_at_mut` and `zip`: no gain.

## Results (callgrind, Docker `rust:1.100-slim-bookworm`, Base `296d788`, branch `de0bce4`)

Ratio branch / Base; no crate file changed after `de0bce4` (later commits:
`tickets/`, merge of `dev` with `Cargo.lock` `serde_json`, not used by
`lohuwika-core`).

| Case | Total (R4 `<= 1.00`) | memcpy+memmove (R2) | alloc (R3 `<= 0.50`) | C7 copy/branch alloc (`> 1.30`) | C9 copy/branch total |
|---|---|---|---|---|---|
| rc_ladder_10 | 0.871 | 0.374 | 0.178 | 1.35 | 1.03 |
| rc_ladder_100 | 0.748 | 0.009 (`<= 0.25`) | 0.169 | 1.36 | 1.179 (`> 1.10`) |
| diode_chain_20 | 0.979 | 0.193 | 0.090 | 2.73 | 1.02 |
| mos_bank_4 | 0.944 | 0.314 | 0.053 | 4.65 | 1.02 |
| mos_bank_32 | 0.844 | 0.014 (`<= 0.25`) | 0.037 | 8.45 | 1.11 |

Base memcpy shares 4.4, 27.0, 2.9, 2.3, 18.4 %; branch 1.9, 0.3, 0.6, 0.8,
0.3 %. Wall time not reliable on the shared machine; no speed claim beyond
instruction counts.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, after merge of `dev`, `27d1ab1`) | 627 passed, 1 failed, 4 ignored; the failure is the golden test with the 4 known Linux cases of decision 2026-12-01-001, values identical to Base (LoHuWiKa#044) |
| `cargo test --release --locked -p lohuwika-cli` | 14 passed |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | CI (Rust 1.100) pass on ubuntu-latest and windows-latest. Local clippy 1.97: only `manual_range_contains` in `lohuwika-libformat/src/part/params.rs:308`, untouched file, also on Base |
| C1 checksums Linux, Base = branch | `efdb8e705b16caf4`, `c274d44d218c6472`, `40ca10fe1d997f11`, `e2cbd93d2e12a28e`, `a3d27e7f3e76b3ee` |
| C1 checksums Windows build (`x86_64-pc-windows-gnu`) under Wine 11.11, Base = branch | same 5 values. Not a desktop Windows |
| CI run 48065045339 on `27d1ab1` | windows-latest success (fmt, clippy, all tests incl. golden 73/73); ubuntu-latest fmt and clippy success, test fails only on the known golden cases (same values as `dev`); cargo deny success |

Checks C2 to C6, C8, C10 to C12 passed (last `PROGRESS.md`). C7, C9 pass
under option A (table).

## Test changes

None.

## Not verified, open points

- C1 on a real Windows desktop: only Windows CI tests and Wine checksums.
- Golden test on Linux stays red until LoHuWiKa#044 merges.
