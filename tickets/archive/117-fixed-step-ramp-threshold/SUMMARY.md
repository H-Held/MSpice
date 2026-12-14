# 117 - Summary

## Result

- Cause as in rd.md: the fixed-step ramp check compares the half step with
  the linear interpolation of the step ends. A node behind a threshold jumps
  inside the step, the error never drops below 1, the step shrinks to
  `max_step * 1e-9` and the run fails.
- Fix in the fixed-step loop of `transient.rs` (R2, option "locate the
  crossing"): a node off the interpolation whose half-step value equals one
  end of the step (within the same tolerance) is a jump. The existing step
  cut already moves the step end onto the jump; at the old failure point
  (`dt <= 1e-9 * max_step`) a step whose only nodes off the interpolation
  are jumps is accepted instead of failing. All steps before that point are
  unchanged: every run that worked before is bit-identical.
- `repro/r1_ramp_threshold.cir --fixed-step`: exit 0, `gmax = 1`, edge of `g`
  at the crossing 1.009090909 us to the 10 digits of the CSV (C1). Adaptive
  edge within 10 ns (C2). 38 CSV rows around each rising edge (the step cut
  approaching the crossing).
- Unresolvable ramp (node `v(a)*sin(1e19*time)`): still `source-ramp
  interpolation tolerance not reached` (R3, C4).

## Tests

- New `lohuwika-cli/tests/fixed_step_ramp.rs` (6): C1, C2, two thresholds in
  one step (both edges at their crossings, in time order), threshold at a
  step end (one edge), C4, C5 (`r1b_time_source` workaround). Fixture
  `tests/data/cli/ramp_threshold.cir` (copy of the repro).
- Golden test: 73/73 cases, unchanged (C3). No existing test changed.

## Decisions

- 2026-12-11: locate the jump by the value test instead of recognising
  switching elements (first option of R2). Reason: B sources are closures,
  the engine cannot see a comparison; the value test works for any element.
  Smooth nodes (half-step value between the ends) keep the old tolerance.
- 2026-12-11: a first version bisected the step (half step accepted when the
  jump lay in the second half, about 10 rows per edge). It changed the sample
  count of 7 golden cases (MOS mirrors, LED ladders: their sharp bends count
  as jumps), although every value matched. Rejected: golden data must not
  change. The kept version acts only where the run failed before.

## Full run

- Stacked on 118, before merging the newest `origin/dev`: 1195 passed,
  0 failed, 8 ignored; `cargo fmt --check` ok; clippy (Rust 1.100, Docker)
  ok. After `git merge origin/dev` (only tests and docs of 121, 123 changed):
  the changed tests (`mech_cli`, `protocol_uart`, `lohuwika-trace`) and the
  tests of 117 and 118 pass.
- 118 C4 (`--fixed-step --max-steps 100000000 r2_step_limit.cir`) needs this
  fix; run started on this branch, result in the 119 report (about 8e7 steps
  on the loaded machine).
