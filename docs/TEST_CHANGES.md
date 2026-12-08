# Test changes

Every permitted change of an existing expectation, limit or golden file, and
every skip. Rule:
[WORKFLOW.md](WORKFLOW.md#test-manipulation-is-forbidden). Never remove rows.

| ID | Date | Test | Change | Evidence | Proof that it still detects errors | Commit | Skip removed by |
|---|---|---|---|---|---|---|---|
| TC-001-1 | 2026-12-01 | `every_cli_golden_case_matches_byte_for_byte` (`mspice-cli`) | On other platforms, the include message in `basic` uses `/` instead of `\`. No golden file changed | `engine-golden/README.md`, "Known issues"; on Linux only this one line differed | 3 helper tests; on Linux, a changed line in `basic.stderr` makes the test fail | `218f4d0` | no skip |
| TC-006-1 | 2026-12-08 | `all_golden_cases_match_cpp_engine` (`mspice-core`, `tests/golden.rs`) | All 38 `Settings` of the cases set `linear_backend: LinearBackend::Dense`. Golden data and limits unchanged | MSpice#006 R4, approved by Henry 2026-12-02: the C++ reference ran dense LU; `Auto` now picks the own sparse LU, `backend` is compared exactly | Same 69/73 cases pass as on Base (Linux); without the pin of one sparse case the test fails on `backend` (check C8); new test `sparse_lu_matches_dense_on_golden_circuits` compares `Auto` with `Dense` | trailer `Test-Change: TC-006-1` on `ticket/006-sparse-lu` | no skip |
| TC-044-1 | 2026-12-08 | `all_golden_cases_match_cpp_engine` (`mspice-core`, `tests/golden.rs`) | Linux only: the 4 known deviating cases are checked against a ceiling (`correctness_led_ladder1`, `-6`: 5e-7; `solver_bjt_no_charge_params`, `solver_bjt_params_inverter`: 4e-6) and must stay above 1e-9; all other 69 cases and Windows keep 1e-9. No golden file changed | decision 2026-12-01-001 (known Linux deviations), Henry 2026-12-08 (MSpice#044), decision 2026-12-08-044 (BJT 4e-6); largest errors 4.255e-7 and 3.392e-6 | ceiling 4e-7 for `correctness_led_ladder1` and 3e-6 for a BJT case fail; golden replaced by the Linux result fails with `now matches`; other case off by 1e-8 fails | commit with trailer `Test-Change: TC-044-1` on `ticket/044-golden-linux-expected` | MSpice#009 R10 removes the list |
