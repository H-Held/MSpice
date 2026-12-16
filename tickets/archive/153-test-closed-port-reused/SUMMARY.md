# 153 - Summary

- Result: done. R1 to R3 met, eval C1 to C3 pass.
- Merged into: `dev`
- Version impact: none

## Change

`closed_port()` in `fake.rs` returns a guard `ClosedPort`. Its port is the local port of one
end of an open connection: in use, so no parallel test gets it, but nothing listens on it.
Standard library only. The three callers keep the guard until their end.

## Tests

| Command | Result |
|---|---|
| `lohuwika-cli --test cosim --test esp32_demo` | 56 and 7 passed, 0 failed |
| new test `closed_port_stays_closed` (C1, C2), 100 repeats, Linux | 0 failed |
| Windows | CI of the branch |

## Test changes

Helper only. No expected value or error text changed.

## Deviations

- macOS: not tested, the CI has Linux and Windows only.
