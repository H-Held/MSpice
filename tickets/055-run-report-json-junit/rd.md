# 055 - Run report as JSON and JUnit XML

- Status: blocked
- Difficulty: medium (two formats, versioned schema, file errors)
- Task: INT-09 (part: machine readable verdicts)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/055-run-report
- Merge into: dev
- Needs: 054 (measurement and check results on `dev`)
- Related: 056 (CI action reads JUnit), 071 (HTML report), studio#014
- Decision: none
- Version impact: Y

## Goal

CI systems and AI read results as files, not as text tables. GitHub, GitLab
and Jenkins show JUnit XML as test results.

## Requirements

- R1: `mspice run --report json <file>`: one JSON object
  `{"report_version":"1.0","mspice":"<version>","netlist":"<path>","status":"ok|failed|error","duration_ms":<n>,"measurements":[{"name","value","unit","min","max","result"}],"errors":[{"code","message"}]}`.
  `value` is `null` if undefined.
- R2: `mspice run --report junit <file>`: one `<testsuite name="<netlist file name>">`,
  one `<testcase name="<check name>">` per `.check`, `<failure message="value <v> <unit> outside [<min>, <max>]"/>` on FAIL.
  Netlist or simulation error: one testcase `simulation` with `<error message="<Exxxx: text>"/>`.
- R3: Option may repeat: `--report json a.json --report junit a.xml`.
- R4: Report file is written also when checks fail or simulation fails
  (exit code unchanged: 0, 1 or 3 as in 054).
- R5: Schema documented in `docs/api/report.md` with example; JSON schema file
  `docs/api/report.schema.json`.

## Edge cases and errors

- Unknown format: `error E1010: unknown report format '<f>'; known: json, junit`, exit 2.
- File not writable: `error E1011: cannot write report <path>: <reason>`, exit 1, simulation result on stdout unchanged.
- Usage error (missing netlist): no report file is created.
- Same path twice: `error E1014: --report path <p> given twice`, exit 2, nothing written.

## Affected areas

- `crates/mspice-cli/src/` (new `report.rs`), `docs/api/report.md`, `docs/api/report.schema.json`, `CHANGELOG.md`.

## Out of scope

- HTML report (071). Studio display (studio#014).

## Decisions and assumptions

- 2026-12-09: XML written by own small writer with escaping, no new crate needed (assumed); new crate allowed per WORKFLOW dependency rules.
