# 144 - Co-simulation: run does not end, or fails, at the stop time

- Status: in-progress
- Difficulty: medium (end condition in two time units, results must stay bit-identical)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#143
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/144-cosim-end-of-run
- Merge into: dev
- Needs: none
- Related: 057, 143
- Decision: none
- Version impact: Z

## Goal

`lohuwika run --cosim` hangs forever at the end of the run for some `.tran`
values. Seen 2026-12-15 on `8c6a38c` with one `out` pin, adaptive and
`--fixed-step`: `.tran 1u 200u`, `.tran 10n 3u`, `.tran 10u 10m`. No hang:
`1u 1m`, `1u 3m`, `10u 700u`, `1u 330u`.

Cause: the step loop ends at `t >= stop - 1e-14`, so `Transient::time()` can
end just below `stop`. The co-simulation loop (`run.rs` `Loop::run`) waits for
`time >= stop`; every endpoint is already at `stop` and nothing moves.

Same place: an output event at the last ps of a stop time that is no whole
number of ps fails. `.tran 1n 0.3333333333333u`, event at 333334 ps:
`simulation failed: E0354: advance_to: time 0.000000333334 is after stop time
0.0000003333333333333`.

## Requirements

- R1: A co-simulation ends when all endpoints and the engine are at the stop time, for every valid `.tran`.
- R2: An output event at the last accepted ps (`ceil(stop)` in ps) ends the run without error; it is in the events file.
- R3: Runs that end today: CSV, events file and messages byte-identical.

## Edge cases and errors

- Endpoint stops early exactly at the stop time: no further `advance`, `bye` `done`.
- Endpoint sends no reply in the last window: E1022 as before, no hang.

## Affected areas

- `crates/lohuwika-cosim/src/run.rs`: end condition, landing on `t_e`.
- `crates/lohuwika-cli/tests/cosim.rs`: tests.

## Out of scope

- Step control and the `1e-14` end tolerance of the engine (golden data).
- Protocol.

## Decisions and assumptions

- 2026-12-15: fix in the co-simulation loop, not in `Transient` (assumed).
