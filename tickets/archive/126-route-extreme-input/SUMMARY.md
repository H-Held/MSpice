# 126 - Summary

- Result: done. R1 to R3 fixed; route results of `small`, `dense`, `four`
  byte-identical to `dev` (`--threads 1`, board and log).
- Merged into: `dev` (by the main session)
- Version impact: Z

## Changes

- `grid.rs`: `Grid::count` (cells x layers in `u128`, `None` above it);
  `Grid::new` uses the same `f64` dimensions. `lib.rs` checks the count
  before the grid exists: E1369 within milliseconds for `--grid 1e-300` and
  `1e-12`.
- `model.rs`: `build` returns `Result<Problem, String>`; blind or buried via
  with layer mask 0 is `Err`; `board_error` makes E1360 (`lib.rs`,
  `check::check_board`).
- `router.rs`: `join` failure goes on with `resume_unwind`; test hook
  `PANIC_WORKER`.
- `docs/api/route.md`: E1360 and E1369 texts.

## Tests

- `grid::tests::cell_count_without_overflow` (unit).
- `route.rs`: `extreme_grid_is_too_many_cells_at_once` (1e-300, 1e-12, < 1 s),
  `via_without_copper_layers_is_a_board_error` (route and `check_board`,
  exact text; positive: same via on F.Cu/B.Cu reads).
- `worker_panic.rs` (own binary, process-wide hook): run panics with the
  hook message, no board written; without hook exit 0.

- Full run (`cargo test --workspace --release --locked --no-fail-fast`,
  Linux, after merging `origin/dev`): 1180 passed, 0 failed, 8 ignored.
  `cargo fmt --all --check` ok; clippy Rust 1.100 (Docker) `-D warnings` ok.
  Not verified: Windows and macOS (CI).

## Decisions

- Via with no copper layer: input error E1360, not skip with notice. Reason:
  its drill stays a hole through the board; skipping the copper but keeping
  the hole would route tracks through it. E1360 is the code of the other
  board errors.
- Count above `u128`: same E1369 sentence with `more than <u128::MAX>`.
  Reason: `f64` gives `inf`, a saturated number would be wrong; docs updated.
- Worker panic: re-raised (`resume_unwind`), no new error code. Reason: an
  internal bug, not an input error; E1360 to E1369 are taken or reserved.
  The binary ends with Rust's panic exit 101 and the panic message; library
  callers get the panic. No state is saved after the panic.
- `model::build` changed signature (crate-internal API, only callers
  `lib.rs`, `check.rs`; no other repository uses `lohuwika-route`).
