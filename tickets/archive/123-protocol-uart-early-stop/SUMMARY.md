# 123 - Summary

## Result

- `docs/protocol/DRAFT.md` section 7: new rule "`uart` inputs per byte".
  Byte `k` starts at `t + k * frame_ps`, `frame_ps = floor(frame_bits *
  10^12 / baud)`; bytes whose start bit lies after `t_e` are discarded,
  earlier bytes stay (also a byte whose frame still runs at `t_e`); the
  engine resends the discarded bytes as a new `uart` message from the start
  of the first discarded byte (R1).
- Section 11.5: 3-byte message at 115200 bit/s `8N1`, early stop at
  850000000 ps after the first byte, resend of `[105, 10]` at 886805555 ps;
  plus the no-discard case at the start of the last byte (R2).
- Section 13: change row LoHuWiKa#123, protocol version stays `0` (R3).

## Tests

- New `crates/lohuwika-cli/tests/protocol_uart.rs`: reference model of the
  per-byte rule; checks rule text, the numbers of 11.5 and the change row
  (C1, C3, C4), finds faults in altered drafts (whole message resent, wrong
  resend start, wrong `frame_ps`, per-message rule, missing change row), C2
  (message before the stop is kept whole), stop inside a frame keeps the byte.
- `protocol_draft` (anchors) passes; full workspace tests, fmt, Docker clippy
  pass.

## Decisions

- 2026-12-11: byte times use `frame_ps` rounded down once, then multiplied
  (`t + k * frame_ps`), exactly as lohuwika-emu `bridge/src/qemu.rs`
  (`input_uart`) computes them, so engine and emu discard the same bytes.
- 2026-12-11: `frame_bits` for `8N2` is 11 (1 + 8 + 2), as emu's
  `frame_bits`.
- 2026-12-11: a byte starting exactly at `t_e` stays applied (`t <= t_e`
  rule of section 7 unchanged).
