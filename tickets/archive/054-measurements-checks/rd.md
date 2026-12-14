# 054 - Measurements with limits, PASS/FAIL for CI

- Status: done
- Difficulty: hard (expression on result curves, trigger/target logic, exact exit codes)
- Task: INT-09 (part: test verdicts)
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/054-measurements-checks
- Merge into: dev
- Needs: none
- Related: 055 (report formats), 060 (FFT measures), 041 (`--strict` style)
- Decision: none
- Version impact: Y

## Goal

Today exit code 0 means only "simulation ran". CI needs "circuit meets spec".
Netlist gets measurements on transient results and limits per measurement.
Failed limit: exit code not 0. Base of CI use (055, 056).

## Requirements

- R1: `.meas tran <name> <func> <signal> [from=<t>] [to=<t>]`, `func` one of
  `max`, `min`, `avg`, `rms`, `pp` (peak to peak), `integ`. `signal`:
  `v(<net>)`, `v(<a>,<b>)`, `i(<element>)`. Window default: whole run.
- R2: `.meas tran <name> find <signal> at=<t>`.
- R3: `.meas tran <name> trig <signal> val=<v> rise|fall|cross=<n> targ <signal> val=<v> rise|fall|cross=<n>`:
  result = targ time − trig time (rise time, delay, period).
- R4: `.meas tran <name> duty <signal> val=<v> [from] [to]`: high time share
  in % over whole periods in the window.
- R5: `.check <name> [min=<v>] [max=<v>]`: limit on one measurement. At least
  one of `min`, `max`. Values with SI suffix like other netlist values.
- R6: After the run: stderr table `name | value | unit | min | max | result`,
  `result` = `PASS` or `FAIL`. Measurements without `.check`: result `-`.
- R7: Exit codes: all checks pass or no check: 0. At least one `FAIL`: 3
  (new `EXIT_CHECK`) and last stderr line
  `error E1001: <n> of <m> checks failed`.
- R8: CSV output on stdout or `-o` unchanged by `.meas`/`.check`.
- R9: Docs `docs/api/measurements.md`: syntax, functions, units, exit codes.
  Usage text of `run` names `.meas`, `.check`, exit code 3.

## Edge cases and errors

- Unknown net or element in signal: `error E1000: .meas <name>: unknown signal '<s>'`, exit 1, no simulation.
- Syntax error: `error E1002: .meas <name>: <reason> (line <n>)`, exit 1.
- Trigger or target never reached in window: value `undefined`, result `FAIL`
  if a `.check` exists, else warning `warning: .meas <name>: <trig|targ> not reached`.
- `.check` names unknown measurement: `error E1004: .check '<name>': no such .meas`, exit 1.
- Duplicate `.meas` name: `error E1003: .meas '<name>' defined twice (lines <a>, <b>)`, exit 1.
- `from` ≥ `to` or outside `.tran` range: E1002 with reason `empty window`.
- Simulation error: exit 1 as today, no table.

## Affected areas

- `crates/lohuwika-spice/src/import/directives.rs`: parse `.meas`, `.check`.
- New module for evaluation (e.g. `crates/lohuwika-core/src/measure.rs` or own crate, builder decides).
- `crates/lohuwika-cli/src/lib.rs`: table, `EXIT_CHECK = 3`, usage text.
- `docs/api/measurements.md` (new), `CHANGELOG.md`.

## Out of scope

- `.meas ac`, `.meas dc` (come with 064, 065).
- FFT measures (060).
- Report files (055).

## Decisions and assumptions

- 2026-12-09: LTspice-like `.meas` syntax subset, so existing netlists work. `.check` is own LoHuWiKa directive (assumed).
- 2026-12-09: Error range E1000–E1009 for this ticket (assumed, E10xx free).
- 2026-12-09: Exit code 3 for failed checks, separate from input error 1 (assumed).
