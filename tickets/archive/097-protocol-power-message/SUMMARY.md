# 097 - Summary

## Result

- `docs/protocol/DRAFT.md`: capability `power` (section 5), `power` allowed
  from the endpoint in state `running`, output event list and message count
  (14) updated, new section 9.14 `power` (fields, engine mapping to library
  data, notice for unknown pairs, later message wins, error order, invalid
  examples), new section 13 "Draft changes". Draft version stays `0`.
  Additive: no existing message or code changed (R1-R5).
- Conformance vectors `docs/protocol/conformance/power.jsonl` (23 cases) with
  format description `docs/protocol/conformance/README.md`, linked from
  `docs/protocol/README.md`.
- Test `crates/lohuwika-cli/tests/protocol_draft.rs`: reference checker of the
  `power` rules runs every vector; draft examples match the vectors; error
  texts fit the section 10 templates; draft text and link/anchor checks;
  negative checks (changed expected code, removed capability row, broken
  anchor) fail as they must (C1-C14).
- `CHANGELOG.md` entry (Y).

## Tests

- `cargo test --release --locked -p lohuwika-cli --test protocol_draft`: 8 passed.
- `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow`
  (Linux, before merging dev): 960 passed, 0 failed, 4 ignored.
- Clippy, Rust 1.100 in Docker, `-D warnings`: exit 0. `cargo fmt --all --check`: ok.

## Test changes

None.

## Decisions

- 2026-12-11: `power` is an output event (early stop like `edge`): the new
  supply current changes the circuit from `t` on, so the engine recomputes
  from there, as for every other endpoint event.
- 2026-12-11: length limits in bytes (UTF-8), not characters, as all other
  text limits of the draft (deviation from "chars" in R2).
- 2026-12-11: negative `clock_hz` gives `P0004` (wrong type, `uint` field,
  section 4), `0` gives `P0010` (deviation from "<= 0 gives P0010" in R4).
- 2026-12-11: check order state, capability, fields, time written into 9.14,
  so `power` before `pinmap` is `P0008` even without the capability.
- 2026-12-11: `P0010` reasons `must not be empty`, `must be at most <n>
  bytes`, `must be greater than 0` (proposal list of 10.1).
- 2026-12-11: unknown `domain`/`state` pair: one engine notice per pair and
  session, current of that domain unchanged.
- 2026-12-11: no conformance vector test existed (eval assumed one): new JSON
  lines file plus reference checker in a `lohuwika-cli` test (has `serde_json`
  and the doc helpers), no new dependency.
