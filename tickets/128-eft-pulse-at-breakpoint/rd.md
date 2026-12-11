# 128 - Interference: EFT pulse index at a breakpoint is off by one

- Status: in-progress
- Difficulty: medium
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/128-eft-pulse-at-breakpoint
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

`Interference::eft_pulse_start` (`crates/mspice-core/src/sim/circuit/interference.rs`)
uses `floor((t - burst_start) * rep)` without tolerance. At `t` equal to a
pulse start returned by `next_event` (`burst_start + j / rep`) the floor
gives `j - 1` for many pulses (reviewer estimate about 37 % at rep 5 kHz,
not run). `step_limit` then measures from the previous pulse and returns no
limit at the start of the new 5/50 ns pulse; only the restart step bounds
it. Found by cleanup 116 (review of MSpice#104). Effect on results not
measured.

## Requirements

- R1: At a pulse start time from `next_event`, `eft_pulse_start` returns
  that pulse (same tolerance as `after()`).
- R2: `step_limit` at every pulse start of a burst is the front limit.

## Edge cases and errors

- Positive: unit test over all pulse starts of one burst at rep 5 kHz and
  100 kHz: `eft_pulse_start(t_j) == t_j`, `step_limit` finite.
- Negative: a time just before a pulse start still returns the previous
  pulse.
- Compare the EFT test waveforms before and after; record differences.

## Affected areas

- `crates/mspice-core/src/sim/circuit/interference.rs` and its tests (not `transient.rs`).

## Out of scope

- Other behaviour of `eft(...)` sources.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
