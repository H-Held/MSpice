# 168 - Tests: sporadic co-simulation failure on Windows, path with spaces

- Status: in-progress
- Difficulty: easy (causes known)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/168-windows-test-fixes
- Merge into: dev
- Needs: none
- Related: 147, 153
- Decision: [Linux text](../../../decisions/closed/2026-12-17-168-linux-lost-connection-text.md) (closed, A)
- Version impact: none

## Goal

Two tests fail although the program is correct. This hides real failures.

## Findings

**1. `close_without_bye_is_a_lost_connection`** (`crates/lohuwika-cli/tests/cosim.rs`)

- Windows 11, 40 repeats: 11 failures on `ee0ae70`, 13 with the changes of 162. Not caused by them.
- The test expects the text of a failed **send**: `connection lost: <reason>`. In the failed runs the
  engine reports, correctly, the failed **receive**:
  `lohuwika: error E1028: endpoint e0: connection lost while waiting for a reply to 'advance'`.
- Cause: a race. The other side closes. If the close arrives before the next `advance` is sent, the send fails. If
  the send still succeeds, the following read sees the end. On Windows both happen. Both are E1028.

**2. Tests in `crates/lohuwika-cli/tests/interference.rs`**

- 25 failures when the checkout path contains a space. The helper writes `.include <path>` without quotes.

## Requirements

- R1: Test 1 passes 200 of 200 times on Windows and Linux. It still fails if the engine reports another code, no
  endpoint name, or success.
- R2: First way, preferred: the fake endpoint closes at a fixed point, so that only one of the two texts is
  possible, and one test exists for each text. Second way, if this is not possible on Windows: accept exactly
  these two texts there. Linux keeps its exact text.
- R3: All tests of `interference.rs` pass in a folder with a space in its name.

## Edge cases and errors

- The second way of R2 is a test change: `Test-Change: TC-168-1`, recorded in all five places of
  WORKFLOW.md, with the 40 repeats as evidence.

## Affected areas

- `crates/lohuwika-cli/tests/cosim.rs`, `tests/interference.rs`, `docs/TEST_CHANGES.md`.

## Out of scope

- Texts and codes of the engine.

## Decisions and assumptions

- 2026-12-17: checked: `.include "<path with space>"` is read correctly. Quotes in the helper are enough.
- 2026-12-17, Henry: every system takes exactly the send text or the receive text of the
  same last words (decision `2026-12-17-168-linux-lost-connection-text`, option A).
