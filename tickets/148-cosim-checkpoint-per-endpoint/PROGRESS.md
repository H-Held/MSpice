# 148 - Progress

Updated: 2026-12-15 22:40 UTC

## State

Design done, no code yet.

## Cause

To prove by tests first. From reading `run.rs` (`window_step`):

1. As in the ticket: checkpoints only with an `in` pin in the run and when all
   endpoints offer `checkpoint`. An `adc` pin alone gets none.
2. New: after an early stop, inputs are compared with the final engine run,
   `sample` answers never. An endpoint keeps values of the discarded run also
   when it was not granted past `t_e` (other steps: other interpolation).
3. New: the redo of a window (`land`) runs without checkpoints: a second early
   stop there meets endpoints that cannot go back (late input, wrong sample).

## Design

Rule: at the end of a window every endpoint with a checkpoint has got exactly
what the kept engine run gives, up to its `t_acc` = `t_e`.

1. Engine snapshot, run to `until` (unchanged).
2. Checkpoint per endpoint: agreed, and an `in` or `adc` pin or a second
   endpoint. Taken just before its first grant in the window.
3. Grants in file order; an early stop shrinks the grant of the next ones
   (unchanged; runs without `checkpoint` stay byte-identical).
4. Early stop. `t_e` = earliest stop. Repeat:
   a. Engine: snapshot back, land on `t_e`, read the inputs again.
   b. Every endpoint with checkpoint that ran past `t_e`, or whose inputs or
      sample answers differ from this engine run: `restore`, inputs again,
      `advance {t_e}`.
   c. One of them stops earlier: new `t_e`, again from a. Else done.
5. Commit: output events, notices, events log.

- Order in the file: step 3 and each round of 4 give the minimum over all
  endpoints, whatever the order. So the sequence of `t_e` and the engine runs
  are the same.
- End: `t_e` falls by at least 1 ps per round. Limit against an endpoint that
  comes 1 ps earlier each time: after 16 rounds `t_e` goes halfway to the
  start of the window (a shorter window is always allowed).
- `t_e` = start of the window: no `advance` possible (P0010). The endpoint goes
  back only, its stop has no events.
- Input exactly at `t_e`: no restore for the endpoint that stopped there itself
  (c18); it goes out in the next window at `t_acc`. An endpoint that stands at
  `t_e` without an event gets it now, as after a restore.
- Discarded run: `sample` answers are kept per stop and replaced with it;
  applied inputs come back with the checkpoint; the events log is written at
  commit only.
- Without checkpoint: late input as before. New: a sample answered later than
  the final `t_e` with an output event at `t_e`: notice, once per pin.
- End of the run (144): `land` and the end condition stay.

## Decisions and assumptions

- 2026-12-15: sample answers are compared for equality, no tolerance: else
  the answer depends on the order in the file.
- 2026-12-15: grants stay in file order. Endpoints with checkpoint first would
  avoid late samples, but C3 wants the notice.
- 2026-12-15: K8 of 143 (inputs copied per window) not here: the resync of
  endpoints without checkpoint rewrites the list, a length is not enough.

## Next step

Tests, then code.
