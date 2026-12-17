# 168 - Progress

- 2026-12-17: R3 done: `.include "<path>"` in `interference.rs` (also the copy of the EMC
  example). Base in `.../a b/repo`: 25 of 28 fail with the cut path; after: 28 of 28.
- 2026-12-17: R2 first way for the receive text: fake option `close_on_advance`, test
  `close_after_advance_is_lost_while_waiting`. The send text cannot be forced on Windows
  without changing the engine (out of scope): second way, TC-168-1.
- Test change TC-168-1: `close_without_bye_is_a_lost_connection` outside Linux takes exactly
  the send or the receive text (check function with its own negative test).
- 2026-12-17: CI with 200 repeats: one failure on ubuntu and one on windows, text
  `error P0004: malformed frame: missing field 'reason' in 'bye'` (last words `{"type":"bye"}`,
  send succeeded, the read found the bye). Linux races too. Fake: `last_words` with
  `close_on_advance` keeps the connection to the fixed point; test
  `close_after_advance_gives_the_receive_text` gives the exact receive text of each of the
  three last words. The send test takes the send text or that receive text, on every system.
  Linux taking a second text goes beyond R2: decision for Henry.
- 2026-12-17: CI with 40 repeats on Base (`ticket/168-windows-test-fixes--base-repeat`): no
  failure on the Windows runner of GitHub. C2 rests on Henry's 40 runs on Windows 11.
- 2026-12-17: Henry chose option A (Linux takes the receive text too). Decision closed.
