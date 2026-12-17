# 168 - Progress

- 2026-12-17: R3 done: `.include "<path>"` in `interference.rs` (also the copy of the EMC
  example). Base in `.../a b/repo`: 25 of 28 fail with the cut path; after: 28 of 28.
- 2026-12-17: R2 first way for the receive text: fake option `close_on_advance`, test
  `close_after_advance_is_lost_while_waiting`. The send text cannot be forced on Windows
  without changing the engine (out of scope): second way, TC-168-1.
- Test change TC-168-1: `close_without_bye_is_a_lost_connection` outside Linux takes exactly
  the send or the receive text (check function with its own negative test).
