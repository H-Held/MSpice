# 004 - Progress

Updated: 2026-12-07 UTC

## State

`docs/protocol/DRAFT.md` written, linked from `docs/protocol/README.md`,
CHANGELOG entry (Z). All eval checks C1 to C12 pass. Ready to merge.

## Next step

Merge: `SUMMARY.md`, archive, board, merge into `dev`.

## Decisions and assumptions

- 2026-12-07: protocol version of the draft = `0`. Matches emu#003 R1 ("0 for
  both" while no number is fixed). First final version = `1`.
- 2026-12-07: time unit 1 ps, `uint`, at most 2^63 - 1 (about 106 days). fs
  would end after about 5 h with 64 bits. Endpoint states `resolution_ps`.
- 2026-12-07: horizon closed at both ends, `[t_acc, until]`. No special case
  for time 0. Events at `t_acc` allowed after an early stop.
- 2026-12-07: inputs (`edge`, `uart` from engine) are sent in state `idle`
  before `advance`, speculative; endpoint discards those after an early stop.
  Reason: engine computes ahead anyway, no extra round trip per input.
- 2026-12-07: `pwm` in integer ps (`period_ps`, `high_ps`, `dead_ps`), not
  frequency and duty in float. Reason: exact on every platform.
- 2026-12-07: every protocol error ends the connection with `bye` (code,
  text). Reason: simple, no hang, no resync after a bad frame.
- 2026-12-07: protocol codes `P0001` to `P0013`, own range. The 6 errors of R5
  are `P0001` to `P0006`. Extra codes for rules the draft needs: horizon end,
  state, capability, value, checkpoint, target, second client.
- 2026-12-07: `P0013` text `only one client at a time`, same as the emu#004
  assumption.
- 2026-12-07: unknown fields are an error (strict). Listed as open point.
- 2026-12-07: max frame 1 048 576 bytes payload; length header 4 bytes
  big-endian. `T_HELLO` 5000 ms, `T_FRAME` 1000 ms, `T_REPLY` from engine
  `hello` (default 10 000 ms), `T_BYE` 1000 ms.
- 2026-12-07: `docs/TASKS.md` unchanged. SIL-00 stays `open` (ticket out of
  scope).

## Ideas

- Conformance suite can reuse the invalid examples of DRAFT section 10.1 as
  test vectors.

## Rejected approaches

- Encoding negotiation in the handshake: the reader must know the framing
  before the first frame. Set outside the protocol instead.
- Separate `error` message: R4 fixes 13 messages. `bye` carries code and text.
- `sample` as early-stop event: needs one round trip per ADC read. `sample`
  blocks the endpoint instead; the engine has the value already.

## Tests

| Command | Result (summary line) |
|---|---|
| C7: `python3 -I check_messages.py docs/protocol/DRAFT.md` (temporary script) | `13 messages, 0 errors`, exit 0 |
| C8: same on a copy without `level` in the `edge` example | `FAIL message 'edge': missing required field 'level'`, exit 1 |
| C11: `python3 -I check_links.py docs/protocol` (temporary script) | `0 problems`, exit 0 |
| C12: same on a docs copy with link `READ_ME.md` | `FAIL DRAFT.md: broken link 'READ_ME.md'`, exit 1 |
| `cargo test --workspace --release --locked --no-fail-fast -- --skip speed_medium --skip speed_slow` (Linux) | 621 passed, 1 failed, 4 ignored. Failed: `all_golden_cases_match_cpp_engine`, `4 golden cases differ` (known Linux issue, decision 2026-12-01-001) |

## Test changes

None.

## Open problems

- None for this ticket. Open protocol points: DRAFT section 12.
