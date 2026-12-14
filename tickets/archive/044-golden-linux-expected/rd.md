# 044 - Golden test on Linux: strict list of the 4 known deviations until LoHuWiKa#009

- Status: done
- Difficulty: easy (small change in one test, strict checks, test-change record)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/044-golden-linux-expected
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#001, LoHuWiKa#005, LoHuWiKa#009 (removes the list, R10)
- Decision: Henry, 2026-12-08 (based on [2026-12-01-001](../../../decisions/closed/2026-12-01-001-golden-linux.md)); BJT ceiling: [2026-12-08-044](../../../decisions/closed/2026-12-08-044-bjt-ceiling.md)
- Version impact: Z

## Goal

`all_golden_cases_match_cpp_engine` is red on Linux since the Rust takeover
(4 of 73 cases, known, decision 2026-12-01-001). CI on Linux is therefore always
red and misses new errors. A strict list of exactly these 4 cases makes CI
green again and still catches every new deviation. LoHuWiKa#009 removes the list.

## Requirements

- R1: Only on Linux (`cfg(target_os = "linux")`): list in
  `crates/lohuwika-core/tests/golden.rs` with case and ceiling of the relative
  error:
  | Case | measured 2026-12-08 | ceiling |
  |---|---|---|
  | `correctness_led_ladder1` | 4.26e-7 | 5e-7 |
  | `correctness_led_ladder6` | 4.26e-7 | 5e-7 |
  | `solver_bjt_no_charge_params` | 3.392e-6 (largest; first sample 5.01e-9) | 4e-6 (decision 2026-12-08-044) |
  | `solver_bjt_params_inverter` | 3.392e-6 (largest; first sample 5.01e-9) | 4e-6 (decision 2026-12-08-044) |
- R2: A listed case passes on Linux only if its error is above 1e-9 **and**
  at most its ceiling. Above the ceiling: fail. At most 1e-9: fail with
  `golden case <name> now matches; remove it from the Linux list (LoHuWiKa#044)`.
- R3: All other 69 cases and all of Windows unchanged: 1e-9.
- R4: Test change `TC-044-1`, recorded in all five places of WORKFLOW
  (comment, `docs/TEST_CHANGES.md`, `SUMMARY.md`, board "Test changes",
  commit trailer). Removal ticket: LoHuWiKa#009 R10.
- R5: CI job `fmt + clippy + test (ubuntu-latest)` green on `dev` after merge.

## Edge cases and errors

- Case listed but missing in `CASES`: test fails with `unknown case <name> in Linux list`.

## Affected areas

- `crates/lohuwika-core/tests/golden.rs`, `docs/TEST_CHANGES.md`, `CHANGELOG.md`.

## Out of scope

- Golden data, the 1e-9 limit, the engine. Windows behaviour.

## Decisions and assumptions

- 2026-12-08: Henry: accept strict expected list (recommendation of his AI).
  Values: Windows/WSL report of 2026-12-08 (WSL Ubuntu, Rust 1.100.1). Ceiling
  = next round value above the measurement.
- (assumed) CI `ubuntu-latest` gives the same 4 values. If not: record measured
  values, open a decision; do not raise a ceiling alone.
