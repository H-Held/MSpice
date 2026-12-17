# 164 - Progress

- Base commit: `63c26d1` (`dev` `45c4e32` with the lock).
- 2026-12-17: reference branch (`e66b5e1`) merged without conflicts. Its trial switches
  `LOHUWIKA_RING` and `LOHUWIKA_GATE` are gone: the level sets the points per period, the
  guard needs 2 periods (`RING_PERIODS`) and runs only in fast mode.
- 2026-12-17: `e51677c`: `Settings::fast`, `set_fast`, `fast_level`, `FAST_LEVELS`;
  `table::run` repeats a Newton failure at the next finer level, then in normal mode; the
  general solver always runs in normal mode. Import: `.options fast`, `--max-step`, given
  `reltol`/`abstol`/`tmax` win. CLI: `--fast[=n]`, `--max-step`, notices, report 1.3,
  JUnit properties, PDF source kind. Docs: `docs/api/fast-mode.md`, report.md, schema.
- Assumption: every level sets `abstol = 1e-6` (the value of the measurements in rd.md);
  normal mode keeps `1e-8`.
- Test changes: TC-164-1 (report version `1.2` becomes `1.3`), TC-164-2 (`ImportOptions`
  and `Report` literals with the new fields), TC-164-3 (unknown-option example `--faster`).
- 2026-12-17: C2: suite50 `same` against `dev` `45c4e32`: 50 of 50 equal.
