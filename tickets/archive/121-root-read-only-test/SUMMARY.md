# 121 - Summary

## Result

- `c14_read_only_folder_is_e1333` (`lohuwika-cli`, `tests/mech_cli.rs`) writes
  a probe file after making the folder read-only. Writable (root): prints
  `skipped: folder writable (root?)` and passes (R1). Normal user: E1333
  checked as before (R2).
- Search for `set_readonly`, `from_mode(0o555)`, `0o444`: the two tests in
  `lohuwika-trace/tests/trace_log.rs` already probed and skipped silently; they
  now print the same skip line.

## Tests

- Normal user: `mech_cli` c14 tests and `trace_log` pass (C3).
- Docker `rust:1.100` as root: both c14 tests pass, skip line printed by
  `c14_read_only_folder_is_e1333` and the two trace tests (C1).
- Local experiment, product code ignores the image write error: the test
  fails with `left: 0` (C2), code restored.
- Full workspace tests, `cargo fmt --check`, Docker clippy: pass.

## Test changes

- TC-121-1: conditional skip in `c14_read_only_folder_is_e1333`.
- TC-121-2: printed skip line in the two `trace_log` read-only tests.

## Decisions

- 2026-12-11: no follow-up ticket to remove the skip (WORKFLOW asks for one
  per skip). The skip only triggers when the OS ignores permission bits
  (root); the ticket requires it, and `c14_image_that_cannot_be_written_is_e1333_and_no_json`
  covers E1333 for root. Same as studio#023.
- 2026-12-11: skip line `skipped: folder writable (root?)` as in the ticket
  (studio uses `file` because it probes files).
