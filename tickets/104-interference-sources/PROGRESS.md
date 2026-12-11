# 104 - Progress

## Done

- Engine: interference source functions `mains`, `eft`, `surge`, `esd`, `rfam`,
  `wifi`, `telegraph` for V and I elements (`mspice-core` `Interference`,
  `mspice-spice` importer), E1340/E1341, notices (level outside standard,
  max step reduced), per-source time-step limit near pulse fronts.
- SPICE subcircuit library `library/spice/interference.lib` (mains source, odd
  loads, EFT, surge CWG with fitted network, ESD, RF CDN, Wi-Fi coupling).

## Open

- Reference tests (R5) as cargo tests, CLI tests for notices and errors.
- Example `examples/emc-immunity/` (R6).
- Docs `docs/parts/interference.md` (R7), link check, CHANGELOG.
- TOML parts and libcheck types.

## Decisions (to SUMMARY.md)

- Engine cannot instantiate TOML library parts yet (MSpice#010 open): the
  runnable parts are SPICE subcircuits in `library/spice/interference.lib`.
