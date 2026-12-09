# Layout analysis (`mspice layout`)

Analyses the saved KiCad 10 board file (`.kicad_pcb`). No KiCad needed at run
time, no KiCad code linked. Base of all layout tools; MCP wrapper later
(MSpice#042). Ticket: MSpice#032.

## Command line

```text
mspice layout <tool> <board.kicad_pcb> [--config <file>] [--group <name>]
              [--json] [--detail full|summary] [--save-baseline] [--compare]
```

| Option | Meaning |
|---|---|
| `<tool>` | `info` (032). Loops, decoupling, crossings, copper follow with 033 to 036 |
| `--config <file>` | config file. Default: `mspice-layout.toml` next to the board, if it exists |
| `--group <name>` | only the entries of this config group |
| `--json` | one JSON object (below) instead of text |
| `--detail full\|summary` | `full` (default): all values. `summary`: totals, trend, findings and the worst 10 entries of every list |
| `--save-baseline` | save the full answer as baseline (below) |
| `--compare` | compare with the saved baseline |

With `--trace <dir>` (MSpice#045) the call is recorded as tool `layout <tool>`
with `detail` `full` or `summary`.

## Exit codes and errors

| Exit | When |
|---|---|
| 0 | run ok. Findings are not errors |
| 1 | input or config error (E0700 to E0703, E0705 to E0708) |
| 2 | `--compare` without baseline (E0704), or invalid command line |

Errors go to standard error, one line, exact text:

| Code | Text |
|---|---|
| E0700 | `error E0700: cannot read board '<path>': <reason>` |
| E0701 | `error E0701: '<path>' is not a KiCad 10 board (version <n>)`; `(version none)` without a version; `(line <n>: <problem>)` for a broken file |
| E0702 | `error E0702: unknown key '<key>' in <file>:<line>` |
| E0703 | `error E0703: unknown <kind> '<name>'`, kind `pad`, `net`, `ref`, `group`, `entry` |
| E0704 | `error E0704: no baseline at '<path>'; run with --save-baseline first` |
| E0705 | `error E0705: cannot read config '<path>': <reason>` or `error E0705: invalid config <file>:<line>: <problem>` (syntax, type, missing or duplicate name) |
| E0706 | `error E0706: unknown layout tool '<tool>' (tools: info)` |
| E0707 | `error E0707: baseline '<path>' is not valid JSON: <reason>` |
| E0708 | `error E0708: cannot write baseline '<path>': <reason>` |

KiCad 10 check: `(version n)` with `n >= 20250000`. KiCad 9.0 writes
20241229, KiCad 10.0.8 writes 20260206.

## What is read

Units mm, angles in degrees as in the file. Unknown tokens are skipped.

- Footprints: reference, library name, position, rotation, side (`B.Cu` =
  back).
- Pads: number, net, kind, shape, size, drill, layers, absolute position:
  footprint position plus the local offset rotated by the footprint angle
  (`x' = x cos a + y sin a`, `y' = -x sin a + y cos a`, as KiCad). Back-side
  pads are stored mirrored in the file already.
- Tracks (`segment`) and arc tracks (`arc`, length from start, mid, end),
  vias, zones (copper zones; rule areas are not counted), copper layers
  (`signal`, `power`, `mixed`, `jumper`) with stackup thickness if given,
  board thickness.
- Board outline: box of all `Edge.Cuts` shapes (lines, rectangles, arcs,
  circles, polygons; also inside footprints), centre lines without line
  width.
- Nets: KiCad 10 writes them by name, `(net "VCC")`.

## Names (addressing)

The same for every tool:

- pad: `REF.PAD`, e.g. `U3.7`
- net: name as in the board, e.g. `/SDA`, `GND`
- footprint: reference, e.g. `U3`

Unknown name: E0703.

## Config file `mspice-layout.toml`

```toml
[compare]
same_percent = 1.0          # below this change a value is "same"; default 1

[[info.entry]]              # entries of a tool: [[<tool>.entry]]
name = "power"              # unique over all entries and groups
nets = ["VCC", "GND"]       # optional
pads = ["U1.8"]             # optional
refs = ["C1"]               # optional

[[group]]
name = "a"
members = ["power"]         # entry names
```

Any other key: E0702 with file and line. Wrong type, missing or duplicate
`name`: E0705.

## JSON (`--json`)

One object, keys sorted, numbers in mm, degrees, mm2 and percent always with
4 decimals, counts as integers. Same input gives byte-identical output.

| Field | Meaning |
|---|---|
| `tool` | tool name |
| `board`, `config` | file names only (no directories); `config` null without config |
| `board_sha256`, `config_sha256` | SHA-256 of the files; `config_sha256` null without config |
| `group` | `--group` or null |
| `results` | tool values (below). Lists are ordered worst first |
| `findings` | list of `{kind, item, message}` |
| `warnings` | list of texts |
| `detail` | `full` or `summary` |
| `truncated` | true when `summary` shortened a list |
| `hint` | `use --detail full` when truncated, else null |
| `compare` | only with `--compare`: `{baseline, same_percent}` |

### `info` results

| Key | Content |
|---|---|
| `counts` | `footprints`, `pads`, `nets`, `tracks` (with arcs), `arcs`, `vias`, `zones`, `copper_layers`, `findings` |
| `file_version` | `(version n)` of the file |
| `board` | `width_mm`, `height_mm`, `min_x_mm`, `min_y_mm`, `max_x_mm`, `max_y_mm`, `thickness_mm`; null without outline (warning `no board outline (Edge.Cuts): board size unknown`) |
| `layers` | copper layers: `name`, `type`, `thickness_mm` |
| `nets` | `name`, `pads`, `tracks`, `vias`, `track_length_mm`; longest tracks first |
| `footprints` | `ref`, `footprint`, `x_mm`, `y_mm`, `rotation_deg`, `side`, `pads`; by reference (R2 before R10) |
| `zones` | `name` (`net@layers`), `net`, `layers`, `outline_area_mm2`; largest first |
| `entries` | config entries (of `--group`): `name`, `pads` (distinct pads of its nets, pads and refs), `track_length_mm`, `vias` (of its nets) |

Findings of `info`: `pad_without_net`, `pad <REF.PAD> has no net`, for every
pad with a number that is not `np_thru_hole`.

## Summary (`--detail summary`)

Same fields. Every list in `results` and `findings` keeps its first 10
entries (lists are ordered worst first). `counts` keep the full totals. Then
`truncated: true` and `hint: "use --detail full"`. Nothing is cut silently.

## Baseline (`--save-baseline`, `--compare`)

- File: `.mspice-layout/baseline-<tool>.json` next to the board, with group
  `.mspice-layout/baseline-<tool>-<group>.json`. Content: the full JSON
  answer (`detail` `full`, no compare fields).
- `--compare` replaces every number in `results` by
  `{baseline, now, delta, delta_percent, trend}`.
- `delta_percent` = `(now - baseline) / |baseline| * 100`; null when the
  baseline is 0 and `now` is not.
- `trend`: `same` when `|delta_percent| < same_percent`. Otherwise by the
  tool's direction for that value: `better` or `worse`. Values without a
  direction (all of `info`): `changed`. List entries only in the new answer:
  `new`; only in the baseline: `gone` (appended).
- Lists are matched by `name`, `ref` or `item`.
- Board or config changed since the baseline (SHA-256 differs): warning
  `board changed since baseline (sha256 differs)` or
  `config changed since baseline (sha256 differs)`. This is the normal case,
  not an error.
- `--save-baseline` together with `--compare`: compares with the old
  baseline, then saves the new one.
