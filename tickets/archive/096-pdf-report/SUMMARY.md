# 096 - Summary

## Result

- `lohuwika report <project|netlist|folder> --pdf <file>`: PDF report, A4
  portrait, PDF 1.7, own stroke font embedded as Type 3. Title page (project,
  LoHuWiKa version, date UTC, Git commit, netlist, sources with file name and
  time), summary table (check, kind, value, limit, PASS/FAIL), one page per
  check with plot (axes with units, grid, legend) and netlist excerpt (R1).
- Selection: `[report] checks`/`exclude` in `<name>.lohuwika.toml`, CLI
  `--checks`/`--exclude` win; glob `*`, `?` (R2). Sources: run reports
  (`--report json`), layout JSON, run CSV for waveforms (R3).
- `--list-checks` (R4), `--watch` with 500 ms debounce (R5), `--date` for
  byte-identical output (R6), docs in `docs/api/report.md` (R7).
- Codes E1300 to E1307. Code: `crates/lohuwika-cli/src/pdf_report/`.
- Version impact: Y. Last complete progress: `PROGRESS.md` at `ad6189b`.

## Tests

- `cargo test --workspace --release --locked --no-fail-fast`: 993 passed,
  0 failed, 4 ignored (before merging `dev`).
- `crates/lohuwika-cli/tests/pdf_report.rs`: 23 passed (C1 to C16, E1301 to
  E1307). C9/C10 10 of 10 runs green.
- clippy Rust 1.100 (Docker): 0. `cargo fmt --check`: ok. `cargo deny
  check`: ok. `pdfinfo`/`pdffonts`: A4, PDF 1.7, 2 Type 3 fonts `emb yes`.
- Not checked locally: Windows; Ctrl+C test runs on Unix only.

## Test changes

None.

## Decisions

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
  `lohuwika run --report json` (055), `lohuwika layout --json` (032); waveforms
  from the CSV of `lohuwika run -o` (`<report stem>.csv`, else
  `<netlist stem>.csv`). Reason: E1302 "run the project first" in the
  ticket; the netlist is still imported on every regeneration (excerpt,
  signals), so an invalid netlist fails the regeneration (C10).
- 2026-12-11: Project file `<name>.lohuwika.toml` (INT-09 not defined yet):
  only `netlist` and `[report]` (`title`, `checks`, `exclude`, `sources`)
  are read; other top-level keys are ignored for INT-09, unknown keys in
  `[report]` are E1304.
- 2026-12-11: Project argument: project file, netlist (sidecar
  `<stem>.lohuwika.toml`) or folder (its only project file, else its only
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
  (report, not a CI gate; `lohuwika run` gives exit 3).
- 2026-12-11: Notice `check '<n>' excluded` only when an include names the
  check literally (no pattern) and an exclude matches it.
- 2026-12-11: New codes E1303 (project/netlist not readable), E1304
  (invalid project file), E1305 (bad `[report] sources` file), E1306
  (everything excluded), E1307 (invalid `--date`, exit 2). Range E1300 to
  E1309 of the ticket.
- 2026-12-11: Messages: `error E13xx: ...` without `lohuwika:` prefix (ticket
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
  `SignalRef` in `lohuwika-spice` (additive).


## Rejected approaches

- Embedding a TrueType font: licence question (OFL not in allowlist).
- Standard 14 fonts (Helvetica): not embedded, R1 asks for embedded fonts.
- Re-simulating inside `lohuwika report`: contradicts E1302, doubles run time.

## Open points

- `layout kelvin` (085) not on `dev` yet; C6 uses a synthetic kelvin JSON.
- Robustness and tolerance sources follow when 063 defines its result file.
