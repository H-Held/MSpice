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
- 2026-12-17: C11 (Linux): `filt_l2`, `osc_l1` without tmax against `reltol=1e-6`, tmax/10.
  Signal (worst node nRMS) levels 1, 2: 1.08 %, 2.26 % and 0.30 %, 0.42 %. Frequency (time
  scale that fits best, worst of 12 nodes): 3.1e-5, 7.3e-5 and 6.3e-5, 9.2e-5. Zero crossings
  and FFT peaks were too coarse for the driven LC ring (normal mode already 5e-3, 2e-4).
- 2026-12-17: C12: test build with the guard off: `filt_l2` level 1 signal 1.79 % (limit
  1.5 %), level 2 2.90 %; `osc_l1` level 2 frequency 1.9e-4 (limit 1e-4). Limits missed.
- 2026-12-17: C16: `smps_s2` level 3: Newton failure, result at level 2 (notice);
  `v(out)` within 0.2 mV of normal mode (11 V). C13/C14 in `tests/fast_mode.rs`.
- 2026-12-17: C15 (Linux, other work on 2 of 12 cores, base and branch alternating): long
  class against normal mode of `dev` `45c4e32`: level 2 geometric mean 2.61 (min 1.13,
  `filt_l1`), level 1 2.33, level 3 3.03; none slower.
- 2026-12-17: full test 1610 passed, 1 failed (`usage_errors_and_help`: `--fast` as example of
  an unknown option) -> TC-164-3. Clippy Rust 1.100 Linux, Windows clean. CI green.
