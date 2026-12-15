# 146 - Co-simulation events file: report write errors, `dead_ps` as documented

- Status: in-progress
- Difficulty: easy (error path, one field)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#143
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/146-cosim-events-file-errors
- Merge into: dev
- Needs: none
- Related: 057, 143
- Decision: none
- Version impact: Z

## Goal

`docs/api/cosim.md`: E1027 `cannot write events file <file>: <reason>`. Only
opening the file is checked; write errors are dropped. Seen 2026-12-15 on
`8c6a38c`: `--events /dev/full` ends with exit 0 and an empty standard error,
the events are lost.

Second difference: the document says `dead_ps` only when not 0. The engine
writes it when `pin_n` is set: `"dead_ps":0` with `pin_n`, no `dead_ps` (value
10000000 sent) without `pin_n`.

## Requirements

- R1: A failed write or flush of the events file gives exit 1 and `lohuwika: error E1027: cannot write events file <file>: <reason>`, once.
- R2: `dead_ps` is in the `pwm` value exactly when it is not 0.
- R3: No `--events` or no write error: output unchanged, except R2.

## Edge cases and errors

- Co-simulation fails too (example E1023): that error is reported, the write error after it as a second line.
- Write error: every endpoint still gets `bye`.

## Affected areas

- `crates/lohuwika-cli/src/cosim_cmd.rs`, `crates/lohuwika-cosim/src/run.rs` (`flush_log`, `apply_output`).
- `docs/api/cosim.md`.

## Out of scope

- Other fields of the events file.
- Write errors of the CSV (`lib.rs`).

## Decisions and assumptions

- 2026-12-15: no CSV on this E1027, as the document says for E1027 (assumed).
