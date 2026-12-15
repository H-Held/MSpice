# 058 - Progress

Updated: 2026-12-15 20:30 UTC

## State

Circuit, pin map, tests written. Real run waits for a QEMU build of the
renamed emu `dev` (`ec93942`); older builds have the old hook names.

## Next step

Real run, `expected.json`, README, changelog.

## Decisions and assumptions

- 2026-12-15: button step at 48 ms, not 5 ms: firmware starts at 43 ms.
