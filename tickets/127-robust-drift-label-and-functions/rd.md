# 127 - Robust: drift label `7.000000000000001%` and drift of interference functions

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/127-robust-drift-label-and-functions
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

Found by cleanup 116 (review of MSpice#100 with MSpice#104), seen 2026-12-11:

- `mspice robust div.cir --parts R1 --faults drift --drift 7` prints
  `drift +7.000000000000001%` (`fault.rs` `percent(d)` formats `d * 100`
  of `d = 7 / 100`). Same in the JSON.
- `--parts V1 --faults drift` on `V1 in 0 mains(rms=230 harm=(3 5 0))`:
  both variants fail with `E1341: ... harmonic order 3.6 must be an integer`.
  The fallback of `scale` multiplies every number token of a source, also
  harmonic orders, `seed`, `rep`, `delay`, `period` and dip times.

## Requirements

- R1: The label shows the percentage as given (`7%`, `5.5%`).
- R2: Drift of a source with an interference function scales only its level
  (`rms`, `level`, `amp` as documented in `docs/parts/interference.md`);
  documented in `docs/api/robust.md`.

## Edge cases and errors

- Positive: `--drift 7` gives `drift +7%` and `drift -7%`; `--drift 5.5`
  gives `5.5%`.
- Positive: mains source with harmonics, drift 20 %: both variants run; the
  rms is scaled.
- Negative: the old token-wise scaling of `harm=(3 5 0)` (unit test of
  `scale`): orders unchanged.

## Affected areas

- `crates/mspice-spice/src/fault.rs`, `crates/mspice-cli/src/robust_cmd.rs`, `docs/api/robust.md`, tests.

## Out of scope

- Other behaviour of `mspice robust`.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
