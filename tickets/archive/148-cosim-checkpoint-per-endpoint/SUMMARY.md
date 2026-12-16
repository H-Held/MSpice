# 148 - Summary

- Result: done. R1 to R4 met, eval C1 to C5 pass.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `592102e`, `tickets/148-cosim-checkpoint-per-endpoint/PROGRESS.md` (design)

## Cause

1. As in the ticket: checkpoints only with an `in` pin in the run and when all
   endpoints offer `checkpoint`.
2. After an early stop only inputs were compared with the final engine run,
   `sample` answers never.
3. The second try of a window ran without checkpoints.

## Fix

- `run.rs` `window_step`: checkpoint per endpoint. After an early stop every
  endpoint with checkpoint gets exactly what the kept engine run gives, else
  `restore` and again, until no endpoint stops earlier.
- New notice for `sample` answers without checkpoint, once per pin.
- `docs/api/cosim.md`: window steps 3 to 5, both notices, limits.

## Decisions

- 2026-12-15: `sample` answers compared for equality, no tolerance. Why: else
  the answer depends on the order in the file.
- 2026-12-15: grants stay in file order. Why: C3 wants the notice.
- 2026-12-15: after 16 tries `t_e` goes halfway to the start of the window.
  Why: an endpoint that does not repeat itself must not hang the run.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `592102e` (`dev` `f53ca5a` merged), run 1 | 1485 passed, 2 failed, 13 ignored |
| same, run 2 | 1487 passed, 0 failed, 13 ignored |
| `lohuwika-cli --test cosim` | 48 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux, before the last merge of `dev` | pass |
| `cargo fmt --all --check` | pass |

Run 1: `esp32_demo` `c02` and `c04`, both E1022. Not from 148: two parallel tests
got the same port. Forced on `dev` without 148: same two errors. 120 repeats of
`esp32_demo` each with and without 148: 0 failed. Ticket
[153](../../153-test-closed-port-reused/rd.md).

Base `dev` without 148: 9 of the 11 new tests fail. C4: CSV, standard error,
events and messages byte-identical to that base.

## Test changes

None. 11 new tests. `fake.rs`: new options, all off by default.

## Not verified, open points

- Real lohuwika-emu: it does not offer `checkpoint` yet. Ignored tests not run.
- Speed not measured: an endpoint with only `adc` pins now gets one
  `checkpoint` per window.
