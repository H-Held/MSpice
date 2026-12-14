# 059 - Summary

- Result: done. `examples/rc-lowpass`, `buck-12v-to-5v`, `led-pwm`,
  `opamp-inverting`: `circuit.cir` with `.meas`/`.check`, `README.md` with
  command and expected values; `examples/README.md` overview; test file
  `crates/lohuwika-cli/tests/examples.rs` with `examples_run` (C1 to C9).
- Merged into: `dev`
- Version impact: Z
- Base commit: `953b3bc`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`f67a6e9`), replaced by this summary.

## Decisions and assumptions

- 2026-12-11: plain SPICE elements only: the engine does not instantiate
  `library/parts` yet (LoHuWiKa#010). LED = diode model, op-amp = ideal `E`
  source, MOSFET level 1, switch `S`; each README says so (R4 edge case).
- 2026-12-11: buck: diode `cjo=100p` needed; without it Newton fails at the
  first turn-off (`t=4.495e-06 s`). A snubber, `roff=10k` or switch
  hysteresis did not help. `.tran 6m`, window 5.5 to 6 ms: the LC filter
  rings for about 4 ms (ripple 45 mV at 2.5 ms, 9 mV from 4.5 ms).
- 2026-12-11: `examples_run` checks every folder of `examples/` for
  `README.md`; folders without `circuit.cir` (`examples/ci`) need only the
  README.
- 2026-12-11: C7 negative test uses a 1 s limit (instead of 10 s) with a
  100 s `.tran`, so the test stays fast; same code path as the 10 s limit.
- 2026-12-11: C8: the existing error for an unknown model is
  `d1: model not defined` (names the element, not the model); the test
  asserts that text.

## Rejected approaches

- Buck with RC snubber, `roff=10k` or switch hysteresis `vh`: Newton still
  fails at the first turn-off.
- Buck window 2.5 to 3 ms: still ringing (ripple 45 mV, average 4.926 V).

## Tests

| Command | Result |
|---|---|
| `lohuwika run examples/<x>/circuit.cir`, release, this machine | exit 0 each; rc 13 ms, buck 843 ms, led 17 ms, opamp 9 ms |
| `cargo test --workspace --release --locked --no-fail-fast` | 915 passed, 0 failed, 4 ignored (base 906; 9 new) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |

Simulated values against expected values (C2): see the README tables; all
within the stated check limits. Not verified locally: Windows run times (CI).

## Test changes

None. New file `lohuwika-cli/tests/examples.rs`.

## Open points

- Replace the plain SPICE models by `library/parts` once LoHuWiKa#010 is on
  `dev`.
