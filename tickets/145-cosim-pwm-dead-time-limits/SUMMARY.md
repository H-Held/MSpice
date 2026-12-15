# 145 - Summary

- Result: done. `pwm` with `dead_ps` > 0 gives constant levels on `pin` and
  `pin_n` at `high_ps` = `period_ps` and `high_ps` = 0, as DRAFT 9.6 says.
- Merged into: `dev` (by the main session)
- Version impact: Z
- Last complete progress: no `PROGRESS.md` was committed; all in this file.

## Cause and fix

`crates/lohuwika-cosim/src/pins.rs` `pwm_segments`:

- 100 %: constant level only with `dead_ps` = 0, else the turn-on delay was
  put into every period although there is no edge. Now always constant.
- 0 %: `pin_n` was constant only with `high_ps + dead_ps` = 0. Now with
  `high_ps` = 0.

`docs/api/cosim.md` said both edges of the pin are delayed. Wrong: only the
turn-on edges of `pin` and `pin_n` are. Text corrected, limits added.

## eval.md checks

| # | Result |
|---|---|
| C1 to C3 | pass: CLI test `pwm_dead_time_limits_are_constant` (also 0 % with `polarity` `low`), unit test `pwm_limits_are_constant_with_dead_time` |
| C4 | pass: unit test `pwm_next_to_the_limits_keeps_the_dead_time` (1, 10, 11, 50, 89, 90, 99 of 100 ps, dead 10 ps) passes before and after the fix; old and new binary identical for `high_ps` 1 and `period_ps` - 1 |
| C5 | pass: CLI test `pwm_dead_time_between_the_limits_and_too_long`, same E1028 text before and after |

Both limit tests failed before the fix. Never active together, and at least
`dead_ps` between turn-off and turn-on: `pwm_pins_are_never_active_together`,
all periods 1 to 12 ps with every valid duty, dead time and polarity.

Base binary `b75dfe9` against branch binary, 288 runs (12 duties, 6 dead times
with one too long, both polarities, with and without `pin_n`): CSV, standard
error, exit code, events file, protocol messages. 270 identical; 18 differ,
exactly the runs at 0 % or 100 % with a valid dead time > 0 that R1, R2 change.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-15 | Constant from `t` on, no dead time at the start of a 100 % or 0 % `pwm` | DRAFT 9.6 "constant"; change between messages is out of scope in rd.md |

## Rejected approaches

- One dead time before the constant level: a repeated 100 % message would
  switch the pin off again, against R1.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on `fb44879` (with `dev` `c62f165`) | 120 test binaries, 1394 passed, 0 failed, 13 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `--target x86_64-pc-windows-gnu` | pass |
| `lohuwika-libcheck check --deny-warnings library/` (before the merge of `dev`) | 35 files, 0 errors, 0 warnings |

New tests fast: unit 0.00 s, CLI 0.31 s (release, median of 3).

## Test changes

None. Only new tests.

## Not verified, open points

- Change from a running `pwm` to 100 % or 0 %: one pin turns off and the other
  on at the same `t`, without dead time. Before the fix the turn-on was
  delayed by chance. Levels never overlap, but the `t_edge` ramps cross.
  Out of scope here; DRAFT does not define it. Needs its own ticket if wanted.
- Windows and macOS test runs (CI); the 13 ignored tests (among them real
  lohuwika-emu); `cargo deny check` (not installed, no dependency change).
