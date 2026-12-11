# 131 - Summary

## Result

- libcheck: `z_vs_frequency` x must be positive (R1). E0033 at the frequency,
  `entry <n> of `z_vs_frequency` in [inductor]: x must be positive and y must
  be positive, found [0, 5]`. `l_vs_current`, `z_vs_current` unchanged
  (0 A allowed).
- R2: new engine test `every_valid_library_bead_builds`: every library part
  with `z_vs_frequency` and no validator error builds a `FerriteBead`.
- `library/SPEC.md`: inductor table rule and `z_vs_frequency` row.

## Tests

- New fixture `library/tests/invalid/E0033_bead_zero_frequency.{toml,expected}`
  (exact code, message, line 34).
- New `bead_at_zero_hertz_fails_validator_and_engine` (`mspice-core`,
  `tests/inductor_types.rs`).
- `cargo test --release -p mspice-core --test inductor_types`: 15 passed;
  `-p mspice-libformat -p mspice-libcheck`: all passed;
  `mspice-libcheck check --deny-warnings library/`: 35 files, 0 errors.
- Full run: see below.

## Decisions

- 2026-12-11: existing code E0033 (range) instead of a new inductor code:
  same rule family as the other table checks, no new code to reserve, no code
  count change in the code-table tests.

## Test changes

- none.

## Version impact

- Z.
