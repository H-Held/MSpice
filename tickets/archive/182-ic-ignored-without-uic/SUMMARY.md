# 182 - Summary

- Result: done. `.ic` without `uic` holds the net while the operating point of `.tran` is
  computed; from the first time step on it is free.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `3a56dcc`, `tickets/182-ic-ignored-without-uic/PROGRESS.md`

## How it works

- General solver: 1e9 S from the net to its value, only in the operating point of a
  transient. The compiled solver asks the general one when there are initial voltages.
- A value missed by more than 1e-3 (relative, at least 1 mV): no operating point, start from
  the `.ic` values. Example: ideal inductor from the net to a source.
- `Circuit::fixed_by_source` (new): net fixed by voltage sources alone, gives the notice.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `rc_charges_from_zero_and_discharges_from_its_initial_voltage` (compiled and general solver); netlists A and B on `45c4e32`: 1 V and 0 V |
| C2 | pass: `other_nets_follow_the_held_one` |
| C3 | pass: `ic_at_a_voltage_source_is_ignored_with_a_notice`. The notice has `<netlist>:<line>: ` in front, as all import notices |
| C4 | pass: `held_net_without_a_dc_path_starts_there_without_a_warning` |
| C5 | pass: `uic_and_op_are_unchanged`, golden tests; suite50 48 of 50 byte-identical |

The 2 other suite50 netlists have `.ic` without `uic`. RMS deviation from ngspice 39,
before and after: `timer_l2_pwm_four_phase_buck` `v(vo)` 0.773 V and 0.00025 V, `v(mthr)`
0.505 V and 0.0005 V; `timer_s2_comparator_555_astable` `v(tca)` 0.105 V and 0.104 V.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-17 | Nets fixed by behavioural or controlled voltage sources: always the notice | Their value is not known at import |
| 2026-12-17 | Warning text of a missed value unchanged (`starts from 0 V`) | Known text; docs name the `.ic` values |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux container, Chromium) | 1601 passed, 0 failed, 14 ignored |
| fmt, clippy `-D warnings` | pass |

## Test changes

None. New file `crates/lohuwika-cli/tests/ic.rs`.

## Not verified, open points

- Windows: only by CI.
