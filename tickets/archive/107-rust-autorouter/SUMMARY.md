# 107 - Summary

## Result

- New crate `crates/lohuwika-route`, command `lohuwika route <board.kicad_pcb>`
  with `--out --threads --grid --nets --max-passes --json --progress --resume
  --config` (R1). Format: `docs/api/route.md`.
- Reads pads, existing tracks and vias (fixed), keepouts, plane zones, outline,
  net classes (`.kicad_pro`), `.kicad_dru` rules (R2); any number of layers,
  `[route.layers]` `route` / `blocked` (R3).
- Writes `<board>-routed.kicad_pcb` (input unchanged), 45° smoothing with
  fixed branch points (R4). Progress per pass, `--progress json`, state
  `<out>.route-state` after each pass, `--resume`, Ctrl+C exit 130 (R5).
- Reference boards `small`, `dense` (55 nets), `four` (In1/In2 planes) route
  completely; `kicad-cli pcb drc` (KiCad 10.0.8): 0 errors, 0 unconnected (R6).
- Same output for `--threads 1` and `8` (R7). Shared `u16` occupancy per probe;
  dense board, 8 threads: grid 55.9 MB, peak RSS 60.2 MB (R8).
- Codes E1360 to E1364, E1366 to E1369; E1365 left for 108.

## Tests

- `cargo test --workspace --release --locked --no-fail-fast`: 999 passed,
  0 failed, 8 ignored (4 old, 4 KiCad DRC).
- `cargo test -p lohuwika-route --release --test kicad_drc -- --ignored`
  (KiCad 10.0.8): 4 passed (C1, C2 dense, C2 four, C15).
- fmt ok; clippy 1.100 (Docker) `-D warnings` 0; `cargo deny check` ok.
- Time classes (release, median of 3, loaded machine): route, CLI, shuffle,
  memory tests < 2 s (max 1.47 s): fast. KiCad tests 2.34 / 2.50 / 13.22 /
  31.39 s: `speed_medium`.
- C1 to C17 covered (`tests/route.rs`, `shuffle.rs`, `memory.rs`,
  `kicad_drc.rs`, `doc.rs`, `lohuwika-cli/tests/route_cli.rs` incl. real SIGINT
  on Unix). New `lohuwika-layout` test: `[route]` skipped, `[routes]` still E0702.

## Test changes

None.

## Decisions

- 2026-12-11: Henry's prototype (`reference/`, his own code, given for this
  use): algorithm and constants reused, code rewritten, its input format not.
- 2026-12-11: no rayon; `std::thread::scope`, fixed batches of 16 nets,
  ordered commits: result independent of `--threads` (prototype batch
  `2 * threads` was not).
- 2026-12-11: a net colliding with an earlier net of its batch is routed again
  at once. Without it `four` did not converge in 60 passes; with it 11.
- 2026-12-11: margin `g²/(4h) + 2 µm` keeps clearance between cell centres
  (proof in `grid.rs`); final exact check drops a failing net (never seen).
- 2026-12-11: zones on routing layers ignored (refill in KiCad); zones on
  blocked layers are via targets; rule areas obstacles.
- 2026-12-11: `[route.layers]` in shared `lohuwika-layout.toml`; `lohuwika layout`
  skips `[route]`. Extra option `--config` (deviation from R1 list).
- 2026-12-11: extra codes E1364 unknown net, E1366 cannot write, E1367
  config/rules, E1368 state unusable (other options, damaged), E1369 limits.
- 2026-12-11: `.kicad_pro`/`.kicad_dru` copied next to the output if absent,
  so KiCad checks with the same rules (deviation: extra files written).
- 2026-12-11: `ctrlc` (MIT OR Apache-2.0) for Ctrl+C; signals need `unsafe`,
  denied in the workspace. 11 transitive crates in THIRD_PARTY.md.
- 2026-12-11: progress `<n> conflicts` = nets in conflict; `<m> nets open` =
  conflict or unreachable pad.
- 2026-12-11: CI has no `kicad-cli`: KiCad DRC tests `#[ignore]`, own
  geometric check (`check::check_board`) runs on the same results in CI.
  Proposed CI job: `ci-kicad-drc.yml` in this folder (`.github/` protected).
  Active since 2026-12-13 as `.github/workflows/kicad-drc.yml` (Henry: tags,
  manual start, changes in `crates/lohuwika-route/**` only).
- 2026-12-11: C10 checks `grid_bytes` everywhere and `VmHWM` on Linux.
- 2026-12-11: reference boards from own `make_boards.py` (KiCad Python API),
  no user data.

## Rejected approaches

- rayon with batch `2 * threads`: thread-dependent result.
- Batch of 4 without re-route: still no convergence on `four`.

## Version impact

Y. Last complete PROGRESS.md: commit `92cb946`.

## Merge note

- 2026-12-11 (merge into dev with 096, 097, 100, 103, 109): `tests/doc.rs`
  scanned every `E13nn` in `lohuwika-cli/src`; on dev that also finds the codes
  of `robust` (E1310-E1315) and `mech` (E1331). The scan now takes only the
  router range E1360-E1369. The test was new in this ticket, not on dev
  before; its check (every router code has a row in `route.md`) is unchanged.
