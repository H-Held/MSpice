# 124 - Ctrl+C: one handler per process for `report --watch` and `route`

- Status: done
- Difficulty: easy
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: none
- Base: dev
- Branch: ticket/124-ctrl-c-one-handler
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: Z

## Goal

Both `lohuwika report --watch` (LoHuWiKa#096, `pdf_report/mod.rs` `watch`) and
`lohuwika route` (LoHuWiKa#107, `route_cmd.rs` `install_ctrl_c`) call
`ctrlc::set_handler`. `ctrlc` accepts one handler per process: a second call
returns `MultipleHandlers` and the first handler stays. The binary runs one
command per process, so it is fine. A caller of `lohuwika_cli::run` that runs
two commands in one process is not:

- `report --watch` twice: Ctrl+C sets the flag of the first watch; the second
  never stops.
- `route`, then `report --watch`: Ctrl+C sets `lohuwika_route::STOP`; the watch
  never stops.
- `report --watch`, then `route`: Ctrl+C neither stops nor saves the route.
- `STOP` is never reset: after one interrupted `route`, the next `route` in
  the same process stops at once with exit 130.

Found by cleanup 116 (comment in `watch` said the opposite; corrected there).

## Requirements

- R1: One Ctrl+C handler for the whole CLI, installed once; it sets one
  process flag.
- R2: Each command that reacts to Ctrl+C resets the flag at its start and
  passes it on (`route`: `run(.., stop)`; `watch`: polls it).
- R3: Binary behaviour unchanged: `report --watch` ends with exit 0, `route`
  saves the state and exits 130.

## Edge cases and errors

- Positive: in-process test: `route` interrupted (flag set), then a second
  `route` routes normally.
- Negative: in-process `report --watch` after `route`: setting the flag ends
  the watch (exit 0) within 2 s.

## Affected areas

- `crates/lohuwika-cli/src/pdf_report/mod.rs` (`watch`), `crates/lohuwika-cli/src/route_cmd.rs`, a new small module in `lohuwika-cli`.

## Out of scope

- Other behaviour of `lohuwika-cli` in process (library callers, tests).

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.
