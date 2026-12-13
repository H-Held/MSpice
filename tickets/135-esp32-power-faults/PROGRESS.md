# 135 - Progress

Updated: 2026-12-13 18:45 UTC

## State

- Test `crates/mspice-cli/tests/esp32_power.rs`: 16 tests (C1 to C16), all
  pass. Doc `docs/esp32-power-faults.md` written.
- Not committed: no git identity on the build machine. Changes uncommitted on
  `ticket/135-esp32-power-faults`.

## Next step

- Commit (`git commit -s`), lock on `dev`, full fast test run, CHANGELOG and
  TASKS entry at merge.

## Decisions and assumptions

- 2026-12-13: Limits and generic models: see `rd.md` and the doc.
- 2026-12-13: Limits as `.check` in each netlist; 070 (ratings) not done.
- 2026-12-13: LDO as `B` source; input current over 10 mOhm sense resistor
  (`B` cannot use `i(...)`).
- 2026-12-13: Closed-form references where possible (RLC peak, diode
  equation, RC on ramp, Thevenin) to avoid copying current output into
  expected values.

## Ideas

- Once 070 is merged: same circuits with `vmax=`/`imax=` on the pins.
- `.meas ... when`/`at=<measurement>` would remove the CSV helper of C11-C13.

## Rejected approaches

- TVS on 5 V hot plug: 5 V TVS clamps far above 6 V, no help.
- Bulk cap against TX droop: needs over 1 mF.

## Tests

Docker `mspice-emu-build` (Linux), release.

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p mspice-cli --test esp32_power` | `test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.06s` |
| `cargo test --release --locked -p mspice-cli -- --skip speed_medium --skip speed_slow` | all 30 test binaries `ok`, 0 failed (2 ignored, existing) |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --release --locked -p mspice-cli --test esp32_power -- -D warnings` | no warnings |

Time class: fast. Per test, median of 3, release, one thread: 0.01 s to
0.18 s (max C13 0.18 s).

## Test changes

None.

## Open problems

- Fast tests of the other crates not run (no change there).
- Windows build not run (Linux Docker only).
