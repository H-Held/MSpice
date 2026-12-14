# 043 - Summary

## Result

- R1: `docs/protocol/DRAFT.md` section 10: new row `P0014`
  `endpoint error: <endpoint code>: <message>`, sender endpoint only, ends the
  session with `bye` `reason` `"error"`. Range text now `P0001` to `P0014`.
  `P0014` is stated as no protocol error, same session end.
- R2: section 8 (bullet under the state table) and 9.13 `bye` list `P0014`
  with its text: allowed in every state except `closed`, also before the
  handshake is finished. 9.13 has the limits of `<endpoint code>` (at least
  1 byte, no `:`, no whitespace) and `<message>` (at least 1 byte); whole
  `text` at most 1024 bytes as before.
- R3: 9.3: "The engine never sends `advance` with `until` equal to `t_acc`; to
  wait without time passing it sends nothing." Example 11.6 with the `P0010`
  answer (`invalid value for 'until' in 'advance': must be greater than
  250000000`, same text as lohuwika-emu `endpoint.rs` today).
- R4: example 11.7: valid `bye` `P0014` (`EMU012`), and a faulty one
  (`text` without `<message>`) answered with `P0010`.
- R5: draft change row 2026-12-14 LoHuWiKa#043; `CHANGELOG.md` (Z). Draft
  version stays 0.
- R6: section 12 listed neither item. Unchanged.
- New test `crates/lohuwika-cli/tests/protocol_endpoint_error.rs`: reference
  check of a `P0014` `bye`, ties table, rule texts and examples 11.6/11.7 to
  it, negative cases for each check, link check incl. a broken `#p0014`.
- `anchor` and `broken_anchors` moved from `protocol_draft.rs` to
  `tests/support/mod.rs` (shared, unchanged code and assertions).

## Decisions

- 2026-12-14: "missing text" of R4 read as `text` that does not fit the
  template (P0010 `invalid value for 'text' in 'bye': must match 'endpoint
  error: <endpoint code>: <message>'`). An absent field `text` stays `P0004`
  (`malformed frame: missing field 'text' in 'bye'`) by the existing rule for
  required fields; the draft says so. Reason: no exception to section 10;
  lohuwika-emu `decode_bye` already gives `P0004` for an absent field.
- 2026-12-14: `P0014` from the engine is rejected with `P0010`
  `invalid value for 'code' in 'bye': P0014 is sent only by the endpoint`.
  Reason: R1 "sender endpoint"; one exact text per fault as elsewhere.
- 2026-12-14: a faulty `bye` is a protocol error like any other: receiver
  sends `bye` with the code if it can still write. 9.13 "No reply" now reads
  "No reply to a valid `bye`". Matches lohuwika-emu (decode error -> `bye`).
- 2026-12-14: examples in section 11, no new conformance `.jsonl`: the
  vector format (`conformance/README.md`) has no `bye` direction/state field;
  a new format is out of scope. Test checks the examples instead.
- EMU012 example uses ADC channel 0 = pin `PC0` (ATmega328 ADC0).

## Eval

| # | Result |
|---|---|
| C1 | pass: `P0014` with text in table, section 8, 9.13 (test `c1_to_c5_draft_states_p0014_and_the_advance_rule`) |
| C2 | pass: codes `P0001` to `P0014` unique, no gap; duplicated row found (`c1_to_c5_draft_checks_find_faults`) |
| C3 | pass: rule sentence in 9.3, 11.6 `until` = `t_acc` with `P0010` text |
| C4 | pass: 11.7 valid `bye` parses as JSON, fits the template (`c4_c5_reference_check_of_p0014`) |
| C5 | pass: faulty `bye` answered with `P0010`, exact text in 9.13 table |
| C6 | pass: links and anchors of DRAFT.md resolve (`c6_c7_links`, `c11_protocol_links_resolve`) |
| C7 | pass: copy with link `#p0014` reported as `["#p0014"]` |

## Tests

- `cargo test --release --locked -p lohuwika-cli --test protocol_endpoint_error --test protocol_draft --test protocol_uart`: 4 + 8 + 5 passed.
- Fast run `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow`:
  1254 passed, 0 failed, 4 ignored (Linux).
- `cargo fmt --all --check`: ok.
- Clippy (local rustc 1.97.0): `-D warnings` fails on `dev` too, 2 old lints
  outside this ticket (`manual_range_contains` in
  `lohuwika-libformat/src/part/params.rs:308`, `needless_range_loop` in
  `lohuwika-layout`). With `-A clippy::manual_range_contains -A
  clippy::needless_range_loop`: 0 warnings. CI toolchain not checked.
- Not run: full run incl. `speed_medium`/`speed_slow` (docs and test-only
  change; before merge per WORKFLOW).

## Test changes

- None. No expectation, limit or skip changed; helpers only moved.

## Open points

- emu#010 can start. lohuwika-emu `bridge/src/protocol/error.rs` knows only
  `P0001` to `P0013`; `decode_bye` rejects other codes with `P0010`
  `must be a code P0001 to P0013`. emu#010 adds `P0014` and sends it.
- No question for Henry: additive code in draft version 0, ordered by Henry
  (decision emu 2026-12-08-005 point 2C).

## Version impact

- Z (draft text, tests).
