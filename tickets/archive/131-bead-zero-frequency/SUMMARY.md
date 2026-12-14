# 131 - Summary

## Result

- libcheck: `z_vs_frequency` x must be positive (R1). E0033 at the frequency:
  "entry 1 of `z_vs_frequency` in [inductor]: x must be positive and y must
  be positive, found [0, 5]". `l_vs_current`, `z_vs_current` unchanged
  (0 A allowed).
- R2: new engine test `every_valid_library_bead_builds`: every library part
  with `z_vs_frequency` and no validator error builds a `FerriteBead`.
- `library/SPEC.md`: inductor table rule and `z_vs_frequency` row.

## Tests

- New fixture `library/tests/invalid/E0033_bead_zero_frequency.{toml,expected}`
  (exact code, message, line 34).
- New `bead_at_zero_hertz_fails_validator_and_engine` (`lohuwika-core`,
  `tests/inductor_types.rs`).
- `cargo test --release -p lohuwika-core --test inductor_types`: 15 passed;
  `-p lohuwika-libformat -p lohuwika-libcheck`: all passed;
  `lohuwika-libcheck check --deny-warnings library/`: 35 files, 0 errors.
- Full run after merging `dev` (f42062f):
  `cargo test --workspace --release --locked --no-fail-fast`: 1184 passed,
  0 failed, 8 ignored.
- `cargo fmt --all --check` ok; clippy 1.100 (Docker) `-D warnings`: 0.

## Decisions

- 2026-12-11: existing code E0033 (range) instead of a new inductor code:
  same rule family as the other table checks, no new code to reserve, no code
  count change in the code-table tests.

## Test changes

- none.

## Version impact

- Z.
