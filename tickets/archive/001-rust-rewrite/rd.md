# 001 - Rust rewrite R0 to R4

- Status: done
- Difficulty: expert (numerics, byte-identical output, speed limit)
- Task: RST-01, RST-02, RST-03, RST-04
- Requested by: Henry
- Locked by: none
- Base: rust
- Branch: ticket/001-rust-rewrite
- Merge into: rust
- Needs: none
- Related: LoHuWiKa#002
- Decision: decisions/closed/2026-12-01-001-golden-linux.md
- Version impact: X

## Goal

Replace the C++ engine and validator with Rust. Same results, not slower.

A teammate already works on this. Only that teammate sets the lock: status
`in-progress`, then work continues. Existing branch differs from `Branch`: the
teammate updates the field when setting the lock. Work is not split into other
tickets by anyone else.

## Requirements

Binding text: [RUST_MIGRATION.md](../../../docs/RUST_MIGRATION.md), "Phases and
acceptance".

- R1: Phase R0 accepted (RST-01).
- R2: Phase R1 accepted (RST-02): text and JSON output byte-identical, all 58
  codes have a negative test.
- R3: Phase R2 accepted (RST-03): golden data with generating command.
- R4: Phase R3 accepted (RST-04): all C++ tests ported, waveforms within 1e-9
  relative or the tolerance of the original test, median benchmark time not
  worse than C++.
- R5: Phase R4 accepted (RST-04): C++ engine and C++ libcheck removed, docs, CI
  and `THIRD_PARTY.md` updated.

## Edge cases and errors

- Invalid input: same codes and messages as C++, no panic.
- A phase misses its acceptance: it stays open and is documented. C++ stays the
  reference.

## Affected areas

- `Cargo.toml`, `crates/`, `engine/`, `engine-golden/`, `library/tools/`, CI,
  docs.

## Out of scope

- New features. Licence files. Wider licence permissions in `deny.toml`.
- RST-05: normal work on `dev` after LoHuWiKa#002.

## Decisions and assumptions

- 2026-12-02: Henry overrides the claim of the teammate and accepts 001
  himself. Linux golden test still red (4 cases): accepted exception, fixed by
  option C ([decision](../../../decisions/closed/2026-12-01-001-golden-linux.md)).
- 2026-11-29: one ticket for R0 to R4, because one teammate already works on it.
- 2026-12-01: the code is on `rust`, `dev` and `main` (`49d1984`). Acceptance is
  open. CI on Linux is red. On Henry's order, his AI looked for the cause
  without a lock and fixed the CLI test on local `dev` (`218f4d0`, TC-001-1).
  There is no ticket branch, so this entry replaces `PROGRESS.md`. Copy it to
  `SUMMARY.md`. Evidence: [engine-golden](../../../engine-golden/README.md#platform).
- 2026-11-29: `X`, because engine and tools are completely new. Before 1.0 Henry
  decides the actual version number.
- 2026-11-29: protected files may change here, see
  [WORKFLOW.md](../../../docs/WORKFLOW.md#protected-files). Henry's AI shows him
  these changes before LoHuWiKa#002.
