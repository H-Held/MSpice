# 095 - Review of 061 and 073: E1040 text, licence page

- Status: in-progress
- Difficulty: easy (texts, two test assertions)
- Task: none
- Requested by: Henry (mail 2026-12-11, review of 061 b) and 073 d))
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/095-review-061-073
- Merge into: dev
- Needs: none
- Related: 061, 073
- Decision: none
- Version impact: Z

## Goal

Two corrections from Henry's review. E1040 calls the reported number "last
residual", but it is the largest scaled Newton update `|dx|`, not the KCL
error f(x). The licence page of the website names the eda licence too
loosely, gives the Commons Clause only partly, and its heading says "not for
resale" for all parts.

## Requirements

- R1: E1040 text: `operating point did not converge (largest update <r> at
  node <n>)`. Same number and node as before; CLI, docs and test use the new
  text.
- R2: Licence page, mspice-eda row: `GPL-3.0-or-later` (as KiCad's
  `LICENSE.README`).
- R3: Licence page, Commons Clause sentence: "The Commons Clause forbids
  selling MSpice and MSpice Studio, or a product or service, for a fee or
  other consideration (including hosting, consulting or support), whose
  value derives entirely or substantially from them."
- R4: Heading text: "Simulator and Studio: free to use, not for resale". The
  same scope in the footer of all pages and in the page description, so no
  page says it for all parts (assumed: Henry named the heading; the footer
  says the same thing).

## Edge cases and errors

- No other error code or text changes.

## Affected areas

- `crates/mspice-cli/src/op_cmd.rs`, `crates/mspice-cli/tests/op.rs`,
  `docs/api/operating-point.md`.
- `site/*.html`, `crates/mspice-cli/tests/site.rs`.
- `CHANGELOG.md`.

## Out of scope

- Real KCL residual in E1040 (Henry: rename or real residual; rename chosen,
  no engine change).
- Lighthouse (Henry runs it), Pages switch-on, social images.

## Decisions and assumptions

- 2026-12-11: rename instead of computing f(x): the engine does not keep
  f(x) on the failure path; the number stays what was confirmed in 061.
