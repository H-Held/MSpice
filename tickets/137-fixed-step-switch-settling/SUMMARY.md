# 137 - Summary

- Result: `--fixed-step` settles after switch events (`S`, gate driver) as
  after B-source jumps (119). `small_current_switch.cir` fixed: `iout_rms`
  7.31 mA -> 4.919 mA (analytic 4.922 mA, -0.06 %).
- Merged into: not yet (branch `ticket/137-fixed-step-switch-settling`).
  Blocked by `decisions/open/2026-12-13-137-gate-driver-golden-values.md`.
- Version impact: Z
- Last complete progress: none (no `PROGRESS.md`; one session).

## Fix

- `transient.rs`: after the post-switch BE re-solve, fixed mode sets
  `settling`. Same loop as 119: step doubling with `abstol`/`reltol` until a
  full `max_step` meets the tolerance, then fixed steps.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-13 | Settling starts after the post-switch re-solve, event step not redone | Event step already placed on the switch time (`switch_crossing`); only the dynamics after it need resolution |
| 2026-12-13 | Golden files of the 4 cases regenerated from the Rust engine (stats and waveforms), TC-137-1 | Henry option A; golden test compares rows 1:1, new counts need new rows |
| 2026-12-13 | Edge case "no reactive node: no extra samples" not met: resistive cases +2 samples per event | Steps grow from restart step 0.1 `max_step` by doubling (0.2, 0.4, 0.8, 1.0); values exact. Avoiding it needs a predicted end (rejected) |
| 2026-12-13 | `models_gate_driver_gate` values change beyond 1e-9: asked Henry | Option A was asked as "values match"; changed golden values are Henry's decision |

## Rejected approaches

- End settling when the error predicted for a full step
  (`worst * (max_step/dt)^3`) meets the tolerance: no extra samples for
  resistive cases, but ends 119 kink settling too early:
  `small_current_ramp.cir` `iout_rms` 0.2525 mA, reference 0.2625 mA (test fails).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release -p mspice-cli --test fixed_step_small_currents` | `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.79s` |
| same, engine of `4fc724a`, switch tests | `test result: FAILED. 0 passed; 2 failed` (`switch fixed: 0.00731324, reference 0.004922`) |
| `cargo test --release -p mspice-cli --test fixed_step_ramp` | `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s` |
| `cargo test --release -p mspice-core --test golden` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.72s` |
| `cargo test --workspace --release` | 1256 passed, 0 failed, 8 ignored (107 `test result: ok` lines) |
| `cargo fmt --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` (Rust 1.100, Docker) | ok |

- New: `switch_jump_small_current_matches_the_analytic_value` (positive),
  `switch_jump_old_ringing_value_is_gone` (negative). Replace
  `switch_jump_is_not_settled_yet`; its adaptive and `out_avg` checks kept.
- Run time `models_switch_timing_fixed` (release, 7 x 1000 runs, median per
  run, machine under load, noisy): before 122.6, 69.6, 61.9, 127.1, 61.9 us;
  after 59.1, 62.6, 60.2, 70.9, 135.2 us. Median of medians 69.6 -> 62.6 us,
  within 2x. Newton iterations 104 -> 116.

## Test changes

TC-137-1 (`docs/TEST_CHANGES.md`).

| Golden case | Samples old | Samples new | Newton it. | Values against old data |
|---|---|---|---|---|
| `models_switch` | 2006 | 2010 | 2006 -> 2030 | same times identical; new times within 4.5e-14 rel |
| `models_gate_driver_load` | 10009 | 10012 | 10008 -> 10031 | same times identical; new times within 8.2e-13 rel |
| `models_gate_driver_gate` | 10009 | 10222 | 10008 -> 11756 | up to 3.6e-2 V off old; closer to 1 ps reference (`v(G)` 2.40e-2 V vs 4.95e-2 V) |
| `models_switch_timing_fixed` | 104 | 106 | 104 -> 116 | same times identical; new times within 2.2e-16 rel |

Other 69 golden cases unchanged.

## Not verified, open points

- `models_gate_driver_gate` values move beyond 1e-9 of the old data (more
  accurate): `decisions/open/2026-12-13-137-gate-driver-golden-values.md`.
- Board "Test changes" entry for TC-137-1: add at archive.
