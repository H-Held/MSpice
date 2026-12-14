# Conformance vectors

Test cases for [DRAFT.md](../DRAFT.md), one JSON object per line. Any
implementation of the protocol (engine, endpoint) may run them. LoHuWiKa checks
them with a reference checker in `crates/lohuwika-cli/tests/protocol_draft.rs`.

- [power.jsonl](power.jsonl): capability and message `power`
  ([DRAFT 9.14](../DRAFT.md#914-power)).

Fields of a line:

| Field | Kinds | Meaning |
|---|---|---|
| `case` | all | unique name of the case |
| `kind` | all | `handshake` or `message` |
| `engine`, `endpoint` | `handshake` | `capabilities` of the two `hello` messages |
| `agreed` | both | `handshake`: expected agreed capabilities, sorted; `message`: agreed capabilities of the session |
| `state` | `message` | state of the receiver when the message arrives ([DRAFT 8](../DRAFT.md#8-states)) |
| `t_acc`, `until` | `message` | accepted time and end of the granted horizon, ps |
| `message` | `message` | the message as received |
| `expect` | `message` | `"accept"`, or `{"code", "text"}` of the `bye` the receiver sends |
