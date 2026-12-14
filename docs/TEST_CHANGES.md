# Test changes

Every permitted change of an existing expectation, limit or golden file, and
every skip. Rule:
[WORKFLOW.md](WORKFLOW.md#test-manipulation-is-forbidden). Never remove rows.

| ID | Date | Test | Change | Evidence | Proof that it still detects errors | Commit | Skip removed by |
|---|---|---|---|---|---|---|---|
| TC-001-1 | 2026-12-01 | `every_cli_golden_case_matches_byte_for_byte` (`lohuwika-cli`) | On other platforms, the include message in `basic` uses `/` instead of `\`. No golden file changed | `engine-golden/README.md`, "Known issues"; on Linux only this one line differed | 3 helper tests; on Linux, a changed line in `basic.stderr` makes the test fail | `218f4d0` | no skip |
