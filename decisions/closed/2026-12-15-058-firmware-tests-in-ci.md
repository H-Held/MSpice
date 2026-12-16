# 058: run the firmware tests of `examples/esp32-demo` in CI?

- Ticket: 058 (merged)
- Asked: 2026-12-15, DennisPockrandt
- Status: closed

## Question

The eval of 058 wants the example to pass in a CI job `emulators`. That job
exists only in lohuwika-emu. Where should the 3 firmware tests run?
`.github/` is protected in both repositories.

## Options

| Option | Consequences |
|---|---|
| A: lohuwika-emu job `emulators` also checks out `lohuwika` `dev` and runs `cargo test --release --locked -p lohuwika-cli --test esp32_demo -- --ignored` | QEMU and firmware are already there; extra time is one build of `lohuwika`. A change in LoHuWiKa is seen at the next emu run only |
| B: own job in LoHuWiKa (tags, manual, changes in `crates/lohuwika-cosim/**` and `examples/esp32-demo/**`) | Seen at once. Second QEMU and ESP-IDF build and cache (cold 40 to 55 min in emu) |
| C: by hand | No CI change. A break can stay unseen; the scripted endpoint still checks the circuit in every run |

## Recommendation

A.

## Blocked

Nothing. The tests pass locally on Linux.

## Can continue

Everything.

## Answer

Henry, 2026-12-15 (mail to Dennis): A. Yes to the change in `.github/` of lohuwika-emu.
