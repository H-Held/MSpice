# 096 - PDF report with chosen checks and automatic regeneration

- Status: in-progress
- Difficulty: hard (PDF output without GPL code, check selection over several result sources, file watching on Windows and Linux)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/096-pdf-report
- Merge into: dev
- Needs: none (055 run report done)
- Related: 071 (HTML report, same content model), 054 (measurements and checks), studio#021 (report view in Studio)
- Decision: none
- Version impact: Y

## Goal

Henry wants a printable report per project: which checks were run, PASS/FAIL,
values, plots. He chooses which checks go in. The report regenerates itself
when the netlist, config or results change, so it is never stale.

## Requirements

- R1: `mspice report <project-or-netlist> --pdf <file>` writes one PDF
  (PDF 1.7, fonts embedded, A4 portrait). Content: title page (project name,
  MSpice version, date UTC, git commit if the folder is a Git checkout),
  summary table (check name, kind, value, limit, PASS/FAIL), one section per
  chosen check with its plot (axes with units, grid, legend) and the netlist
  excerpt the check refers to.
- R2: Check selection. Config `[report]` in the project file: `checks = [...]`
  (names or glob patterns such as `layout.kelvin.*`), `exclude = [...]`.
  CLI `--checks <list>` and `--exclude <list>` override the config for one run.
  Default without config: all checks.
- R3: Sources: `.meas`/`.check` results of runs (MSpice#054, #055), layout
  checks (`mspice layout ...` JSON), robustness and tolerance results when
  present. Each source is listed on the title page with file name and time.
- R4: `--list-checks` prints every selectable check name, one per line,
  sorted, with its source. Exit 0.
- R5: `--watch`: after the first report, MSpice watches the netlist, the
  project file, the config and the result files. A change regenerates the
  PDF within 2 s after the last change (debounce 500 ms). Every regeneration
  prints one line `report: regenerated <file> (<n> checks, <m> FAIL)`.
  Ctrl+C ends with exit 0.
- R6: Same input gives a byte-identical PDF except the date field
  (`--date <ISO>` fixes it for tests).
- R7: Docs `docs/api/report.md`: config, CLI, list of check sources.

## Edge cases and errors

- Pattern in `checks` matches no check: exit 1, `error E1300: report check pattern '<p>' matches no check`.
- Output file cannot be written: exit 1, `error E1301: cannot write report '<file>': <os reason>`; an old file stays unchanged (write to a temp file, then rename).
- No results at all: exit 1, `error E1302: no check results found; run the project first`.
- `--watch` and a run fails during regeneration: the old PDF stays, one line `report: regeneration failed: <error>`, watching continues.
- `--checks` and `--exclude` name the same check: excluded wins, notice `notice: check '<name>' excluded`.

## Affected areas

- `crates/mspice-cli`: subcommand `report`.
- New module or crate for PDF writing (only licences allowed in `deny.toml`, entry in THIRD_PARTY.md).
- `docs/api/report.md`, `CHANGELOG.md`, `docs/TASKS.md`.

## Out of scope

- HTML report of 071 (stays as it is, may share the content model).
- Studio view (studio#021).

## Decisions and assumptions

- 2026-12-11: A4 portrait, PDF 1.7 (assumed; common in Germany).
- 2026-12-11: Watching by file events with a polling fallback (assumed).
- 2026-12-11: Error codes E1300 to E1309 reserved for this ticket (assumed).
