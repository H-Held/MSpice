# 164 - Summary

- Result: done. `lohuwika run --fast[=1|2|3]` and `.options fast=1|2|3`: three levels with
  looser `reltol`/`abstol`, largest step `(tstop - tstart) / 50` without tmax, and the
  oscillation guard of the reference branch (`e66b5e1`, trial switches removed). New option
  `--max-step` in both modes. Normal runs byte-identical to Base.
- Own decisions on top of rd.md:
  - every level sets `abstol = 1e-6` (value of the measurements), normal keeps `1e-8`;
  - Newton failure at a level: the run repeats at the next finer level, then in normal mode,
    then on the general solver (suggestion of the findings); notice names the level;
  - general solver (fallback, `--cosim`, `--power`): normal mode with a notice (rd allows
    "fast mode off with a notice");
  - report 1.3: `mode`, `fast_level_asked`, `fast_level` only in fast mode; JUnit
    `<properties>`; PDF report shows `run, fast <n>` as source kind;
  - other errors at a fast level end with `; try without --fast or a lower level`.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: none, work done in one session.
- Base commit: `63c26d1` (lock on `dev` `45c4e32`).

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: levels 1 to 3 and `--fast` exit 0; `--fast` equals `--fast=2` byte by byte (`rc_l1`, test `c1_...`) |
| C2 | pass: suite50 `same` against `dev` `45c4e32`: 50 of 50 equal; no notice without `--fast` |
| C3 | pass: `--fast=0`, `=4`, `=x`, `=`: exit 2, exact text, no output file |
| C4 | pass: `.options fast=3` equals `--fast=3`; command line wins over `.options fast=1` |
| C5 | pass: `<file>:6: error: .options fast: expected 1, 2 or 3`, exit 1 |
| C6 | pass: notice shows `reltol 1e-5` |
| C7 | pass: `.tran 1u 1m` largest step 20 us; with `--max-step 2u` 2 us; tmax kept, `--max-step` wins in both modes |
| C8 | pass: `0`, `-1u`, `abc`, `inf`, missing value: exit 2, exact text |
| C9 | pass: notice on stderr; JSON with mode and level validates against the schema; JUnit properties |
| C10 | pass: `--help` and `docs/api/fast-mode.md` (table, larger errors, when not to use), test `c10_...` |
| C11 | pass: frequency error levels 1, 2: `filt_l2` 3.1e-5, 7.3e-5; `osc_l1` 6.3e-5, 9.2e-5 (limit 1e-4). Signal: `filt_l2` 1.08 %, 2.26 %; `osc_l1` 0.30 %, 0.42 % (limits 1.5 %, 3 %) |
| C12 | pass: guard off (test build): `filt_l2` level 1 signal 1.79 % > 1.5 %; `osc_l1` level 2 frequency 1.9e-4 > 1e-4 |
| C13 | pass: 10 ns pulse in 10 ms at level 3: peak 4.99999 V against 4.99990 V normal, no spike missing |
| C14 | pass: the same comparison against a result without the pulse reports the spike at 4.321 ms |
| C15 | pass (Linux, level 2 median of 5): geometric mean 2.61, min 1.13 (`filt_l1`), none below 0.95. Level 1: 2.33, level 3: 3.03 (3 runs) |
| C16 | pass: Newton failure at level 3, result at level 2 with notice; `v(out)` within 0.2 mV of normal mode (0.002 %) |
| C17 | pass: exit 2, `lohuwika: error: --fast cannot be used with --fixed-step`, both orders |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, before TC-164-3) | 1610 passed, 1 failed (fixed by TC-164-3), 14 ignored |
| the same after TC-164-3 with `dev` `a7f9753` merged | 1622 passed, 0 failed, 14 ignored; C2 again against that `dev`: 50 of 50 equal |
| `cargo test -p lohuwika-cli --test fast_mode --test cli --test report` after the fix | pass |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `x86_64-pc-windows-gnu` | pass |
| `lohuwika-libcheck check --deny-warnings library/` | 39 files, clean |
| CI (`b6159b4`) | green |

## Test changes

- TC-164-1, TC-164-2, TC-164-3, see [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Not verified

- Speed on Windows; C15 ran while another program used 2 of 12 cores (base and branch
  alternating, so both saw the same load).
- Frequency limits of R8 on other circuits than `filt_l2` and `osc_l1`.
- Studio switch (own ticket in lohuwika-studio, rd "later").
