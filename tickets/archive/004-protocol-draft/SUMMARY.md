# 004 - Summary

- Result: done. Protocol draft, version `0`, in
  [docs/protocol/DRAFT.md](../../../docs/protocol/DRAFT.md), linked from
  `docs/protocol/README.md`. Documentation only. SIL-00 stays open.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `b034214`,
  `tickets/004-protocol-draft/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-07 | Draft = protocol version `0`, first final = `1` | emu#003 R1 already uses `0` for "no number fixed" |
| 2026-12-07 | Time unit 1 ps, `uint` up to 2^63 - 1 (about 106 days); `resolution_ps` per target | fs ends after about 5 h with 64 bits |
| 2026-12-07 | Horizon `[t_acc, until]`, closed at both ends | no special case for time 0 |
| 2026-12-07 | Engine inputs sent in `idle` before `advance`, discarded after an early stop if later than the stop | no round trip per input; engine computes ahead anyway |
| 2026-12-07 | `pwm` in integer ps, not frequency and duty in float | exact on every platform |
| 2026-12-07 | Every protocol error ends the connection with `bye` (code, text) | no hang, no resync after a bad frame |
| 2026-12-07 | Codes `P0001` to `P0013`: R5 errors are `P0001` to `P0006`, 7 more for rules the draft needs | own range, separate from `E....` and `EMU...` |
| 2026-12-07 | Unknown fields are an error | strict draft; alternative in DRAFT section 12 |
| 2026-12-07 | Frame max 1 048 576 bytes, header 4 bytes big-endian; timeouts 5000/1000/10 000 (configurable)/1000 ms | DRAFT section 3 |

## Rejected approaches

- Encoding negotiation in the handshake: the reader needs the framing before
  the first frame. Set outside the protocol.
- Separate `error` message: R4 fixes 13 messages. `bye` carries code and text.
- `sample` as early-stop event: one round trip per ADC read.

## Tests

| Command | Result (summary line) |
|---|---|
| C7 message script (temporary, Python 3 standard library) on `DRAFT.md` | `13 messages, 0 errors` |
| C8 same, copy without `level` in the `edge` example | `FAIL message 'edge': missing required field 'level'`, exit 1 |
| C11 link script on `docs/protocol` | `0 problems` |
| C12 same, copy with broken link | `FAIL DRAFT.md: broken link 'READ_ME.md'`, exit 1 |
| C1 to C6, C9, C10 | checked by reading, all pass |
| `cargo test --workspace --release --locked --no-fail-fast -- --skip speed_medium --skip speed_slow` (Linux, 2026-12-07) | 621 passed, 1 failed, 4 ignored |

The 1 failure is `all_golden_cases_match_cpp_engine` (`4 golden cases differ`),
the known Linux issue of
[decision 2026-12-01-001](../../../decisions/closed/2026-12-01-001-golden-linux.md),
accepted by Henry on 2026-12-02. This ticket changes no code.

## Test changes

None.

## Not verified, open points

- Fast tests not run on Windows.
- Open protocol points for the final version: DRAFT section 12 (texts of
  `P0010`, high impedance, DAC, several `sample`, strict fields, endpoint
  rollback).
- Unblocks emu#003 and emu#004 (`Needs: LoHuWiKa#004`).
