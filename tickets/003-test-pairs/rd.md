# 003 - Find and add missing positive or negative tests

- Status: blocked
- Difficulty: medium (many tests, clear rule)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/003-test-pairs
- Merge into: dev
- Needs: MSpice#002 (accepted Rust code on `dev`)
- Related: none
- Decision: none
- Version impact: Z

## Goal

Every existing feature has a positive and a negative test. New and changed
tests already follow this rule.

## Requirements

- R1: `docs/TEST_PAIRS.md` lists every public feature, CLI command and
  diagnostic code with its positive and negative test. Missing tests are marked.
- R2: Every missing test is added. Negative tests check exact code and text, and
  unchanged data where data could change.
- R3: A check in CI fails when a row in `docs/TEST_PAIRS.md` has no positive or
  no negative test, or names a test that does not exist. Error:
  `TEST_PAIRS: <feature>: missing <positive|negative> test` or
  `TEST_PAIRS: <feature>: unknown test <name>`.

## Edge cases and errors

- No error path: use a limit, a forbidden state change, or a deliberately wrong
  result that must be detected.
- New test finds a bug: separate bug ticket. Do not adapt the expected value.

## Affected areas

- `crates/*/tests`, `library/tests`, `docs/TEST_PAIRS.md`, CI.

## Out of scope

- Changing existing expectations, tolerances or golden data.

## Decisions and assumptions

- 2026-11-29: this ticket is Henry's order for the CI change in R3 (protected
  `.github/`).
