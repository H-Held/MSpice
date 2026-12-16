# 154 - Summary

- Result: done. R1 to R4 met, eval C1 to C6 pass.
- Merged into: `dev`
- Version impact: Z

## Cause

1. Without `checkpoint`: a late byte went out from an engine run that a later edge of
   the frame could still take back. The endpoint kept 255, 193 and 65.
2. With `checkpoint` the engine was right: wrong bytes were taken back by `restore`. The
   scripted endpoint of the tests counted them as kept (input exactly at the checkpoint
   time). Only the notices were wrong.
3. Notices were written at once, also from discarded runs.

## Fix

- `run.rs`: without `checkpoint`, a late byte waits until the run with its whole
  frame is kept (next window). One byte per frame, found by its start time.
- Frame in the last window: the grant ends 1 ps earlier, so one window is left for the
  byte (`advance` to `t_acc` is not allowed, 9.3).
- `dropped` and `late` notices come only from the kept run. Late UART byte: `an output
  event came inside its UART frame`, where that is the reason.
- New notice: `UART byte sent before an output event changed its frame ... (no
  checkpoint)`. No protocol change.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `78949b6` | 1494 passed, 0 failed, 13 ignored |
| `lohuwika-cli --test cosim --include-ignored`, real lohuwika-emu `scripted` (build of 057), without ESP32-S3 | 56 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check` | pass |

After `78949b6` only a type alias in a test changed. Old code: 6 of the 7 new tests fail (C5
passes, as it must). C5: messages, CSV, events and standard error identical to the old
code in 7 of 8 runs. The 8th: reader without `checkpoint`, first in the file, that has run
ahead of the sender: byte right in both, now at 133.2 us instead of 50.1 us.

## Test changes

- `fake.rs`: `restore` takes back every input after the checkpoint, also one exactly at its
  time. Wrong before (DRAFT section 7). No existing test changed its result.
- 7 new tests.

## Not verified, open points

- Without `checkpoint`, an edge that changes a running `uart` message: the endpoint keeps
  the first value, with the new notice. Not solvable without `checkpoint`.
- Real firmware that sends and reads bit by bit: not run.
