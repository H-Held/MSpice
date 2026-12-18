# 207 - `.step` in an include next to one in the netlist; silent run failures - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | netlist `.step param R list 1k 2k`, include `.step param C list 1n 2n` | one E1053 line, exit 1, no run |
| C2 | R1 | positive | include without `.step` | runs as today |
| C3 | R2 | negative | write fails (full output in a test writer) | message on stderr, exit 1 |

## Required tests

- `all`

## Done when

- All checks pass on Linux and Windows CI.
