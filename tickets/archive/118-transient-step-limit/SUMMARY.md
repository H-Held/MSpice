# 118 - Summary

## Result

- `Settings::max_steps: Option<u64>` and `Settings::step_limit()`: `None` =
  larger of `MIN_DEFAULT_STEPS` (3 000 000) and `ceil(100 * stop / max_step)`,
  saturating (`as u64`), so huge `stop / max_step` gives `u64::MAX` (R1).
- Transient loop: limit from `step_limit()`, same loop for adaptive and
  `--fixed-step`. Error `maximum step count <n> exceeded at t = <time> s; raise
  it with --max-steps`, time as `{:.6e}` (R2).
- `lohuwika run --max-steps <n>`: `n` whole number >= 1; `0`, `x`, `-3`, `1.5`,
  empty: `lohuwika: error: --max-steps must be a whole number > 0, got '<v>'`,
  exit 2 (text as `route`); missing value: `option --max-steps needs a value`
  (R3). `--help` lists it. Doc: `docs/api/transient.md`.

## Checks (eval.md)

- C1: `repro/r2_step_limit.cir` exit 0, `vb_avg = 11.9999 V`; 1252 s wall
  time on the loaded shared machine, peak memory 14.3 GB (all samples are
  kept in memory; 3e6 steps reach t = 0.27 s, the run needs about 9e7 step
  attempts). Memory use of long runs is out of scope (speed, rd.md).
- C2: `--max-steps 1000`: exit 1, `maximum step count 1000 exceeded at t =
  8.829273e-5 s; raise it with --max-steps`.
- C3: `--max-steps 0` / `x`: exit 2, usage text.
- C4: `--fixed-step --max-steps 100000000`: on this branch alone the run
  stops with `source-ramp interpolation tolerance not reached` (bug 117: the
  B threshold on the PULSE ramp), not with the step limit. Checked on the
  stacked branch 117 (see its SUMMARY).
- C5: `--help` lists `--max-steps <n>` (test `c5_help_lists_max_steps`).

## Tests

- New: `lohuwika-core/tests/step_limit.rs` (5, one in `speed_medium`: 3.1e6
  fixed steps, 3.0 s release), `lohuwika-cli/tests/max_steps.rs` (7).
- No existing test changed.

## Full run

- After `git merge origin/dev` (with 116): 1189 passed, 0 failed, 8 ignored;
  `cargo fmt --check` ok; clippy (Rust 1.100, Docker) ok.

## Decisions

- 2026-12-11: default `max(3e6, 100 * stop / max_step)` as the ticket
  assumes. Reason: fixed-step needs `stop / max_step` steps; factor 100 leaves
  room for breakpoints, rejected and Newton-cut attempts of adaptive runs;
  3e6 floor keeps short runs as before.
- 2026-12-11: the limit counts step attempts (accepted and rejected), as the
  old counter did.
- 2026-12-11: `Option<u64>` field instead of `u64` with 0 = default: the type
  says "default" explicitly; `..Settings::default()` users are unaffected.
  Adding a pub field to `Settings` breaks only full struct literals outside
  the crate; none exist in the four repositories.
- 2026-12-11: engine message names `--max-steps` (CLI option) as the ticket
  requires, although the engine is also used without the CLI.
- 2026-12-11: docs page `docs/api/transient.md` (new) instead of a CLI page:
  no `run` page existed.
