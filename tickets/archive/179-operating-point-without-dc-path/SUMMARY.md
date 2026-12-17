# 179 - Summary

- Result: done. An operating point held only by the helper conductance of 1e-12 S is not
  taken. `.tran` starts from 0 V with the known warning, `.op` fails with a clear text.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `27d386f`, `tickets/179-operating-point-without-dc-path/PROGRESS.md`

## How it works

- After the continuation: a node above 1 kV and above 10 times the largest voltage source
  at t = 0 starts a check. One more solve with 1e-11 S and a step of 1e12 s. A node above
  1 kV that moves by more than 10 % is held by the helper.
- The compiled solver hands such a solution to the general solver, so the rule exists once.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `current_into_a_capacitor_starts_from_zero`; fails on `b7f5c07` |
| C2 | pass: `integrator_regulator_starts_from_zero_and_regulates`; same netlist on `b7f5c07`: 24 V |
| C3 | pass: `op_of_a_current_into_a_capacitor_is_an_error` |
| C4 | pass: `high_voltage_with_a_dc_path_keeps_its_operating_point` |
| C5 | pass: golden tests; suite50 CSV 50 of 50 byte-identical to `b7f5c07` |

User project: 58 netlists, all checks pass; before, `buck5v_lastsprung_24v` gave 23.32 V
instead of 5.218 V (ngspice 39: 5.218 V).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-17 | Check only above 1 kV | Real nodes that see only leakage keep their operating point |
| 2026-12-17 | Fall back to 0 V, as before for "not found" | Known behaviour and text, no new start mode (ENG-02) |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux container, Chromium) | 1595 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 0 errors, 0 warnings |

## Test changes

None. New tests only.

## Not verified, open points

- Windows: only by CI.
- Found, not fixed here (Linux, ngspice 39 as reference), tickets 180 (inductor), 181 (small
  currents), 182 (`.ic`):
  - Below the limit: 0.5 nA into 10 pF starts at 500 V; after 1 ms 500.1 V, ngspice 0.050 V.
  - Same fault for currents: 1 V across an ideal 1 mH starts at 1.46e9 A without a warning,
    ngspice 1.01 A after 1 ms.
  - `.ic v(x)=0` without `uic` does not hold the node in the operating point: 1 uA into
    10 nF started at 1e6 V despite `.ic`; now right only through this fix.
