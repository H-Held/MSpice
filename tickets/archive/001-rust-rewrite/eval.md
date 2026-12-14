# 001 - Rust rewrite R0 to R4 - Eval

## Setup

Build the C++ reference from the last commit before its removal, see
[TESTING.md](../../../docs/TESTING.md). Install `cargo-deny`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, CI on Windows and Linux | all exit 0, CI green |
| C2 | R1 | negative | temporary copy: add a GPL-3.0-only crate, run `cargo deny check licenses` | exit not 0, error `rejected`, names the crate |
| C3 | R2 | positive | run C++ and Rust libcheck on every fixture in `library/tests/valid` and on `library/`, text and JSON | output byte-identical; `check --deny-warnings library/` exits 0 |
| C4 | R2 | negative | same for `library/tests/invalid`; compare tested codes with `lohuwika-libcheck codes` | output and exit code byte-identical; all 58 codes have a negative test |
| C5 | R3 | positive | run the documented generating command again in a clean folder | files identical to `engine-golden/`, including step counts and Newton iteration counts |
| C6 | R3 | negative | temporary copy: change one golden value by more than its tolerance, run the comparison | comparison fails, names file and value |
| C7 | R4 | positive | `cargo test --workspace --release --locked`; golden comparison; benchmark, median of at least 5 runs on the reference machine | all pass; limits of R4 kept; median not worse than C++ |
| C8 | R4 | negative | run all ported negative tests | exact C++ codes and messages, no panic |
| C9 | R5 | positive | clean clone: build with the README commands | only Rust builds, exit 0, CI green |
| C10 | R5 | negative | `git ls-files engine library/tools/libcheck`; `git grep -n "cmake" -- .github README.md` | no C++ source files and no hits |

## Required tests

- all

## Done when

- All checks and required tests pass on `rust`.
