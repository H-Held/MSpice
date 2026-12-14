# 039 - Fuse cascade scenario - Eval

## Setup

`cargo build --release --locked --workspace`. Generate board:
`cargo run --release --locked -p lohuwika-layout --example make_fuse_board`.
Run on a machine without other load.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R2 | positive | `lohuwika layout scenario examples/fuse-cascade/sym.toml` | exit 0; no fuse blew in 600 s; currents 20 A ± 1 % |
| C2 | R3 | positive | `edge.toml` | first blow = fuse 1; order as R3; all 10 blew before 600 s |
| C3 | R3 | negative | `edge.toml` with fuse model ambient hook off (config `ambient_from_board = false`) and copper tempco 0 | report differs from C2 (blow times change); shows coupling is active |
| C4 | R3 | negative | temporary copy: solver splits current equally over the fuses (copper resistance ignored) | C2 test fails (no blow in 600 s); shows the test needs the real current split |
| C5 | R4 | positive | C2 log | after each blow: Σ fuse currents = 200 A ± 0.1 %; blown fuse current < 10⁻⁶ A |
| C6 | R5 | positive | `n8.toml` | all 8 blew |
| C7 | R5 | negative | `n8.toml` with 180 A (22.5 A each) | no blow in 600 s |
| C8 | R6 | positive | any run | `report.md` with blow table, plots exist |
| C9 | R7 | positive | C2 on Windows and Linux | same blow order; blow times within 1 % |

## Required tests

- all, including `speed_slow`.

## Done when

- All checks pass on Windows and Linux. Runtimes (median of 3) in `SUMMARY.md`.
