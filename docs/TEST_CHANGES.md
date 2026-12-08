# Test changes

Every permitted change of an existing expectation, limit or golden file, and
every skip. Rule:
[WORKFLOW.md](WORKFLOW.md#test-manipulation-is-forbidden). Never remove rows.

| ID | Date | Test | Change | Evidence | Proof that it still detects errors | Commit | Skip removed by |
|---|---|---|---|---|---|---|---|
| TC-001-1 | 2026-12-01 | `every_cli_golden_case_matches_byte_for_byte` (`mspice-cli`) | On other platforms, the include message in `basic` uses `/` instead of `\`. No golden file changed | `engine-golden/README.md`, "Known issues"; on Linux only this one line differed | 3 helper tests; on Linux, a changed line in `basic.stderr` makes the test fail | `218f4d0` | no skip |
| TC-006-1 | 2026-12-08 | `all_golden_cases_match_cpp_engine` (`mspice-core`, `tests/golden.rs`) | All 38 `Settings` of the cases set `linear_backend: LinearBackend::Dense`. Golden data and limits unchanged | MSpice#006 R4, approved by Henry 2026-12-02: the C++ reference ran dense LU; `Auto` now picks the own sparse LU, `backend` is compared exactly | Same 69/73 cases pass as on Base (Linux); without the pin of one sparse case the test fails on `backend` (check C8); new test `sparse_lu_matches_dense_on_golden_circuits` compares `Auto` with `Dense` | trailer `Test-Change: TC-006-1` on `ticket/006-sparse-lu` | no skip |
