# 050 - Progress

Updated: 2026-12-09

## State

Done locally; next: CI, SUMMARY, merge.

- `crates/mspice-core/src/sim/circuit/mod.rs`: `is_finite` checks in `nmos`
  (`k`, `vth`, `lambda`), `diode` (`is`, `vt`), `led_strand` (`k`, `s`, `p`);
  doc comments of the error cases.
- `crates/mspice-core/tests/finite_params.rs` (new): C1 to C4.

## Decisions and assumptions

- 2026-12-09: SPICE import edge case: the value parser already rejects
  numbers out of range (`1e400`: `<file>:<line>: error: dmod: number out of
  range '1e400' ...`, exit 1), so no non-finite value reaches the devices from
  a netlist; nothing to change there.
- 2026-12-09: LED check also rejects NaN in `k`, `s`, `p` (the ticket names
  infinity; NaN already failed `> 0.0`, now tested too).

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 872 passed, 4 ignored (golden test included) |
| `cargo test -p mspice-core --test finite_params` | 4 passed; with the old `mod.rs` 3 fail (C1, C3, C4) |
| `bench_circuits` 5 cases, old and new code | sample counts and checksums identical (C5) |

| Case | Samples | Checksum |
|---|---|---|
| bench_rc_ladder_10 | 501 | efdb8e705b16caf4 |
| bench_rc_ladder_100 | 501 | f3bedd35684fe01e |
| bench_diode_chain_20 | 101 | 128d0d6bb9d277f9 |
| bench_mos_bank_4 | 1217 | e2cbd93d2e12a28e |
| bench_mos_bank_32 | 1217 | e2b07d02ed7f317b |

## Test changes

None.

## Open questions

None.

## Next step

Push, CI, SUMMARY, merge.
