# 006 - Own sparse LU as default solver - Eval

## Setup

Windows GNU: linker as in [TESTING.md](../../../docs/TESTING.md). New
`CARGO_TARGET_DIR`.

Instruction count (Linux, or Docker image `rust:1.100-slim-bookworm` with a copy
of the code inside the container, not a mounted folder;
`apt-get install -y valgrind`):

```sh
cargo build --release --locked -p lohuwika-core --example bench_circuits
B=target/release/examples/bench_circuits
for c in bench_rc_ladder_10 bench_rc_ladder_100 bench_diode_chain_20 bench_mos_bank_4 bench_mos_bank_32; do
  valgrind --tool=callgrind --callgrind-out-file=cg.$c.out $B $c 1 >/dev/null 2>&1
  echo "$c $(callgrind_annotate cg.$c.out | grep 'PROGRAM TOTALS')"
done
```

Run once on Base (`dev` commit the branch starts from) and once on the branch,
same machine and container. Ratio = branch / Base.
Noise: instruction counts do not depend on other programs. Measured 2026-12-02
on `dev`: same binary idle and with 32 busy loops differs by at most 0.002 %,
wall time by a factor of 2 to 6. So no repeat runs are needed, but Base and
branch must use the same toolchain and build flags.
Reachable: the existing `SparsePlan` as default gives the ratios
`bench_rc_ladder_100` 0.38 and `bench_mos_bank_32` 0.56, but 1.01 for
`bench_mos_bank_4` (2026-12-02, `dev`).
"Temporary copy": copy of the branch outside the checkout. Delete it after the
check.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo tree --locked -p lohuwika-core -e normal,build` on Base and branch | same output |
| C2 | R1 | negative | unit test with a pattern change after the first factor (new entry stamped) | new symbolic analysis counted, result residual `<= 1e-12`, no stale reuse |
| C3 | R2 | positive | run `bench_rc_ladder_100` with default `Settings`, read stats | `backend` is `sparse-LU` |
| C4 | R2 | negative | same with `linear_backend: LinearBackend::Dense`; a circuit with `n < N_MIN`; a circuit with density `> D_MAX`, each with default settings | all three `backend` `dense-LU` |
| C5 | R3 | positive | `cargo test --release --locked -p lohuwika-core sparse_lu` | exit 0, at least 200 matrices, every residual `<= 1e-12` |
| C6 | R3 | negative | temporary copy: change one value of `L` after factor, run C5 | exit not 0, the test names the matrix and the residual |
| C7 | R4 | positive | `cargo test --release --locked -p lohuwika-core --test golden` on Base and branch; `git diff <base> -- engine-golden/cases` | every case that passes on Base passes on the branch; no golden file changed; `golden.rs` diff only adds the `Dense` pins and the R4b test; `TC-006-1` in `docs/TEST_CHANGES.md` |
| C8 | R4 | negative | temporary copy: remove the `Dense` pin of one golden case, run the golden test | exit not 0, the case fails on `backend` |
| C8b | R4b | positive | run the R4b test | exit 0, all golden circuits checked, at least one with `backend` `sparse-LU` |
| C8c | R4b | negative | temporary copy: drop pivoting in the sparse LU, run the R4b test | exit not 0, names the circuit and the value |
| C9 | R5 | positive | instruction count from Setup | ratios: `bench_rc_ladder_100 <= 0.40`, `bench_mos_bank_32 <= 0.60`, others `<= 1.02` |
| C9b | R5 | positive | instruction count of every golden circuit with default `Settings`, Base and branch (callgrind `--toggle-collect` on the case function, or one run per circuit) | no circuit `> 1.02` |
| C10 | R5 | negative | temporary copy: map `Auto` to dense LU, instruction count | `bench_rc_ladder_100` ratio `> 0.95`, so C9 fails |
| C11 | R6 | positive | unit test that forces one bad pivot | `sparse_fallbacks` and `sparse_symbolic_analyses` each count up by the expected value |
| C12 | R6 | negative | singular matrix (two equal rows) with default backend | `Error::Solver`, text `MNA singular or ill-conditioned matrix`, `matches` false |
| C13 | R1 | negative | matrix with NaN; matrix of wrong size | texts `MNA has NaN or infinite coefficients` and `invalid MNA matrix dimensions` |

## Required tests

- `cargo test --release --locked -p lohuwika-core --test golden`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`

## Done when

- All checks and required tests pass on Windows and Linux. Only files of
  "Affected areas" changed. Instruction counts of Base and branch in
  `PROGRESS.md`.
