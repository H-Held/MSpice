# 062 - Parameter step `.step`

- Status: in-progress
- Difficulty: medium (repeat runs, `.param` substitution, combined output)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/062-step
- Merge into: dev
- Needs: none
- Related: 008 (several CPU cores; parallel steps later), 063, 054
- Decision: none
- Version impact: Y

## Goal

See how a circuit changes when one value changes. Base of Monte Carlo and
worst case (063).

## Findings (2026-12-17)

- Several cores inside one run pay only from about 30 us per step (008). Small and medium circuits gain more from one run per
  core: the steps are independent. Expected, not measured: nearly the number of cores. So `--jobs` default should be the number of
  allowed cores instead of 1. Function for that number: `allowed_cores` in `crates/lohuwika-cli/src/table_file.rs` on
  `ticket/162-compiled-solver--reference` (affinity, container and job limits).
- With `--jobs` above 1 each run uses one core, output threads included.
- Planning (0.4 to 11 ms per run) can be shared: if only values change, pivot order and machine code stay valid. Short runs
  then start much faster. The residual check of 162 finds a pivot order that no longer fits. Values must then come from
  memory, not from constants calculated in advance.
- Stored results of unchanged steps: 166.

## Requirements

- R1: `.step param <name> <start> <stop> <incr>`, `.step param <name> list <v1> <v2> ...`,
  `.step dec|oct param <name> <start> <stop> <points>`. Up to 3 nested
  `.step` lines.
- R2: Each step is one full run. Output CSV gets first column `step` (index
  from 1) and one column per stepped parameter; rows of all steps follow each other.
- R3: With 054: measurements per step; table has one row per step; a `.check`
  fails if any step fails (`E1001` counts step checks).
- R4: `--jobs <n>` runs steps in parallel (default: number of allowed cores,
  Henry 2026-12-18). Results identical to
  `--jobs 1` and in step order.
- R5: Stderr progress `step <i>/<n>: <name>=<value>`.

## Edge cases and errors

- More than 10 000 steps: `error E1050: .step gives <n> runs, limit 10000`, exit 1, nothing run.
- Parameter not defined by `.param`: `error E1051: .step: unknown parameter '<name>'`, exit 1.
- One step fails to converge: run continues, row `step <i>: error <code>`, exit 1 at end.
- `--jobs 0`: `error E1052: --jobs needs 1 or more`, exit 2.

## Affected areas

- Directive parsing, run loop in `crates/lohuwika-cli/`, docs, `CHANGELOG.md`.

## Out of scope

- Stepping model parameters of library parts (later). Monte Carlo (063).

## Decisions and assumptions

- 2026-12-09: LTspice `.step` syntax (assumed). Error range E1050–E1059.
