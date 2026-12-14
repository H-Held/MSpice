# 042 - MCP layout tools - Eval

## Setup

As LoHuWiKa#021 eval (fake IPC server, MCP test client). Fixtures of 033 to 036.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `layout_loops` on fixture via fake IPC | `results` byte-identical to CLI `--json` on the same file |
| C2 | R1 | negative | build without module `dc` | `layout_dc` not in `tools/list`; call gives `unknown tool 'layout_dc'` |
| C3 | R3 | positive | session level `edit`, `layout_config_set` adds a loop | config file has the entry; board file unchanged (sha256) |
| C4 | R3 | negative | session level `read`, `layout_config_set` | `permission denied: tool layout_config_set needs level edit, session has read`; config unchanged |
| C5 | R4 | positive | `save_baseline`, then `compare` | `trend` fields present |
| C7 | R5 | positive | `layout_loops` without `detail` | summary answer, `truncated` set as CLI `--detail summary` |
| C8 | R5 | negative | same with `detail: "full"` on a board with many loops | full answer, `truncated: false`, nothing cut |
| C6 | edge | negative | no board open | `no open document` |

## Required tests

- all tests of `lohuwika-eda` and `lohuwika-layout`.

## Done when

- All checks pass on Windows and Linux.
