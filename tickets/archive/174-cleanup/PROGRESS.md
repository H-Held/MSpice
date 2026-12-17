# 174 - Progress

- Base commit: `5778d1b` (`dev` at lock time).
- 2026-12-17: review done by a second agent (read only). Findings with file, kind and
  result: [review report](../../../docs/reviews/2026-12-17-174-cleanup.md).
- Bugs: 175 (created on `dev` before this branch), 176 (this branch).
- Fixed F1 to F6, kept K1 to K11 with reason. 162 rewrites `stream.rs`, `csv.rs`,
  `lib.rs`, `timing.rs`, `transient.rs` and the suite50 tool: findings there are kept.
- Skipped (locked by 168): `crates/lohuwika-cli/tests/cosim.rs`, `tests/interference.rs`,
  `crates/lohuwika-cosim/tests/support/fake.rs`, `docs/TEST_CHANGES.md`.
