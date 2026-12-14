# 007 - Fewer matrix copies and allocations per step - Eval

## Setup

Windows GNU: linker as in [TESTING.md](../../../docs/TESTING.md). New
`CARGO_TARGET_DIR`.

Checksums: `cargo run --release --locked -p lohuwika-core --example bench_circuits -- <case> 1`
for `bench_rc_ladder_10`, `bench_rc_ladder_100`, `bench_diode_chain_20`,
`bench_mos_bank_4`, `bench_mos_bank_32`, on Base and branch. Last field = checksum.

Instruction count (Linux, or Docker image `rust:1.100-slim-bookworm` with a copy
of the code inside the container, not a mounted folder;
`apt-get install -y valgrind`):

```sh
cargo build --release --locked -p lohuwika-core --example bench_circuits
B=target/release/examples/bench_circuits
for c in bench_rc_ladder_10 bench_rc_ladder_100 bench_diode_chain_20 bench_mos_bank_4 bench_mos_bank_32; do
  valgrind --tool=callgrind --callgrind-out-file=cg.$c.out $B $c 1 >/dev/null 2>&1
  callgrind_annotate --inclusive=no --threshold=100 cg.$c.out > self.$c.txt
done
```

Count of a function group = sum of its lines in `self.<case>.txt`. Ratio = branch / Base.
"Temporary copy": copy of the branch outside the checkout. Delete it after the
check.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | checksums on Base and branch, Windows and Linux | all 5 equal per system |
| C2 | R1 | negative | temporary copy: swap the order of two additions in the stamp of one resistor, checksums | at least one checksum differs from Base |
| C3 | R1 | positive | `cargo test --release --locked -p lohuwika-core --test golden`; `cargo test --release --locked -p lohuwika-cli` | same pass/fail per case as Base |
| C4 | R2 | positive | instruction count on Base and branch | `__memcpy*` + `__memmove*` ratio `<= 0.25` for `bench_rc_ladder_100` and `bench_mos_bank_32`, `<= 1.00` for the others |
| C5 | R2 | negative | instruction count of Base against itself | ratio `1.00`, so C4 does not pass without a change |
| C6 | R3 | positive | instruction count on Base and branch | `malloc` + `free` + `realloc` + `_int_*` ratio `<= 0.50` in every case |
| C7 | R3 | negative | temporary copy: add `let _v = vec![0.0f64; n];` once per Newton step, allocation count against the branch | alloc ratio copy/branch `> 1.30` in every case |
| C8 | R4 | positive | instruction count on Base and branch | total ratio `<= 1.00` in every case |
| C9 | R4 | negative | temporary copy: add `let _c = self.mna_a.clone();` once per Newton step, instruction count against the branch | total ratio copy/branch `> 1.10` in `bench_rc_ladder_100` |
| C10 | R5 | positive | `git diff --stat <base>..HEAD -- crates/*/tests` and diff of all `pub fn`, `pub struct`, `pub enum` lines | no test file changed, no `pub` line removed or changed |
| C11 | R5 | negative | unit test: plan backend fails in `solve` (inaccurate factors), compare with dense result | same bits as Base, no panic |
| C12 | R1 | negative | singular matrix, wrong RHS size | texts `MNA singular or ill-conditioned matrix` and `incorrect RHS size`, `matches` false after the failing factor |

## Required tests

- `cargo test --release --locked -p lohuwika-core --test golden`
- `cargo test --release --locked -p lohuwika-cli`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`

## Done when

- All checks and required tests pass on Windows and Linux. Only files of
  "Affected areas" changed. Shares and ratios of Base and branch in
  `PROGRESS.md`.
