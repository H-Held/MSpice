# 097 - Progress

Updated: 2026-12-11 13:10 UTC

## State

- Done: DRAFT.md capability `power` (section 5), state table, message 9.14
  with rules, engine mapping, error order and invalid examples, section 13
  "Draft changes"; conformance vectors `docs/protocol/conformance/power.jsonl`
  with format README; test `crates/mspice-cli/tests/protocol_draft.rs`;
  CHANGELOG entry.
- Open: push (denied by the local permission check on 2026-12-11), CI,
  SUMMARY.md, merge.

## Next step

Push the branch, watch CI, then SUMMARY.md and merge.

## Decisions and assumptions

- 2026-12-11: `power` is an output event (early stop like `edge`): the new
  supply current changes the circuit from `t` on, so the engine must recompute
  from there; same rule as every other endpoint event.
- 2026-12-11: length limits in bytes (UTF-8), not characters: all other text
  limits of the draft are bytes.
- 2026-12-11: negative `clock_hz` gives `P0004` (wrong type, `uint` field),
  not `P0010` as R4 says for "<= 0": section 4 data model rule; `0` gives
  `P0010`.
- 2026-12-11: check order state, capability, fields, time written into 9.14,
  so that `power` before `pinmap` without the capability is `P0008`.
- 2026-12-11: there was no conformance vector test yet; new JSON lines file
  plus a reference checker in a test of `mspice-cli` (crate with
  `serde_json` and the doc helpers), no new dependency.
- 2026-12-11: unknown `domain`/`state` pair: one engine notice per pair and
  session, current of that domain unchanged.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p mspice-cli --test protocol_draft` | 8 passed, 0 failed |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` (Linux) | 960 passed, 0 failed, 4 ignored |
| clippy, Rust 1.100 in Docker, `-D warnings` | exit 0 |
| `cargo fmt --all --check` | ok |

## Test changes

None.

## Open problems

None.
