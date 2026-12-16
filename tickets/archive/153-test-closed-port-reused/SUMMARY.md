# 153 - Summary

- Result: done. R1 to R3 met, eval C1 to C3 pass.
- Merged into: `dev`
- Version impact: none

## Change

`closed_port()` returns a guard `ClosedPort`: a socket bound without `listen`. No parallel
test gets the port, a connection is refused. The three callers keep the guard until their
end. It moved from `fake.rs` to `crates/lohuwika-cli/tests/support/mod.rs`, where its callers are.

New dev-dependency `socket2` 0.6.7 (MIT OR Apache-2.0, tests of `lohuwika-cli` only, in
`THIRD_PARTY.md`): the standard library cannot bind a TCP socket without `listen`. First try
without it, the local port of an open connection: on Windows another socket could still listen
on that port (CI, `closed_port_stays_closed` failed).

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
