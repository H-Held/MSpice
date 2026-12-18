# 163 - Compiled solver for the remaining parts and modes

- Status: in-progress
- Difficulty: expert (device equations, one part at a time)
- Task: ENG-20
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/163-compiled-solver-all-parts
- Merge into: dev
- Needs: 162: compiled solver on `dev`
- Related: 008, 119, 137
- Decision: [R4: formulas in the compiled code](../../decisions/closed/2026-12-18-163-formulas-in-compiled-code.md) (closed: A, R4 as own ticket)
- Version impact: Y

## Goal

Circuits with some parts still run on the slow general solver. After this ticket
every ordinary library circuit gets the speed of 162.

## Findings

List of reasons today (`compiled/mod.rs`, functions `unsupported` and `build`, text is
the value of `fallback` in `--timing`):

| Reason | Meaning | Suggested way |
|---|---|---|
| `Early effect` | BJT with VAF or VAR | `icc` and `iec` divided by the base charge factor; derivative also by `vbc` and `vbe`; new lane type in `devices.rs` |
| `saturating inductor` | `d.curve` set | flux as function of the current, like a junction charge: value and slope per Newton iteration (`ITER`) |
| `gate driver or LED strand` | `Kind::Drv`, `Kind::Led` | LED strand: diode equation with series resistance; driver: see `settles` below |
| `driven source or settling switch` | `d.drive`, `d.settles` | extra state per step, commit only in `accept` |
| `pin drivers`, `breakpoints` | co-simulation | stepwise engine; last, only if measured useful |
| `fixed step` | `--fixed-step` | second time loop without error estimate |
| `integration method` | `euler`, `gear` | Euler: the restart step already uses it; BDF2: other companion values |
| `operating point retries` | `op_retry` | keep fallback unless common |
| `step doubling`, `solver option`, `step log`, `no extrapolated start` | not used by the CLI | keep fallback |

- Behavioural formulas (`Bi`, `Bv`) work, but run one by one through the interpreter.
  In `filt_l3` and the timer circuits they are the largest part of the device time (devices up to
  55 % of a step). Translating formulas into the same statements is the next speed step.
- Method to check a new part: run the old engine on the time points of the new one
  (`ticket/162-compiled-solver--check-old-engine`). It finds errors that two
  independent runs hide behind different step sizes.

## Requirements

- R1: Compiled: Early effect, saturating inductor, LED strand, gate driver, settling
  switch, `--fixed-step`, `method=euler` and `method=gear`.
- R2: First commit: count `fallback` reasons over all examples, library tests and reference
  circuits. Table in `SUMMARY.md`. Order of work by frequency. A reason with no
  hit may stay a fallback, with a note.
- R3: At equal time points every node voltage differs from the general solver by at most
  10 times `reltol * max(abs(v)) + abstol`.
- R4: Simple formulas (`+ - * /`, `min`, `max`, `if`, `exp`, `ln`, `sqrt`, `abs`) are part of
  the machine code or of the SIMD loops. Same bits as the interpreter.
- R5: Each new part at least 2 times faster than the general solver on a circuit with 50 of them.

## Edge cases and errors

- Part still unsupported: fallback as in 162, never an error.
- Saturating inductor far beyond its curve, `vaf` very small: same Newton limits and error
  texts as the general solver.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/compiled/`, tests, `docs/api/timing.md`, `CHANGELOG.md`.

## Out of scope

- New device models. Change of any device equation.

## Decisions and assumptions

- 2026-12-17: may be merged part by part as `ticket/163-compiled-solver-all-parts--<part>` (assumed).
- 2026-12-17: limit of R3 (assumed).
