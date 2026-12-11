# Run report files (`--report json|junit`)

Results of `mspice run` as files for CI systems and AI: JSON with a versioned
schema, and JUnit XML that GitHub, GitLab and Jenkins show as test results.
Ticket: MSpice#055. Measurements and checks: [measurements.md](measurements.md).

```sh
mspice run rc.cir -o rc.csv --report json rc.json --report junit rc.xml
```

- `--report <format> <file>`, formats `json` and `junit`. The option may
  repeat; each path only once.
- The files are written after the run, also when a check fails (exit 3) or
  the netlist or the simulation fails (exit 1). The exit code stays as
  without `--report` (0, 1 or 3), see
  [exit codes](measurements.md#exit-codes-of-mspice-run).
- Command line errors (exit 2, e.g. no netlist): no report file.
- CSV on standard output or `-o`, the table and the messages on standard
  error are the same as without `--report`.

## JSON

Schema: [report.schema.json](report.schema.json) (JSON Schema 2020-12).
`report_version` changes when fields change.

```json
{
  "duration_ms": 17,
  "errors": [],
  "measurements": [
    {
      "max": 5.1,
      "min": 4.9,
      "name": "vmax",
      "result": "PASS",
      "unit": "V",
      "value": 4.999999971990374
    },
    {
      "max": null,
      "min": null,
      "name": "rise",
      "result": "-",
      "unit": "s",
      "value": 0.0021972035929898517
    }
  ],
  "mspice": "0.1.0-dev",
  "netlist": "rc.cir",
  "report_version": "1.0",
  "status": "ok"
}
```

| Field | Meaning |
|---|---|
| `report_version` | `"1.0"` |
| `mspice` | version of MSpice |
| `netlist` | netlist path as given on the command line |
| `status` | `ok` (exit 0), `failed` (exit 3, a check failed), `error` (exit 1) |
| `duration_ms` | wall time of reading, simulating and measuring, whole ms |
| `measurements` | one entry per `.meas` in netlist order: `name`, `value` (full precision; `null` when undefined), `unit`, `min`, `max` (limits of its `.check` or `null`), `result` (`PASS`, `FAIL`, `-` without check) |
| `errors` | `{code, message}`: E1001 when checks failed, the netlist errors, or the simulation error |

Keys are sorted by name. Numbers are JSON numbers with full precision.

## JUnit XML

```xml
<?xml version="1.0" encoding="UTF-8"?>
<testsuite name="rc.cir" tests="2" failures="1" errors="0" time="0.017">
  <testcase name="vmax" classname="rc.cir"/>
  <testcase name="rise" classname="rc.cir">
    <failure message="value 0.0021972 s outside [-, 0.002]"/>
  </testcase>
</testsuite>
```

- One `<testsuite>` named after the netlist file (without directory).
- One `<testcase>` per `.check`; a failed check has
  `<failure message="value <v> <unit> outside [<min>, <max>]"/>` (6
  significant digits, `-` for a missing limit, `undefined` for an undefined
  value).
- Netlist or simulation error (exit 1): one testcase `simulation` with
  `<error message="<code>: <text>"/>`; several errors joined with `; `.
- No `.check`: `tests="0"`.
- Attribute values are escaped (`&`, `<`, `>`, `"`, `'`, tab and line breaks).

## Codes

| Code | Text | Exit |
|---|---|---|
| E1010 | `mspice: error E1010: unknown report format '<f>'; known: json, junit` | 2, nothing written |
| E1011 | `mspice: error E1011: cannot write report <path>: <reason>` | 1; CSV and other reports are still written |
| E1012 | in the report: netlist error without own code (file not readable, invalid line) | 1 |
| E1013 | in the report: simulation failed, or CSV file (`-o`) not writable | 1 |
| E1014 | `mspice: error E1014: --report path <p> given twice` | 2, nothing written |
| E1040 | operating point did not converge ([operating-point.md](operating-point.md)) | 1 |

Errors with their own code (E1000, E1002 to E1004) keep it in the report.
