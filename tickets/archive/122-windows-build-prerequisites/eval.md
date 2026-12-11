# 122 - Build from source on Windows: name the toolchain and linker it needs - Eval

## Setup

Fresh Windows VM or a reader without the Build Tools.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | follow `GETTING_STARTED.md` build section on Windows with MSVC Build Tools | `cargo build --release --locked` succeeds |
| C2 | R1 | negative | run the check command without Build Tools | it says what is missing |
| C3 | R2 | positive | README | names GNU toolchain status |
| C4 | R3 | positive | doc tests | pass |

## Required tests

- all

## Done when

- All checks and required tests pass.
