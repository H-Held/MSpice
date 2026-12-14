# 129 - Summary

## Result

- `telegraph(...)`: at most 1000000 toggles up to the `.tran` stop time (R1).
  More: `E1341: <ref>: telegraph: more than 1000000 toggles up to the .tran
  stop time (expected about <n>); use longer ton and toff or a shorter .tran`.
- Toggle times come from one iterator (`telegraph_toggles`); it is counted
  first (no allocation, at most 1000001 steps), then the trace is built.
  Same random sequence: output of a 10 ms telegraph run byte-identical to
  `dev` (CSV compared with `cmp`, 2026-12-11).
- `docs/parts/interference.md`: limit and message.

## Tests

- New (`lohuwika-cli`, `tests/interference.rs`):
  `telegraph_with_1000_toggles_runs` (about 990 toggles, same seed same
  waveform), `telegraph_above_the_toggle_limit_is_e1341` (`ton=1n toff=1n`,
  `.tran 1n 1`: exact text, under 1 s).
- `cargo test --release -p lohuwika-cli --test interference telegraph`: 2 passed.
- Full run after merging `dev` (8a1721a):
  `cargo test --workspace --release --locked --no-fail-fast`: 1182 passed,
  1 failed, 8 ignored. The failure is `examples_run`
  (`buck-12v-to-5v: run took longer than 10 s`), also on rerun, at load
  average 73 to 80 on the shared machine. Not this change: the example has
  no `telegraph`; CPU time of the run is the same with this branch and with
  the 130/131 branches (1.31 s, 1.33 s, 1.34 s user; wall 9 to 24 s from
  waiting for a CPU). To confirm in CI.
- `cargo fmt --all --check` ok; clippy 1.100 (Docker) `-D warnings`: 0.

## Decisions

- 2026-12-11: limit 1e6 toggles (2e6 points, about 32 MB): far above
  realistic random loads (20 ms mean over 1 s: about 50), below memory trouble.
- 2026-12-11: `<n>` in the message is `stop / ((ton + toff) / 2 + edge)`
  (mean toggle count), at least limit + 1; the exact count is not known
  without generating it.
- 2026-12-11: count first, then build (two passes) instead of aborting while
  building: no large allocation at all on error; the cost of the second pass
  is small next to the run.

## Test changes

- none.

## Version impact

- Z.
