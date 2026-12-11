# 121 - Test `c14_read_only_folder_is_e1333` fails when run as root

- Status: in-progress
- Difficulty: easy (one test)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/121-root-read-only-test
- Merge into: dev
- Needs: none
- Related: studio#023 (same problem in Studio)
- Decision: none
- Version impact: none

## Goal

`crates/mspice-cli/tests/mech_cli.rs` test `c14_read_only_folder_is_e1333`
makes a folder read-only and expects `E1333`. Its own comment says it needs
a user without root rights, but it does not check that: in a Docker
container as root the write succeeds and the test fails
(`assertion left == right failed`, `mech_cli.rs:305`). `cargo test` as root
is the default in many CI and container setups.

## Requirements

- R1: The test first probes whether the read-only folder is really
  unwritable (try to create a file). If it is writable, the test prints one
  line `skipped: folder writable (root?)` and passes.
- R2: As a normal user the test still checks `E1333` unchanged.

## Edge cases and errors

- Search all tests of the repository for the same pattern
  (`set_readonly`, `from_mode(0o555)`, `0o444`) and treat them the same way.

## Affected areas

- `crates/mspice-cli/tests/mech_cli.rs`, other tests found by the search.

## Out of scope

- Product code.

## Decisions and assumptions

- 2026-12-11: seen in `simulation_2026-12-11/ergebnisse/mspice_tests.log`
  (Docker, root).
