# 005 - Own maths library, same bits and equally fast on Windows and Linux - Eval

## Setup

Windows and Linux on the same machine. Windows GNU: set the linker first, see
[TESTING.md](../../docs/TESTING.md). Use a new `CARGO_TARGET_DIR` per system.
Rust 1.80: `rustup toolchain install 1.80.0 --profile minimal`.
"Temporary copy": a copy of the repository outside the checkout. Delete it after
the check.

Build the benchmark:
`cargo build --release --locked -p lohuwika-math --example math_bench`.
Then run it at least 5 times per system.

## Checks

Run C1 to C6 on Windows and on Linux.

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | run the reference generator; `git diff --exit-code`; `cargo test --release --locked -p lohuwika-math` | generator changes no file, all exit 0, at least 300 reference values per function, every limit of R1 kept |
| C2 | R1 | negative | temporary copy: change one reference value per function by 4 ulp, run the same test command | exit not 0, the reference test of every function fails and names function and input |
| C3 | R2 | positive | the special value tests for valid input: zeros, infinities, `exp` limits | every case in `rd.md` passes; zeros are compared by bits |
| C4 | R2 | negative | the special value tests for invalid input: `ln(-1)`, `ln_1p(-1.5)`, `powf(-2, 0.5)`, `sin` and `cos` of both infinities, NaN input of every function | result is NaN, except `powf(NaN, 0)` and `powf(1, NaN)`, which are 1; no panic |
| C5 | R3 | positive | bit hash test, normal build; again with `RUSTFLAGS="-C target-feature=+fma"` on a CPU with FMA | same expected hashes on both systems and in both builds; every runtime path has its own test call |
| C6 | R3 | negative | test that changes one bit of one result before hashing | the hash is different |
| C7 | R4 | positive | `cargo tree --locked -p lohuwika-math -e normal,build,dev`; `cargo deny check`; compare ported files with `THIRD_PARTY.md` | only `lohuwika-math` in the tree, exit 0, every ported file has its full licence text and an entry |
| C8 | R4 | negative | temporary copy: add a GPL-3.0-only crate as dependency, run `cargo deny check licenses` | exit not 0, error `rejected`, names the crate |
| C9 | R5 | positive | run `math_bench` on both systems | exit 0, one line per function of R1 with name, two times and factor |
| C10 | R5 | negative | temporary copy: make `exp` at least 2 times slower than `std`, run `math_bench` | exit 1, output contains `too slow: exp` and the factor |
| C11 | R6 | positive | median of the factor and of the library time per function, at least 5 runs per system | every factor at most 1.70; slower system at most 1.35 times the faster system; all values in `SUMMARY.md` |
| C12 | R6 | negative | same evaluation with the library time of `exp` on one system multiplied by 1.5 | the evaluation reports `exp` as over the 1.35 limit |
| C13 | R7 | positive | `cargo +1.80.0 build --release -p lohuwika-math`, in a temporary workspace with only this crate | exit 0 |
| C14 | R7 | negative | there: add `pub const X: f64 = f64::from_bits(0);`, build again with 1.80.0 | exit not 0, the error names `from_bits` |
| C15 | R8 | positive | `git diff --exit-code <merge base with dev> -- crates/lohuwika-core crates/lohuwika-spice crates/lohuwika-cli engine-golden deny.toml .github`; golden test on both systems | exit 0; same cases pass and fail, with the same reported values, as on the merge base |
| C16 | R8 | negative | temporary copy: change one golden value by more than 1e-9 relative, in a case that passes on this system; run the golden test | the test fails and names this case |
| C17 | all | positive | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | both exit 0 |

## Required tests

- all

The golden test on Linux already fails on `dev` (LoHuWiKa#001). It stays required.
So the merge waits until it is green. Work on the ticket can start now. How to
avoid a circular wait with option C: see "Decisions and assumptions" in
[rd.md](rd.md#decisions-and-assumptions).

## Done when

- All checks and required tests pass on Windows and Linux. No file listed under
  "Out of scope" changed.
