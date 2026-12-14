# 044 - Summary

- Result: done. `crates/lohuwika-core/tests/golden.rs`: on Linux the 4 known
  deviating golden cases are checked over all samples against a ceiling
  (`LINUX_EXPECTED`) and must stay above 1e-9; all other cases and Windows
  keep 1e-9. `compare_csv` takes the limit as parameter.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: `PROGRESS.md` on the ticket branch (`f2e1027`),
  replaced by this summary.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-08 | Listed cases checked over all samples (largest error), not the first deviating sample | strict check; a later larger error must not hide |
| 2026-12-08 | Henry, decision 2026-12-08-044 option A: BJT ceiling 4e-6, LED 5e-7, valid until LoHuWiKa#009 | R1 values were first-sample errors; largest BJT error 3.392e-6 (0.42 uV on a 5e8 V/s edge, time shift 8.3e-16 s) |
| 2026-12-08 | Empty list on other systems (`cfg(not(target_os = "linux"))`) | R3: Windows unchanged |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-core --test golden` (Linux, after merge of `dev` with 006) | 3 passed; `golden: 69/73 cases match ...; 4 listed (Linux)`, LED 4.255e-7, BJT 3.392e-6 |
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `f43688b`) | 637 passed, 0 failed, 4 ignored |
| C2: ceiling `correctness_led_ladder1` 4e-7, BJT 3e-6 (temp) | fails, names cases and errors 4.255e-7, 3.392e-6 |
| C3: `correctness_led_ladder1.csv` = Linux result (temp, before merge) | `golden case correctness_led_ladder1 now matches; remove it from the Linux list (LoHuWiKa#044)` |
| C4: `sim_rc_fixed.csv` one value +1e-8 (temp) | fails as before: `sim_rc_fixed: sample t=0.00004 got 0e0, reference 1e-8 (rel 1e0)` |
| unknown name in the list (temp) | `unknown case no_such_case in Linux list` |
| `cargo fmt --all --check`; clippy `lohuwika-core --tests` Linux and `x86_64-pc-windows-gnu` | pass |
| C5, C6: CI run 48069357679 on `f43688b` | all jobs success: ubuntu-latest (golden with list), windows-latest (73 of 73 at 1e-9), cargo deny |

## Test changes

- TC-044-1: Linux list with ceilings in the golden test. Comment at
  `LINUX_EXPECTED`, `docs/TEST_CHANGES.md`, board, commits with trailer.
  Removal: LoHuWiKa#009 R10.

## Not verified, open points

- Idea from decision 2026-12-08-044 for 009: absolute floor per signal
  instead of point-wise relative error on steep edges. Not decided.
