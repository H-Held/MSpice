# 042 - MCP tools: layout analysis for AI (loops, decoupling, crossings, copper DC)

- Status: blocked
- Difficulty: medium (thin wrapper over `mspice-layout`; live board copy)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/042-mcp-layout-tools
- Merge into: dev
- Needs: MSpice#021: mspice-kicad core with MCP server, token and permission levels; MSpice#032: crate `mspice-layout`
- Related: MSpice#033, MSpice#034, MSpice#035, MSpice#036
- Decision: none
- Version impact: Y

## Goal

AI calls the layout tools on the live board in KiCad, same results as the
CLI. Human uses CLI, AI uses MCP; both read and write the same config file.

## Requirements

- R1: Tools (level `read`): `layout_loops`, `layout_decoupling`,
  `layout_crossings`, `layout_dc` (each only if its ticket is on `dev`;
  missing ones not listed). Arguments as the CLI. Board = copy of the live
  board by IPC `SaveCopyOfDocument` (as MSpice#024).
- R2: Answer = same JSON as CLI `--json` for the same board (byte-identical
  `results`).
- R3: Tool `layout_config_set` (level `edit`): add or change entries
  (loop, decoupling, crossing rules) in `mspice-layout.toml`. Never edits the
  board.
- R4: Baseline save and compare as arguments `save_baseline`, `compare`.

- R5: Argument `detail`: default `summary` for MCP (saves context), `full` on
  request, no size limit. Every call recorded by the trace of MSpice#045 when on.

## Edge cases and errors

- No board open: `no open document`.
- Tool of a ticket not on `dev`: not listed; call gives `unknown tool '<name>'`.
- Errors of `mspice-layout` pass through with code and text.

## Affected areas

- `crates/mspice-kicad/`, `docs/api/`, `CHANGELOG.md`.

## Out of scope

- New analysis. Board edits.

## Decisions and assumptions

- 2026-12-08: Henry: CLI first, MCP after MSpice#021.
