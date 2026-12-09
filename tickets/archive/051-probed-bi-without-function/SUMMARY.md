# 051 - Summary

- Result: done. A probed `Bi` without function reports 0 A; current columns stay aligned.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: `PROGRESS.md` on the ticket branch (`631bd36`),
  replaced by this summary.

## Decisions and assumptions

- 2026-12-09: kept `fn_` optional (no type change of `Device`); R2 is
  reachable inside the crate, so the edge case "enforce the invariant" was
  not needed.

## Tests

CI run 48423450343: fmt + clippy + test on ubuntu-latest and
windows-latest, cargo deny: success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 870 passed, 4 ignored (golden test included) |
| `bench_circuits` 5 cases | sample counts and checksums as base (same as in 050) (C3) |

## Test changes

None.

## Open points

None.
