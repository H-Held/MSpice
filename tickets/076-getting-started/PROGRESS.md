# 076 - Progress

Updated: 2026-12-11 09:50 UTC

## State

Lock set. Base `b4a4799`. Guide `docs/GETTING_STARTED.md`, test
`crates/mspice-cli/tests/docs_commands.rs`, README link done; Linux blocks
pass. Windows blocks: first check on the CI of this branch.

## Next step

CI of the branch (Windows PowerShell blocks), full test run, SUMMARY, merge.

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

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p mspice-cli --test docs_commands` | 7 passed (Linux) |

## Test changes

None.

## Open problems

- PowerShell blocks not run locally (no PowerShell here; the pwsh download in
  Docker was not allowed). First run on the Windows CI runner.
