# 161 - Faster CSV and general solver, same bytes

- Status: in-progress
- Difficulty: hard (hot loops, golden data must stay byte-identical)
- Task: ENG-20
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/161-fast-output-and-solver-base
- Merge into: dev
- Needs: none
- Related: 008, 162, 165
- Decision: none
- Version impact: Z

## Goal

Every `lohuwika run` gets faster without any change of results. Finished code
exists on a reference branch. This ticket rebases, reviews and merges it.

## Findings

Measured 2026-12-16 on a Ryzen 9 9900X3D, Windows 11, release build, against `dev`
`ee0ae70`. Suite: `scripts/bench/suite50` (25 short and 25 long netlists), on the
reference branch. Its second independent review is not finished: factors are
intermediate values, measure again before quoting them.

Reference branch `ticket/161-fast-output-and-solver-base--reference`, one commit group per step:

| Step | Commit | Content |
|---|---|---|
| 1 | `91f9deb` | `run --timing`: phase times and peak memory as one JSON line on stderr |
| 2 | `3135d6d` | CSV formatted by several threads during the run, option `--threads` |
| 3 | `8889484` | no scan of the full `n * n` matrix per factorisation |
| 4 | `ea61069` | junction charges kept between steps instead of computed again |
| 5 | `36e73e7` | MNA matrix as a list of its entries |

- Steps 1 to 4 together: wall time of long circuits 2.9 times faster (geometric
  mean, minimum 1.44), solver alone 1.85 times. Measured with an earlier version of
  the suite. Output byte-identical on every circuit.
- Why it was slow: a large part of the wall time was number formatting on one core. The
  sparse solver visited all `n * n` positions although only a few percent are
  occupied. `rc300`: 1.46 times faster by step 3 alone. Small circuits: no change.
- Merge with `dev` `8c036e0` conflicts in `crates/lohuwika-cli/src/lib.rs` and
  `crates/lohuwika-core/src/sim/circuit/transient.rs` (tickets 149 to 158 came
  in between). All other files merge cleanly.
- Tests with `.include` fail when the checkout path contains a space: see 168.

## Requirements

- R1: CSV of `lohuwika run` byte-identical to Base for every golden case and every
  netlist of suite50.
- R2: Output identical for `--threads` 1, 2, 4, 12 and `auto`. `auto` is the default
  and respects CPU affinity, container limits and Windows job limits.
- R3: `run --timing` writes one JSON line to stderr as described in
  `docs/api/timing.md`. The CSV does not change.
- R4: Long class of suite50: wall time at least 2 times faster than Base (geometric
  mean, median of 5 runs), no circuit slower than Base by more than 5 %.
- R5: Suite tool and netlists `scripts/bench/suite50` on `dev`, with a README: how to
  run it, what it compares.

## Edge cases and errors

- `--threads 0`, `-1`, `abc`, or without value: exit 2, text as in 008:
  `lohuwika: error: option --threads needs a positive integer or 'auto'`.
- Output file cannot be written, disk full: exit 1 with the error of the system, no
  hang of the writer threads.
- Simulation fails in the middle: same message and exit code as Base.

## Affected areas

- `crates/lohuwika-cli/src/`: `csv.rs`, `stream.rs`, `timing.rs`, `lib.rs`.
- `crates/lohuwika-core/src/sim/`: `linear_solver.rs`, `sparse_lu.rs`,
  `circuit/transient.rs`.
- `crates/lohuwika-spice/src/netlist/`: reading includes, time of reading.
- `docs/api/timing.md`, `scripts/bench/suite50/`, `CHANGELOG.md`, `docs/TASKS.md`.

## Out of scope

- Compiled solver (162), binary output (165), several cores inside the solver (008).
- Golden data, tolerances.

## Decisions and assumptions

- 2026-12-17: `--threads` first limits only the CSV output. 008 uses the same option for
  the solver later (assumed).
- 2026-12-17: 162 replaces the streaming of step 2 by "keep samples, write after the run".
  If 162 is worked on at the same time, take the writer of 162 at once (assumed).
- Tried and dropped: merging constant matrix entries in the residual check (0.96 times,
  slower).
