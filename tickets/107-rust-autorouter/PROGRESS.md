# 107 - Progress

Updated: 2026-12-11 14:45 UTC

## State

All requirements R1 to R8 and checks C1 to C17 done and tested locally. Not
merged: push to GitHub was refused by the agent's permission system, so the
branch has no CI run yet. Merge after push and green CI.

## Plan (steps)

| # | Step | State |
|---|---|---|
| 1 | Crate `crates/mspice-route`, reference boards (`tests/fixtures/make_boards.py`, KiCad 10 `pcbnew`) | done |
| 2 | Model: board reader, rules (`.kicad_pro` classes, `.kicad_dru`), config `[route.layers]` | done |
| 3 | Grid, static owner maps, margins | done |
| 4 | PathFinder: A*, batches, threads, history, conflicts | done |
| 5 | Smoothing 45°, output writer, own clearance check | done |
| 6 | State file, `--resume`, Ctrl+C, progress lines | done |
| 7 | CLI `mspice route`, errors E1360 to E1369, `docs/api/route.md` | done |
| 8 | Acceptance: 3 boards route, `kicad-cli pcb drc` 0/0, determinism, memory | done locally |
| 9 | Push, branch CI, SUMMARY.md, merge into `dev` | open (push refused, see State) |

## Next step

Push `ticket/107-rust-autorouter`, wait for green CI, then SUMMARY.md and merge
as in WORKFLOW.md.

## Decisions and assumptions

- 2026-12-11: Henry's prototype (`reference/`, Henry's own code, given in the ticket for
  this use) is the base of the algorithm: cost `(1 + history) * (1 + present * occupancy)`,
  history step 0.6 plus spread, present factor 0.5 * 1.3 per pass up to 30, every 4th pass
  all nets. Code rewritten; input format of the prototype not reused (ticket).
- 2026-12-11: no rayon. `std::thread::scope` with fixed batches of 16 nets keeps the
  result independent of `--threads` (R7: prototype batch was `2 * threads`).
- 2026-12-11: a net that collides with an earlier net of its own batch is routed again
  at once, seeing it. Reason: two colliding nets in one batch never saw each other and
  oscillated (four-layer board: no convergence in 60 passes before, 11 passes after;
  dense: 22 passes before, 7 after).
- 2026-12-11: shared occupancy per probe (track width + clearance, via size + clearance) as
  `u16` counts, no masks per net (R8). Dense board, 8 threads: grid maps 55.9 MB, peak RSS 60.2 MB (limit 1 GiB).
- 2026-12-11: clearance margin `g^2 / (4 h) + 2 um` makes grid routes DRC-safe between
  cell centres (proof in `grid.rs`); final exact geometric check drops a net on failure.
- 2026-12-11: copper zones on routing layers are ignored (KiCad refills them); zones on
  `blocked` layers are via targets of their net; rule areas are obstacles.
- 2026-12-11: `[route.layers]` lives in the shared `mspice-layout.toml`; `mspice layout`
  skips `[route]`. Added option `--config` (small deviation from R1's list).
- 2026-12-11: Ctrl+C via crate `ctrlc` (MIT OR Apache-2.0) in `mspice-cli`; signal
  handling needs `unsafe`, which the workspace denies. Transitive crates in THIRD_PARTY.md.
- 2026-12-11: codes: E1364 unknown net, E1366 cannot write, E1367 config/rules, E1368
  state unusable (other options, damaged), E1369 size limits; E1365 left for 108.
- 2026-12-11: `.kicad_pro` / `.kicad_dru` copied next to the output if absent there, so
  KiCad checks the routed board with the same rules.
- 2026-12-11: progress `<n> conflicts` = nets with a conflict; `<m> nets open` = nets with
  a conflict or an unreachable pad.
- 2026-12-11: KiCad DRC tests `#[ignore]` (CI has no `kicad-cli`); the own geometric check
  (`check::check_board`) runs on the same results in CI. Proposed CI job:
  `ci-kicad-drc.yml` in this folder (protected `.github/`).
- 2026-12-11: memory: `grid_bytes` checked on all systems, `VmHWM` on Linux (C10).
- 2026-12-11: reference boards made by own script with KiCad's Python API, no user data.

## Rejected approaches

- rayon with batch = `2 * threads` (prototype): result depends on thread count.
- Batch of 4 nets: better than 16 without re-route, still no convergence on `four`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release -p mspice-route` | lib 14, doc 2, memory 2, route 19, shuffle 1 passed; kicad_drc 4 ignored |
| `cargo test --release -p mspice-route --test kicad_drc -- --ignored` (KiCad 10.0.8) | 4 passed (small, dense, four: 0 errors 0 unconnected; C15 detects errors) |
| `cargo test --release -p mspice-cli --test route_cli` | 7 passed |
| `cargo test --release -p mspice-layout --test config_baseline` | passed (new test for `[route]`) |
| `cargo test --workspace --release --locked --no-fail-fast` | 999 passed, 0 failed, 8 ignored (4 old + 4 KiCad DRC) |
| `cargo fmt --all --check` | ok |
| clippy 1.100 in Docker, `-D warnings` | CLIPPY 0 |
| `cargo deny --locked check` | advisories ok, bans ok, licenses ok, sources ok |

Time classes (release, median of 3, machine under load 25 to 50): all route, CLI,
shuffle and memory tests under 2 s (largest: four-layer 1.47 s, C7 1.01 s, C16
1.01 s, C9 0.98 s): fast class. KiCad DRC tests (`kicad_drc.rs`): C15 2.34 s, C1 2.50 s,
dense 13.22 s, four-layer 31.39 s: medium class (`speed_medium`).

## Test changes

None.

## Open problems

- Push refused (see State); CI not run.
