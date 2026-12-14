# 121 - Test `c14_read_only_folder_is_e1333` fails when run as root - Eval

## Setup

Linux or Docker with Rust stable.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p lohuwika-cli --test mech_cli` as root in Docker | pass, `skipped: folder writable` in the output |
| C2 | R2 | negative | same as normal user, product code changed to ignore the write error (local experiment) | test fails |
| C3 | R2 | positive | same as normal user, unchanged code | pass, E1333 checked |

## Required tests

- all

## Done when

- All checks and required tests pass.
