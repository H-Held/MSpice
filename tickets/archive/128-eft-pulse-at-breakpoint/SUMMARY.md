# 128 - Summary

## Result

- `Interference::eft_pulse_start` uses `after(t)` (same tolerance as
  `next_event`) for the burst and pulse index (R1). At every pulse start the
  active pulse is that pulse and `step_limit` is the front limit (R2).
- Before: 44 of 150 pulse starts (first two bursts, 5 kHz, delay 0) gave the
  previous pulse and no step limit (measured with the new test on `dev`).

## Waveforms before and after (2026-12-11)

`lohuwika run` of the EFT test netlists, `dev` (28a6b19 code) against this
branch, generator into 50 Ohm:

| Netlist | Rows before / after | Result |
|---|---|---|
| `level=2k delay=100n`, `.tran 1n 1u` | 1002 / 1002 | byte-identical |
| `level=2k delay=1u`, `.tran 1u 3u 0 1u` | 90 / 90 | byte-identical |
| `level=1k` (5 kHz), `.tran 1u 16m` | 22277 / 22428 | peak per pulse: before 7 of 75 pulses 389 V to 495 V, after all 499.98 V |
| `level=1k rep=100k`, `.tran 1u 301m` | 312776 / 313766 | before 10 of 75 pulses below 495 V (min 389 V), after all 499.98 V |

Expected peak: half the open-circuit level into 50 Ohm (500 V). The fix
removes under-resolved pulse fronts; the existing EFT checks only look at
the first pulse, so they passed before.

## Tests

- New unit tests (`interference.rs`): `eft_pulse_start_at_every_breakpoint`
  (rep 5 kHz and 100 kHz, delays 0, 1 ms, 12.3 ms, 150 starts each: right
  pulse and front limit), `eft_time_before_a_pulse_start_is_the_previous_pulse`
  (1 ns before: previous pulse; before the delay: none; step limit infinite).
- Full run after merging `dev` (854d66d):
  `cargo test --workspace --release --locked --no-fail-fast`: 1183 passed,
  0 failed, 8 ignored.
- `cargo fmt --all --check` ok; clippy 1.100 (Docker) `-D warnings`: 0.

## Decisions

- 2026-12-11: tolerance `after()` also for the burst index and the delay
  check: a burst start from `next_event` has the same rounding problem.

## Test changes

- none.

## Version impact

- Z (results of EFT runs change: pulses that were under-resolved now reach
  their peak).
