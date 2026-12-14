# 050 - Summary

- Result: done. `nmos`, `diode`, LED strand reject NaN and infinite parameters like `pmos`.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: `PROGRESS.md` on the ticket branch (`e40db7e`),
  replaced by this summary.

## Decisions and assumptions

- 2026-12-09: SPICE import edge case: the value parser already rejects
  numbers out of range (`1e400`: `<file>:<line>: error: dmod: number out of
  range '1e400' ...`, exit 1), so no non-finite value reaches the devices from
  a netlist; nothing to change there.
- 2026-12-09: LED check also rejects NaN in `k`, `s`, `p` (the ticket names
  infinity; NaN already failed `> 0.0`, now tested too).

## Tests

CI run 48422465845: fmt + clippy + test on ubuntu-latest and
windows-latest, cargo deny: success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 872 passed, 4 ignored (golden test included) |
| `cargo test -p lohuwika-core --test finite_params` | 4 passed; with the old `mod.rs` 3 fail (C1, C3, C4) |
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

## Open points

None.
