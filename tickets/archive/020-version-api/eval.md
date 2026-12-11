# 020 - Version API - Eval

## Setup

`cargo build --release --locked -p mspice-cli`; binary `target/release/mspice`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `mspice --version --json` | exit 0; one line of valid JSON with `name` `mspice`, `version` equal to `Cargo.toml`, `api`, `protocol`, `library_format` |
| C2 | R1 | negative | `mspice --json` | exit 2; stderr `mspice: error: unknown command '--json'` and `Run 'mspice --help' for usage.` |
| C3 | R2 | positive | `mspice --version` | exit 0; stdout exactly `MSpice <version>` plus newline |
| C4 | R2 | negative | `mspice --version extra` | exit 2; usage error as for other unknown commands |
| C5 | R3 | positive | unit test `check_compat("mspice-kicad", "0.1.0", "0.1")` with api `0.1` | `Ok` |
| C6 | R3 | negative | unit test with api `1.0` against range `0.1` | `Err`, text `incompatible versions: mspice-kicad 0.1.0 needs MSpice api 0.1, found api 1.0 (MSpice <version>). Update MSpice or mspice-kicad.` |
| C7 | R3 | negative | unit test `check_compat("x", "abc", "0.1")` | `Err`, text `invalid version 'abc'` |
| C7b | R3 | negative | unit tests with api `0.2`: expected `0.1` (MAJOR 0, MINOR differs); api `1.3`: expected `1.4` | both `Err` with the R3 text |
| C7c | R3 | positive | unit test with api `1.3`, expected `1.2` | `Ok` |
| C8 | R4 | positive | check that both JSON examples in `docs/api/VERSION.md` parse (script in the test) | both parse; fields as in R4 |
| C9 | R4 | negative | the invalid example is checked against the rules in the doc test | it is rejected with code `-32010` and the R3 text |
| C10 | R5 | positive | `grep -rn "API_VERSION" crates` | exactly one definition |
| C11 | R5 | negative | test: value in `README.md` table equals the `api` of C1 | a mismatch in a temporary copy fails the test |

## Required tests

- `cargo test -p mspice-cli`, `cargo test -p mspice-core`, plus all fast tests.
- Existing `usage_errors_and_help` test unchanged and passing.

## Done when

- All checks and required tests pass. `cargo fmt --check` and clippy as in
  `docs/TESTING.md`.
