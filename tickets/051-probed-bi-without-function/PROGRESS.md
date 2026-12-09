# 051 - Progress

Updated: 2026-12-09

## State

Done locally; next: CI, SUMMARY, merge.

- `crates/mspice-core/src/sim/circuit/transient.rs` (`record`): a probed `Bi`
  without function pushes 0 A (R2), so `amps` and `currents` always have the
  same length (R1).
- Unit test in `transient.rs` (C2: `fn_ = None` set inside the crate; fails
  before the fix with 2 instead of 3 columns).
- `crates/mspice-core/tests/probe_columns.rs` (C1: probed `Bi`, `V`, `L` and
  LED; one current per probe in every sample; `Bi` value checked).

## Decisions and assumptions

- 2026-12-09: kept `fn_` optional (no type change of `Device`); R2 is
  reachable inside the crate, so the edge case "enforce the invariant" was
  not needed.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 870 passed, 4 ignored (golden test included) |
| `bench_circuits` 5 cases | sample counts and checksums as base (same as in 050) (C3) |

## Test changes

None.

## Open questions

None.

## Next step

Push, CI, SUMMARY, merge.
