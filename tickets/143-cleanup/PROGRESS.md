# 143 - Progress

- Base commit: `8c6a38c` (= `dev` at lock time)

## State

Review done. 5 bugs demonstrated and written as tickets 144 to 148. Refactor next.

## Next step

Refactor F1 to F17, one commit per area, outputs compared with the base binary.

## Findings

Core = `lohuwika-core/src/sim/circuit`, cosim = `lohuwika-cosim/src`.

| # | File | Kind | Plan |
|---|---|---|---|
| B1 | cosim `run.rs` | bug | 144: run does not end / fails at the stop time |
| B2 | cosim `pins.rs` | bug | 145: PWM dead time at 0 % and 100 % |
| B3 | cosim `run.rs`, `cosim_cmd.rs` | bug | 146: events file errors dropped, `dead_ps` |
| B4 | cosim `session.rs` | bug | 147: endpoint `bye` lost |
| B5 | cosim `run.rs` | bug | 148: stale `adc` value, checkpoint per endpoint |
| F1 | core `stepwise.rs`, `stepwise/pins.rs` | duplication | E0353 and E0354 checks shared |
| F2 | core `transient.rs` `advance` | duplication | breakpoint tolerance once per step |
| F3 | core `transient.rs` `advance` | duplication | message with t, dt once |
| F4 | core `transient.rs` `add_stop` | other | drop piece ends already passed |
| F5 | cosim `run.rs` | dead code | `let _ = pi`, `Result` of `start_levels`, `stops_event` fn |
| F6 | cosim `run.rs` | duplication | `sim_error`, `samples()`, input list per endpoint, last level |
| F7 | cosim `run.rs` | other | clones per sample and per window |
| F8 | cosim `run.rs` `window_step` | unclear structure | rollback and event log as own functions |
| F9 | cosim `session.rs` | duplication | `bye`, E1029, `agreed()` |
| F10 | cosim `protocol.rs` `decode_hello` | duplication | missing field text |
| F11 | cosim `value.rs`, `config.rs` | other | `BAD` literal, constant between the key lists |
| F12 | `lohuwika-cli/src/cosim_cmd.rs` | duplication | E1013 mapping |
| F13 | `lohuwika-cli/src/pdf_report/mod.rs`, `route_cmd.rs` | duplication | comma list (134 F9) |
| F14 | `lohuwika-cli/src/pdf_report/project.rs` | other | blank line, module doc |
| F15 | `lohuwika-core/tests/core_version.rs`, `lohuwika-cli/tests/protocol_endpoint_error.rs`, `tests/cosim.rs` | other | outdated comments |
| F16 | `lohuwika-cosim/tests/support/fake.rs` | dead code | double `set_nonblocking` |
| F17 | `lohuwika-cli/tests/fixed_step_small_currents.rs`, `measure.rs` | duplication | table row parser (134 F12) |

## Decisions

- 2026-12-15: no edit of files of 010 and 058.

## Test changes

None.
