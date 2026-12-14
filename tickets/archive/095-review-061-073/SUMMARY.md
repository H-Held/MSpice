# 095 - Summary

- Result: done. Henry's review of 061 b) and 073 d) (mail 2026-12-11):
  E1040 says `largest update <r>`; licence page: lohuwika-eda
  `GPL-3.0-or-later`, full Commons Clause sentence, "Simulator and Studio:
  free to use, not for resale" in heading, description and footers.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `a8184c1`, `tickets/095-review-061-073/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | rename to `largest update`, no real KCL residual | the number stays what 061 confirmed; f(x) is not kept on the failure path |
| 2026-12-11 | footers and page description use the same scope as the heading (R4) | Henry named the heading; the footers said the same for all parts (assumed) |

## Rejected approaches

- Compute f(x) for E1040: engine change for an error text.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 952 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (1.100, Docker) | clean |
| C2 `grep -rn "last residual" crates docs` | only the TC-095-1 test comment |
| C5 `grep -rn "LoHuWiKa is free to use" site` | no hit |
| CI `ticket/095-review-061-073` | green (Linux, Windows, deny) |

## Test changes

- TC-095-1: `c7_no_convergence_is_e1040` expects `(largest update `; old
  test failed on the new text.
- TC-095-2: `c7_licence_page_names_all_licences` stricter; fails on the old
  page.
- Both in docs/TEST_CHANGES.md, board "Test changes", commit trailers, test
  comments.

## Open points

- 020, 076: Henry's written confirmation still open.
