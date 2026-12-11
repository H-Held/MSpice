# 059 - Progress

Updated: 2026-12-11 09:00 UTC

## State

Four examples, `examples/README.md`, test `examples.rs` (C1 to C9) done. 054 is on `dev`: R5 applies.

## Next step

Full test run, clippy, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-11: plain SPICE elements only: the engine does not instantiate
  `library/parts` yet (MSpice#010). LED = diode model, op-amp = ideal `E`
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

## Tests

| Command | Result (summary line) |
|---|---|
| `mspice run examples/<x>/circuit.cir`, release, this machine | exit 0; rc 13 ms, buck 843 ms, led 17 ms, opamp 9 ms |
| `cargo test --release --locked -p mspice-cli --test examples` | 9 passed |

## Test changes

None.

## Open problems

None.
