# 148 - Co-simulation: checkpoints per endpoint, also for `adc` pins

- Status: in-progress
- Difficulty: hard (lockstep of several endpoints)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#143
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/148-cosim-checkpoint-per-endpoint
- Merge into: dev
- Needs: none
- Related: 057, 143
- Decision: none
- Version impact: Z

## Goal

Two endpoints: A reads a net with an `adc` pin, B drives it. A is granted the
window first and asks `sample`; then B stops early inside the window. A has got
the voltage of the discarded engine run. Seen 2026-12-15 on `8c6a38c`
(`.tran 10u 1m`, B `edge` at 103 us, A `sample` at 108 us, both offer
`checkpoint`): A first in the file gets 0 V, B first gets 3.2195 V (correct).
No notice.

Cause: `run.rs` uses checkpoints only when the run has an `in` pin and all
endpoints offer `checkpoint`. `docs/api/cosim.md` says per endpoint, and that
an endpoint that ran past `t_e` goes back by `restore`.

## Requirements

- R1: Checkpoints are decided per endpoint: capability `checkpoint` agreed, and at least one `in` or `adc` pin or a second endpoint in the run.
- R2: An endpoint with checkpoint that ran past the early stop of another one goes back and runs again; its `sample` answers come from the final engine run. The order in the file does not change the values.
- R3: An endpoint without `checkpoint` that got a `sample` answer later than `t_e`: notice `cosim: <endpoint>.<pin>: sample answered before an output event at <t> s (no checkpoint)`, once per pin.
- R4: One endpoint with only `out` pins: no `checkpoint` message, output unchanged.

## Edge cases and errors

- One endpoint offers `checkpoint`, the other does not: the first one goes back, the second gives a notice.
- `t_e` equal to the sample time: the answer stays valid (level changes after `t_e`).

## Affected areas

- `crates/lohuwika-cosim/src/run.rs` `window_step`.
- `docs/api/cosim.md` window steps 3 and 5, notice text.

## Out of scope

- Protocol.
- `checkpoint` in lohuwika-emu.

## Decisions and assumptions

- 2026-12-15: text of the new notice (assumed).
