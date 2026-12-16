# 157 - Co-simulation: inputs and outputs in the last window

- Status: in-progress
- Difficulty: medium (end of the time loop)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#155
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/157-cosim-inputs-in-last-window
- Merge into: dev
- Needs: none
- Related: 144, 154, 155
- Decision: none
- Version impact: Z

## Goal

Two faults at the stop time, seen on `09cccba`, endpoints without `checkpoint`:

1. New with 154. One endpoint, late UART byte of the last window (`.tran 1u
   132.5u`), answered with an `edge` at the same time: exit 1, `simulation failed:
   E0350: advance_to: time 0.000132499999 is before current time 0.0001325`. Cause:
   the engine is at the stop time, the endpoint 1 ps before it.
2. Older. Reader first in the file, `edge` of the second endpoint at 299.5 us, stop
   300 us: the reader is at the stop time already and never gets the input. No
   notice. Same for a UART byte with a large step.

## Requirements

- R1: An output event in the last ps before the stop time ends the run normally.
- R2: An input that an endpoint can no longer get, because it is at the stop time,
  gives one notice per pin: `cosim: <endpoint>.<pin>: input at <t> s lost: the
  endpoint is at the stop time (no checkpoint)`.
- R3: Runs without such an input: output unchanged.

## Edge cases and errors

- Sender first, or with `checkpoint`: input arrives, no notice.

## Affected areas

- `crates/lohuwika-cosim/src/run.rs`, `docs/api/cosim.md`.

## Out of scope

- Protocol draft (`advance` to `t_acc` stays forbidden, 9.3).

## Decisions and assumptions

- 2026-12-16: found by the review in 155, proven by runs.
- 2026-12-16: a notice, not a later delivery: there is no time left (assumed).
