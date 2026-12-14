# 029 - Progress

Updated: 2026-12-14 12:30 UTC

## State

- `transient.rs`: time loop moved into `Run` (start, advance, finish); `run` = start +
  advance(stop) + finish. `RunState` = capture/apply of all carried state.
- `stepwise.rs`: public `Transient`, `Snapshot`, codes E0350-E0354.
- Bench checksums of the 5 cases equal to Base `abc8eaf`.

## Next step

Tests `tests/stepwise.rs` (C1-C14), docs, CHANGELOG, TASKS, full test run, timing.

## Decisions and assumptions

- 2026-12-14: snapshot does not copy samples, only their count; restore truncates. Reason:
  O(1) in run length (shooting snapshots every period).
- 2026-12-14: E0352 needs a not-started state: `Transient::new()` + `start(&mut self, ..)`.
- 2026-12-14: E0354 added (target after `stop`, NaN target): the loop limit uses `stop`.
- 2026-12-14: circuit identity = id per `Circuit` object (process counter) plus unknown,
  device and junction counts.

## Tests

| Command | Result (summary line) |
|---|---|
| `bench_circuits <case> 1`, 5 cases, Base vs branch | checksums equal |

## Test changes

None.

## Open problems
