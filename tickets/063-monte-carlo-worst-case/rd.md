# 063 - Tolerance analysis: Monte Carlo and worst case

- Status: in-progress
- Difficulty: hard (seeded randomness, distributions, worst-case corners, statistics)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/063-tolerance
- Merge into: dev
- Needs: none (062 done)
- Related: 054 (checks give yield), 070 (ratings)
- Decision: none
- Version impact: Y

## Goal

Real parts differ from their nominal value. Show if the circuit still meets
its checks with real tolerances.

## Findings (2026-12-17)

- All runs have the same structure, only values differ: plan once, calculate on all cores, see findings in 062.
- For short runs four variants could be calculated at once in the four AVX2 lanes (same machine code, packed instead of scalar).
  Condition: equal time steps for all four. Idea, not tried.

## Requirements

- R1: `.tol <element|type> <percent> [dist=uniform|gauss]`; type defaults if
  not set: R 1 %, C 10 %, L 20 % (uniform). Gauss: percent = 3σ.
- R2: `lohuwika run --mc <n> [--seed <s>]`: n runs with random values. Same
  seed gives identical results. Default seed printed: `notice: seed <s>`.
- R3: `lohuwika run --wc`: all corner combinations if ≤ 1024, else
  sensitivity-based worst case (one run per element plus final corners);
  method named in output.
- R4: With 054: per measurement min, max, mean, σ over all runs; with
  `.check`: yield `<passed>/<n>` and exit 3 if yield < 100 %.
- R5: Output CSV columns as 062 plus one column per toleranced element value.

## Edge cases and errors

- `--mc` and `--wc` together: `error E1060: choose --mc or --wc`, exit 2.
- `--mc 0` or > 100 000: `error E1061: --mc needs 1 to 100000 runs`, exit 2.
- `.tol` on unknown element: `error E1062: .tol: unknown element '<e>'`, exit 1.

## Affected areas

- Directive parsing, run loop (reuses 062), statistics in `crates/lohuwika-math/`, docs, `CHANGELOG.md`.

## Out of scope

- Correlated tolerances, temperature sweeps (later).

## Decisions and assumptions

- 2026-12-09: Default tolerances R 1 %, C 10 %, L 20 %, common values (assumed).
- 2026-12-09: RNG: `rand_chacha` seeded or own PCG; must give same numbers on Windows and Linux (assumed).
