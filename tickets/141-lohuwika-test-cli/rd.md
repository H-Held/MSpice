# 141 - `lohuwika test`: run the `[[tests]]` of a project, JSON test report 1.0

- Status: in-progress
- Difficulty: medium (new subcommand on existing parts: project loader of `lohuwika report`, transient run, CSV, measurements; format is fixed by this ticket)
- Task: INT-09 (part: `[[tests]]` and `lohuwika test` only)
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/141-lohuwika-test-cli
- Merge into: dev
- Needs: none
- Related: studio#019 (test runner view, waits for this ticket), studio#014 (wants a time field for trig/targ in report 1.1; same meaning as `failure.time` here), 008 (`--threads`), INT-09 rest (sidecar devices, probes, stimulus)
- Decision: lohuwika-studio `decisions/closed/2026-12-14-019-lohuwika-test-interface.md`
- Version impact: Y

## Goal

Project tests run from the CLI and CI, not only from Studio. Studio#019 is
built against an assumed interface (lohuwika-studio `docs/TEST_RUNNER.md` on
branch `ticket/019-test-runner-view`). Henry decided 2026-12-14: LoHuWiKa takes
it over as spec, LoHuWiKa owns it from now on. Only the `[[tests]]` part of
INT-09 here, so 019 does not wait for the whole sidecar.

## Requirements

- R1: Spec in `docs/api/test.md`: command line, `[[tests]]` keys, text
  output, JSON test report 1.0, exit codes, error codes. Base is Studio's
  `TEST_RUNNER.md` (sections "Where the tests are", "Run", "Test report").
  Doc says: the `[[tests]]` keys of this ticket are a fixed part of the later
  INT-09 sidecar format. INT-09 may add keys. It must not change or remove
  them.
- R2: `lohuwika test <project> [--test <name>]... [--json] [-o <csv>]`.
  `<project>` resolved as in `lohuwika report` (`pdf_report/project.rs`
  `load`: project file, or directory with exactly one `*.lohuwika.toml`).
  Netlist from the project file key `netlist`.
- R3: Without `--test`: all tests, in file order, in one call. With
  `--test`: only these, in file order. Several `--test` allowed.
- R4: `[[tests]]` keys: `name` (string, unique), `run = { analysis = "tran",
  stop = "<time>" }`, `expect = [ ... ]`. Expect entry: `probe` (`v(<node>)`
  or `i(<device>)`, same names as the CSV columns of `lohuwika run`), either
  `at = "<time>"` or `over = "<t1>..<t2>"`, and at least one of `min`, `max`.
  Values with unit: time `s`, voltage `V`, current `A`, SI prefixes as in
  netlist values.
- R5: Check semantics. `at`: value at that time (linear interpolation),
  `failure.time` = `at`. `over`: every sample in `[t1, t2]` within limits,
  `failure.time` = first sample outside. `value` = probe value at
  `failure.time`. A test passes when all its expect entries pass. First
  failing entry in file order is reported.
- R6: Text output (without `--json`): one line per test,
  `PASS <name> (<ms> ms)`, `FAIL <name>: <check> = <value> <unit> at <t> s
  (<ms> ms)`, `ERROR <name>: <code> <message>`. Last line
  `<p> passed, <f> failed, <e> errors`.
- R7: `--json`: test report on stdout, exactly the shape of
  `TEST_RUNNER.md`: `test_report_version` `"1.0"`, `tests[]` with `name`,
  `status` (`pass`, `fail`, `error`), `duration_ms`, `failure` (`check`,
  `probe`, `value`, `unit`, `time` in s) or `null`, `message` only for
  `error`. `check` text: `<probe> min` or `<probe> max`. Nothing else on
  stdout.
- R8: `-o <csv>`: waveform CSV of the run, same format as `lohuwika run -o`.
  Allowed only with exactly one `--test`. Written for `pass` and `fail`, not
  for `error`.
- R9: Exit codes as `lohuwika run`: 0 all pass, 3 at least one `fail` and no
  `error`, 1 project file error or at least one `error`, 2 invalid command
  line. One test with a simulation error does not stop the others.
- R10: New codes E1440 to E1443 (reserved here), in the code table and
  `docs/api/test.md`, each with a negative test.
- R11: Integration tests in `crates/lohuwika-cli/tests/test_cmd.rs` with a
  small RC project in `crates/lohuwika-cli/tests/fixtures/test_cmd/`.

## Edge cases and errors

- Project file not found or unreadable: as `lohuwika report` (E1303), exit 1.
- No `[[tests]]`: text `no [[tests]] in <file>`, exit 0, JSON `tests: []`.
- `[[tests]]` key wrong: `E1440 invalid test in <file> line <n>: <problem>`,
  exit 1, no test runs. Problems: missing `name`, name given twice, unknown
  key, `analysis` not `tran`, `at` and `over` both or none, no `min`/`max`,
  value without unit or wrong unit for the probe, `t1 >= t2`, time outside
  `0..stop`.
- `--test <name>` not in the file: `E1441 unknown test '<name>'`, exit 2,
  no test runs.
- Probe not in the simulated signals: test status `error`,
  `E1442 unknown probe '<probe>' in test '<name>'`, other tests run.
- `-o` with zero or several tests: `E1443 -o needs exactly one --test`,
  exit 2, no file written.
- Simulation fails (netlist error, no convergence): test status `error`,
  message = the code and text of `lohuwika run`, other tests run.
- Existing CSV at `-o` path is overwritten only when the test reaches
  `pass` or `fail`.

## Affected areas

- `crates/lohuwika-cli/src/test_cmd.rs`: new subcommand.
- `crates/lohuwika-cli/src/lib.rs`: dispatch, help text.
- `crates/lohuwika-cli/src/pdf_report/project.rs`: reuse `load`, read
  `[[tests]]` (or a shared reader next to it). `lohuwika report` behaviour
  unchanged.
- Code table: E1440 to E1443.
- `docs/api/test.md` (new), link from `docs/api/measurements.md` and
  `docs/TASKS.md` INT-09 (part done by 141).
- `crates/lohuwika-cli/tests/test_cmd.rs`, fixtures (new).

## Out of scope

- Sidecar devices, connector pins, probes like `fan.speed`, `stimulus`,
  `limit_violations`: rest of INT-09.
- `--threads`: comes with 008, which adds it to `lohuwika run`; then also to
  `lohuwika test`.
- Report 1.1 time field for trig/targ (studio#014): own ticket. Uses the
  same meaning as `failure.time`.
- Studio code and Studio's `TEST_RUNNER.md`: Studio links to
  `docs/api/test.md` when 019 merges.
- `lohuwika run`, `lohuwika report` output and exit codes unchanged.

## Decisions and assumptions

- 2026-12-14: Henry: decision 019 option A, plus: LoHuWiKa owns the spec; run
  all tests in one call for CLI/CI; versioned JSON; `[[tests]]` keys fixed
  part of INT-09.
- 2026-12-14: only `tran`, only `v()`/`i()` probes. Enough for 019 and the
  example in `KICAD_FORK.md` section 8 without devices. (assumed)
- 2026-12-14: unknown keys in a test are an error, not ignored. A newer file
  then fails loud on an older `lohuwika`. (assumed)
- 2026-12-14: E1440 to E1443, first free block after E143x. (assumed)
