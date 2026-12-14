# 009 - Engine uses own maths library, new golden data from C++ with the same maths - Eval

## Setup

Windows GNU: set the MSYS2 linker first, see
[TESTING.md](../../docs/TESTING.md). Linux: Debian 12 (Docker
`rust:1.100-slim-bookworm` is fine). New `CARGO_TARGET_DIR` per system. C++
engine: `git worktree add ../lohuwika-cpp 759ab38`, build commands in
[engine-golden/README.md](../../engine-golden/README.md#generating-commands).
"Temporary copy": copy of the branch outside the checkout. Delete it after the
check.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R3 | positive | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| C2 | R1, R3 | negative | temporary copy: add `let _ = 1.0f64.exp();` in `crates/lohuwika-core/src/lib.rs`, run clippy as C1 | exit not 0, message names `f64::exp` and `use lohuwika-math, see LoHuWiKa#009` |
| C3 | R1 | positive | `grep -rnE "f64::(exp\|ln\|ln_1p\|powf\|sin\|cos\|atan\|tanh\|sinh\|cosh\|cbrt)\b" crates/lohuwika-core/src crates/lohuwika-spice/src` | no hit outside `#[allow(clippy::disallowed_methods)]` blocks; each allowed block has a comment |
| C4 | R2 | positive | `powi` evidence: hash test or `lohuwika-math::powi` test on Windows and Linux | same hash on both; decision recorded in `SUMMARY.md` |
| C5 | R2 | negative | temporary copy: change the multiplication order of `powi` (or add `1e-300` to one result) | hash differs from the expected value, test fails |
| C6 | R4, R5 | positive | build and run the generator (Windows and Linux) | check file equal to the `lohuwika-math` list, bit for bit; exit 0 |
| C7 | R4, R5 | negative | temporary copy: remove the routing of `std::pow` only, run the generator | exit 1, stderr starts with `maths mismatch: pow`, no file in `engine-golden/cases/` changed |
| C8 | R6 | positive | `git diff --no-index` of the Windows and the Linux output folders | no difference |
| C9 | R6 | negative | temporary copy: change one sample of one Linux output file by 1 ulp, compare as C8 | difference found, names file and line |
| C10 | R7 | positive | `cargo test --release --locked -p lohuwika-core --test golden` and the CLI golden test, Windows and Linux | all 73 cases and all CLI cases pass on both |
| C11 | R7 | negative | temporary copy: in `crates/lohuwika-core` route `exp` back to `std` (allow the lint), golden test on Linux | at least one case fails, so the test detects other maths |
| C12 | R8 | positive | `git diff <merge base> -- crates/lohuwika-core/tests/golden.rs` and the CLI golden test file | no change of tolerances, limits or comparison code |
| C13 | R8 | negative | temporary copy: set the relative limit to 1e-6, run C12 | the diff shows the change, so C12 detects loosened limits |
| C14 | R9 | positive | instruction counts (commands below): `bench_circuits` 5 cases, Base and branch, Linux | each `Ir(branch) <= 1.02 * Ir(Base)`; values in `SUMMARY.md` |
| C15 | R9 | negative | temporary copy: add a dummy loop of 10^6 `lohuwika_math::exp` calls per time step, count as C14 | at least one case over 1.02, so C14 detects a slowdown |

Instruction count (Linux, valgrind installed):
`cargo build --release --locked -p lohuwika-core --example bench_circuits`, then
`valgrind --tool=callgrind --callgrind-out-file=cg.out target/release/examples/bench_circuits <case> 1`
and `callgrind_annotate cg.out | grep 'PROGRAM TOTALS'`.

## Required tests

- all, on Windows GNU (MSYS2 linker) and Linux.

## Done when

- All checks and required tests pass on Windows and Linux. Then 005 and 009 go
  to `dev` together.
