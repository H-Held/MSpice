# 096 - Progress

Updated: 2026-12-11 15:30 UTC

## State

`mspice report` implemented: PDF writer, own font, sources, selection,
`--list-checks`, `--watch`, docs. Tests C1 to C16 in
`crates/mspice-cli/tests/pdf_report.rs`.

## Next step

Push the branch, wait for green CI, then merge into `dev` (SUMMARY.md,
archive, board, index). All eval checks pass locally.

## Decisions and assumptions

- 2026-12-11: PDF written by own code (no crate): PDF 1.7, uncompressed
  streams, own monospaced stroke font (95 ASCII glyphs) embedded as Type 3
  font. Reason: no PDF crate needed, no font file with a foreign licence
  (DejaVu, Noto are not in the `deny.toml` list); `pdffonts` shows `emb yes`.
- 2026-12-11: Watching by polling (100 ms) only, no file events. Reason:
  file-event crate `notify` is CC0-1.0, not in the `deny.toml` allowlist.
  Polling meets "within 2 s" (100 ms poll + 500 ms debounce).
- 2026-12-11: Ctrl+C by crate `ctrlc` (MIT OR Apache-2.0, 11 transitive
  crates, all MIT/Apache/Zlib). Reason: no own `unsafe` signal code.
- 2026-12-11: The report does not simulate. Results come from files:
  `mspice run --report json` (055), `mspice layout --json` (032); waveforms
  from the CSV of `mspice run -o` (`<report stem>.csv`, else
  `<netlist stem>.csv`). Reason: E1302 "run the project first" in the
  ticket; the netlist is still imported on every regeneration (excerpt,
  signals), so an invalid netlist fails the regeneration (C10).
- 2026-12-11: Project file `<name>.mspice.toml` (INT-09 not defined yet):
  only `netlist` and `[report]` (`title`, `checks`, `exclude`, `sources`)
  are read; other top-level keys are ignored for INT-09, unknown keys in
  `[report]` are E1304.
- 2026-12-11: Project argument: project file, netlist (sidecar
  `<stem>.mspice.toml`) or folder (its only project file, else its only
  `*.cir`/`*.sp`).
- 2026-12-11: Sources: all `*.json` of the project folder (no subfolders),
  classified by content; others ignored. `[report] sources` must be valid
  (E1305).
- 2026-12-11: Check names: `.meas` name; layout `layout.<tool>` (findings
  count, limit max 0) and `layout.<tool>.<kind>.<item>` per finding.
  Duplicates get the source stem as prefix. Kind column: `.meas` function,
  `layout <tool>`, `finding`, `run`.
- 2026-12-11: Measurements without `.check` are listed with result `-`.
- 2026-12-11: Exit 0 when the report is written, also with FAIL checks
  (report, not a CI gate; `mspice run` gives exit 3).
- 2026-12-11: Notice `check '<n>' excluded` only when an include names the
  check literally (no pattern) and an exclude matches it.
- 2026-12-11: New codes E1303 (project/netlist not readable), E1304
  (invalid project file), E1305 (bad `[report] sources` file), E1306
  (everything excluded), E1307 (invalid `--date`, exit 2). Range E1300 to
  E1309 of the ticket.
- 2026-12-11: Messages: `error E13xx: ...` without `mspice:` prefix (ticket
  texts, like `layout`). `report: wrote <file> (...)` after the first report
  (ticket names only the regeneration line).
- 2026-12-11: `--watch`: first report fails -> exit 1 (nothing to keep
  fresh yet).
- 2026-12-11: Robustness and tolerance results (R3): no such result files
  exist yet (063 blocked); documented as later source.
- 2026-12-11: Git commit read from `.git` (HEAD, loose refs, packed-refs,
  worktree `gitdir`/`commondir`), Git is not run.
- 2026-12-11: Plot: waveform (curves over time; limits and value as dashed
  levels only for `max`, `min`, `avg`, `rms`, `find` with matching unit),
  else limit chart. Findings: no plot (no number).
- 2026-12-11: Watch race: the file state is taken before each report, so
  a change while the report is made starts the next one (found by a flaky
  C10 run: change written before the first stamp was missed).
- 2026-12-11: Summary cuts long names in the middle (`layout.in...U1.1`):
  the end tells layout findings apart; the check page shows the full name.
- 2026-12-11: C9 and C10 are fast tests (release, median of 3: 0.78 s and
  0.96 s), not `speed_medium`.
- 2026-12-11: New public API `Measure::signals()`, `Measure::function()`,
  `SignalRef` in `mspice-spice` (additive).

## Rejected approaches

- Embedding a TrueType font: licence question (OFL not in allowlist).
- Standard 14 fonts (Helvetica): not embedded, R1 asks for embedded fonts.
- Re-simulating inside `mspice report`: contradicts E1302 and doubles run
  time on every change.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 993 passed, 0 failed, 4 ignored |
| `cargo test --release -p mspice-cli --test pdf_report` | 23 passed (C1 to C16 and errors E1301 to E1307) |
| C9, C10 10 times each (release) | 0 failures |
| `cargo test -p mspice-cli --lib` | 19 passed (font, PDF xref, plot, dates, glob, sources) |
| `cargo fmt --all --check` | ok |
| clippy Rust 1.100 (Docker), `--workspace --all-targets -D warnings` | CLIPPY 0 |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |
| `pdfinfo`, `pdffonts` on the RC example report | A4 595.28 x 841.89 pts, PDF 1.7; 2 Type 3 fonts, `emb yes` |

## Test changes

None.

## Open problems

- Push of the ticket branch was refused by the tool permission system in
  this session; commits are local until a push is allowed.
