# 002 - Rust takeover

- Status: done
- Difficulty: hard (three permanent branches, `main` needs Henry)
- Task: RST-04
- Requested by: Henry
- Locked by: none
- Base: rust
- Branch: ticket/002-rust-takeover
- Merge into: main (through dev)
- Needs: LoHuWiKa#001 (R4 accepted)
- Related: LoHuWiKa#003
- Decision: decisions/closed/2026-12-01-002-early-takeover.md
- Version impact: X

## Goal

`rust` becomes the new `dev` and `main`. Only normal merges.

## Requirements

Steps, in this order:

- R1: The teammate reports R4 as done. Merge `origin/dev` and `origin/main` into
  the ticket branch, then the ticket branch into `rust`. Do not archive the
  ticket yet.
- R2: All tests, golden comparison, `fmt`, `clippy`, `cargo deny` and CI pass on
  exactly this state of `rust`. Henry's AI has shown him all changes to
  protected files.
- R3: Merge `rust` into `dev` with `--no-ff` and push. Then update the
  administrative files on `dev`.
- R4: Henry releases `main` explicitly. Only then merge `dev` into `main` with
  `--no-ff`. Only Henry, or his AI on his explicit order, pushes.
- R5: The code on `rust`, `dev` and `main` is the same. Only administrative
  files (`tickets/`, `decisions/`) on `dev` may differ. No force-push, no
  renaming, no tag.
- R6: Afterwards `rust` takes no new work. `AGENTS.md`, `docs/WORKFLOW.md` and
  `docs/VERSIONING.md` say so (Henry's order for these protected files: this
  ticket). Only Henry may delete `rust`.

## Edge cases and errors

- Check in R2 fails: no merge. Set LoHuWiKa#001 to open again or create a bug
  ticket for `rust`.
- `dev` changes after R2: start again at R1.
- No release by Henry: stop after R3. Status `paused`. Silence is not consent.

## Affected areas

- Branches `rust`, `dev`, `main`. The documents in R6.

## Out of scope

- New features, test changes, tags, deleting branches.

## Decisions and assumptions

- 2026-12-02: Henry accepted the changes to protected files (R2), accepted the
  red Linux golden test (see LoHuWiKa#001), ordered `rust` to be the new `main` and
  `dev` by a merge of `dev` into `rust` (exception from R6 for this one merge),
  and released the push of `dev`, `rust` and `main` (R4). No tag.
- 2026-12-01: on GitHub all three branches already point to `49d1984`. R1 to R4
  did not happen in the planned order. R2 is not fulfilled (Linux is red). The
  documents for R6 are updated on local `dev`. After the push of `dev`, `rust`
  differs from `dev` (R5). Henry accepted this state of `main` on 2026-12-01:
  [decision](../../../decisions/closed/2026-12-01-002-early-takeover.md). C7 and C8
  now apply to the next push to `main`. Review of protected files still open.
- 2026-11-29: normal merges instead of renaming, so history and clones stay
  valid.
- 2026-11-29: the documents for R6 change before the test run in R2, so all
  three branches get the same text (assumed).
- 2026-11-29: archive, board and lock removal follow on `dev` after R4, see
  [WORKFLOW.md](../../../docs/WORKFLOW.md#merge).
