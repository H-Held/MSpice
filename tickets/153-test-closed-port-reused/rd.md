# 153 - Test helper `closed_port()`: port can go to a parallel test

- Status: in-progress
- Difficulty: easy (one test helper)
- Task: none
- Requested by: LoHuWiKa#148
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/153-test-closed-port-reused
- Merge into: dev
- Needs: none
- Related: 057, 058, 148
- Decision: none
- Version impact: none

## Goal

Seen once, 2026-12-16, full test run: `esp32_demo` `c02` and `c04` failed, both
`error E1022: endpoint u1: no reply within 5000 ms`.

Cause: `closed_port()` in `crates/lohuwika-cosim/tests/support/fake.rs` binds
port 0, reads the number and frees the port. A `Fake` of a parallel test can get
the same number. Then the test that expects "connection refused" reaches that
fake and takes its only connection. Forced with both runs on one fake: same two
errors.

## Requirements

- R1: No other socket can listen on the port of `closed_port()` while the test
  uses it.
- R2: A connection to it is still refused.
- R3: Expected values and error texts of the tests unchanged.

## Edge cases and errors

- Linux, Windows and macOS.

## Affected areas

- `crates/lohuwika-cosim/tests/support/fake.rs`, its callers in
  `crates/lohuwika-cli/tests/cosim.rs` and `esp32_demo.rs`.

## Out of scope

- Engine, timeouts.

## Decisions and assumptions

- 2026-12-16: possible way: return a guard that keeps the port bound without
  `listen`. To check on all three systems.
