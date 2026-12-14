# 139 - Summary

- Result: done. `model::build` refuses more than 63 copper layers before any
  layer mask is made: E1360 `cannot read board '<file>': <n> copper layers;
  at most 63 are supported`, exit 1, nothing written. Same from
  `check::check_board` (same `build`). Boards up to 63 layers unchanged.
- Merge into: `dev` (by the main session; it also archives, removes `LOCK.md`,
  updates board and index)
- Version impact: Z (CHANGELOG entry under Fixed)
- Base commit: `abc8eaf`. No `PROGRESS.md` was kept (short ticket, one session).

## Requirements

| Req | Result |
|---|---|
| R1 | pass: limit 63; text in `docs/api/route.md` (E1360 row) |
| R2 | pass: `small`, `dense`, `four` with `--threads 1`: routed board, `.route-state` and `.kicad_pro` byte-identical to the `dev` binary (`abc8eaf`) |

## Eval checks

| # | Kind | Result |
|---|---|---|
| C1 | negative | pass: `more_than_63_copper_layers_is_a_board_error` (route + `check_board`, exact text, `RouteError` exit 1, folder holds only the input) and CLI `too_many_copper_layers_is_e1360` (exit 1, exact stderr, only the input). On `dev`: route returned `Ok` after 34 s (test fails at `expect_err`); `lohuwika route l65.kicad_pcb --threads 1`: exit 3, `route: 3 nets unrouted: N1, EN, GND` |
| C2 | positive | pass: byte compare above; `up_to_63_copper_layers_read_and_route`: 32 and 63 layers with a through via read without violation, net `EN` routes (exit 0), routed board checks clean |
| C3 | negative | pass: decision limit 63, so 64 layers is E1360; tested with and without a through via |
| C4 | positive | pass: see Tests |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 1253 passed, 0 failed, 4 ignored |
| `cargo test --release --locked -p lohuwika-route -p lohuwika-cli -- speed_medium` | 4 passed, 0 failed, 4 ignored (KiCad tests, run below) |
| `cargo test -p lohuwika-route --release --locked --test kicad_drc -- --ignored` (kicad-cli 10) | 4 passed, 0 failed |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker `rust:1.100`) | pass |

New tests fast: release, median of 3: 0.02 s (`more_than_63...`), 0.42 s
(`up_to_63...`), 0.01 s (CLI). Not run: slow tests, `cargo deny` (no
dependency change). Not verified: debug-build panic gone by test (the check
runs before any mask, so no shift is reached); Windows, macOS (CI).

## Test changes

None. Only new tests.

## Decisions

- 2026-12-14: limit 63, not 64. Reason: through via mask `(1 << n) - 1`
  stays in range without special case; KiCad allows 32, so no real board is
  lost. 64 layers is E1360.
- 2026-12-14: check in `build` (not `read_board`): `route` and `check_board`
  both call it and wrap the reason in E1360 already. `MAX_COPPER` private, no
  public API change.
- 2026-12-14: positive route test routes one net (`EN`) only: all nets take
  27 s (32 layers) and 63 s (63 layers) in release, too slow for the fast
  class. Full-board routes up to 63 layers were seen exit 0 by hand
  (`lohuwika route l32/l63.kicad_pcb --threads 1`, 2026-12-14).

## Deviations

- Extra CLI test `too_many_copper_layers_is_e1360` in
  `crates/lohuwika-cli/tests/route_cli.rs` (file not in Affected areas) for the
  exact stderr and exit code.
- `PROGRESS.md` not used; `docs/TASKS.md` unchanged (ticket has `Task: none`).
- No `explain` text: route codes have none; the text is in `docs/api/route.md`.
