# 076 - Summary

- Result: done. `docs/GETTING_STARTED.md` (install, first run, CSV, change a
  value, own `.meas`/`.check`, `.op`, CI) with `sh` and `powershell` blocks
  (R1); `crates/mspice-cli/tests/docs_commands.rs` runs them on Linux and
  Windows (R2); no Studio section (R3); README link at the top (R4).
- Merged into: `dev`
- Version impact: Z
- Base commit: `b4a4799`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`9c0048c`), replaced by this summary.

## Decisions and assumptions

- 2026-12-11: the test is a cargo test (`docs_commands.rs`), so CI runs it on
  Linux (`sh` blocks) and Windows (`powershell` blocks, Windows PowerShell
  5.1) without a new CI step (`.github/` is protected).
- 2026-12-11: install commands (archive download, `cargo build`) are in
  blocks marked `sh install` / `powershell install` and not run: a release
  does not exist yet, and cargo cannot run inside `cargo test`. The test puts
  the `mspice` of this build on the `PATH` and copies `examples/` into the
  temp folder, as the archive has it. R2 asks to run every command;
  deviation reported to Henry.
- 2026-12-11: `exit=<n>` after the language marks the expected exit code
  (step 4 shows exit 3, a failing `.check`). GitHub shows only the language.
- 2026-12-11: each block runs in its own process (`sh -e -c`, PowerShell
  `-File`), in order, in one folder. PowerShell: only errors other than
  `NativeCommandError` count (Windows PowerShell 5.1 wraps standard error of
  native programs when it is redirected), exit code = last native command;
  so every PowerShell block ends with its `mspice` call.
- 2026-12-11: `MSPICE_TEST_POWERSHELL=<program>` runs the PowerShell blocks
  on Linux too (e.g. `pwsh`); not used by CI.
- 2026-12-11: Studio sections (studio#008, studio#015) left out: not on
  `mspice-studio` `dev` (R3). `.op` section added (061 is on `dev`).
- 2026-12-11: removed `*.tab` files from the repository root that 059
  committed by mistake (hand-made measurement tables, no code writes them).
- 2026-12-11: `mspice --help`: the `.op` note moved below the `run` options
  (061 put it between `--op-out` and `--report`).

## Rejected approaches

- A shell script for the docs commands: CI would need a new step in the
  protected `.github/`; a cargo test runs on both systems already.
- Running the PowerShell blocks with `$ErrorActionPreference = 'Stop'`:
  Windows PowerShell 5.1 would stop on the measurement table that `mspice`
  writes to standard error.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 942 passed, 0 failed, 4 ignored (Linux; 7 new) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| CI of `ticket/076-getting-started` (run 48752205640) | Linux, Windows, cargo deny green; `c1_c2_every_guide_command_runs` ran the PowerShell blocks on Windows |

Checks: C1/C2 `c1_c2_every_guide_command_runs` (Linux local and CI,
Windows CI), C3 `c3_a_wrong_command_fails_with_block_and_output`, C4
`c4_no_placeholders`, C5 `c5_options_exist_in_help`, C6/C7
`c6_c7_readme_links_the_guide_at_the_top`. Extra: `guide_links_resolve`,
`guide_has_blocks_for_both_systems`.

## Test changes

None.

## Open points

- 2026-12-11: Henry confirmed that install blocks are not run and the
  other assumptions above (reply via Dennis).
- Later tickets add their sections (Studio: studio#008, studio#015).
