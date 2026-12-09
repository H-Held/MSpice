# Layout analysis (`mspice layout`)

Analyses the saved KiCad 10 board file (`.kicad_pcb`). No KiCad needed at run
time, no KiCad code linked. Base of all layout tools; MCP wrapper later
(MSpice#042). Tickets: MSpice#032 (core, `info`), MSpice#036 (`dc`).

## Command line

```text
mspice layout <tool> <board.kicad_pcb> [--config <file>] [--group <name>]
              [--json] [--detail full|summary] [--save-baseline] [--compare]
              [--loss-out <file>] [--png <file>]
```

| Option | Meaning |
|---|---|
| `<tool>` | `info` (032), `dc` (036). Loops, decoupling, crossings follow with 033 to 035 |
| `--config <file>` | config file. Default: `mspice-layout.toml` next to the board, if it exists |
| `--group <name>` | only the entries of this config group |
| `--json` | one JSON object (below) instead of text |
| `--detail full\|summary` | `full` (default): all values. `summary`: totals, trend, findings and the worst 10 entries of every list |
| `--save-baseline` | save the full answer as baseline (below) |
| `--compare` | compare with the saved baseline |
| `--loss-out <file>` | `dc` only: loss per grid cell (format below) |
| `--png <file>` | `dc` only: image of the current density |

With `--trace <dir>` (MSpice#045) the call is recorded as tool `layout <tool>`
with `detail` `full` or `summary`.

## Exit codes and errors

| Exit | When |
|---|---|
| 0 | run ok. Findings are not errors |
| 1 | input or config error (E0700 to E0703, E0705 to E0708), `dc` errors (E0900 to E0904) |
| 2 | `--compare` without baseline (E0704), `--loss-out` or `--png` with another tool than `dc` (E0706), or invalid command line |

Errors go to standard error, one line, exact text:

| Code | Text |
|---|---|
| E0700 | `error E0700: cannot read board '<path>': <reason>` |
| E0701 | `error E0701: '<path>' is not a KiCad 10 board (version <n>)`; `(version none)` without a version; `(line <n>: <problem>)` for a broken file |
| E0702 | `error E0702: unknown key '<key>' in <file>:<line>` |
| E0703 | `error E0703: unknown <kind> '<name>'`, kind `pad`, `net`, `ref`, `group`, `entry` |
| E0704 | `error E0704: no baseline at '<path>'; run with --save-baseline first` |
| E0705 | `error E0705: cannot read config '<path>': <reason>` or `error E0705: invalid config <file>:<line>: <problem>` (syntax, type, missing or duplicate name) |
| E0706 | `error E0706: unknown layout tool '<tool>' (tools: info, dc)`; `error E0706: --loss-out and --png are options of the tool dc, not '<tool>'` (exit 2) |
| E0707 | `error E0707: baseline '<path>' is not valid JSON: <reason>` |
| E0708 | `error E0708: cannot write baseline '<path>': <reason>` |
| E0900 | `error E0900: no path from source '<name>' to any sink` (also when the config has no `[[dc_sink]]`) |
| E0901 | `error E0901: grid has <n> cells; raise grid_mm` (more than 50 million cells over all copper layers) |
| E0902 | `error E0902: solver did not converge (residual <r>)`; no output file is written |
| E0903 | `dc` setup: `dc needs at least one [[dc_source]] in the config`, `'<name>' touches no copper (pad <REF.PAD>)` or `(area on <layer>)`, `'<a>' and '<b>' use the same copper`, `board has no copper layer`, `board has no copper` |
| E0904 | `error E0904: cannot write '<path>': <reason>` (`--loss-out`, `--png`) |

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
`name`: E0705. Names are unique over entries, groups and the `dc` items below.

Tool `dc` (MSpice#036):

```toml
[dc]
grid_mm = 0.25              # cell size; default 0.25
plating_um = 25             # via plating; default 25
temperature_c = 20          # copper temperature everywhere; default 20
max_iterations = 100000     # solver limit before E0902; default 100000

[[dc_source]]
name = "in"
pad = "J1.1"                # the whole pad, all its copper layers
current = 200.0             # A into the copper; or voltage = 12.0 (V, fixed)

[[dc_sink]]
name = "fuse1"
pad = "F1.1"
voltage = 0.0               # default 0 V
resistance = 0.002          # optional: ohm from the pad to that voltage

[[dc_sink]]
name = "screw"
layer = "B.Cu"              # instead of pad: every copper cell of the layer
from = [10.0, 20.0]         # whose centre lies in this box (mm)
to = [14.0, 24.0]

[[dc_element]]
name = "R5"                 # a part between two pads
pads = ["R5.1", "R5.2"]
resistance = 0.01
```

A source has `current` or `voltage`, never both, and no `resistance`. A sink
has no `current`. Unknown pad or layer: E0703.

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

## Tool `dc`: DC current in the copper (MSpice#036)

Model:

- Grid of square cells (`grid_mm`) over the board outline (without outline:
  over all copper), one plane per copper layer in physical order (`F.Cu`,
  `In1.Cu`, ..., `B.Cu`). A cell is copper when its centre lies in a pad, via
  land, track (arcs in pieces of at most half a cell) or zone fill
  (`filled_polygon`; an unfilled zone uses its outline and gives a warning).
  Each copper cell belongs to one net; cells of different nets never conduct.
  Narrow tracks also mark the cells under their centre line, so they stay
  connected (warning when narrower than 2 cells).
- Neighbour cells of one net are joined by the sheet conductance `σ·t`
  (copper σ = 5.96·10⁷ S/m at 20 °C, thickness from the stackup, else 35 µm).
  Different temperatures of two cells: harmonic mean.
- Pads, via lands (one per layer) and source/sink areas are ideal conductors.
  From such a group to a free cell the distance is half a cell. Rounded pad
  corners count as rectangle corners. Thru-hole pads join all their layers.
- Via barrels between neighbouring layers: `R = ρ·h / (π·(r_o² − r_i²))`,
  `r_o` = drill / 2, `r_i` = `r_o` − plating, `h` = board thickness /
  (copper layers − 1).
- `ρ(T) = ρ20·(1 + 0.00393·(T − 20 °C))`. `mspice_layout::dc::solve` takes a
  temperature per cell (MSpice#037).
- Copper not connected to a sink is not solved (no voltage, no current).
- Solver: conjugate gradients with Jacobi preconditioner, relative residual
  10⁻¹³ (10⁻¹⁰ accepted when round-off stops it earlier). Fixed order: same
  input, same numbers.

Results (units A, mV, mW, A/mm²):

| Key | Content |
|---|---|
| `grid` | `grid_mm`, `nx`, `ny`, `layers`, `copper_cells`, `unknowns`, `iterations` |
| `temperature_c` | from the config |
| `sources`, `sinks` | `name`, `current_a` (source: into the copper; sink: out of it), `voltage_mv`; largest current first |
| `elements` | `name`, `current_a` (from the first to the second pad), `voltage_drop_mv`, `loss_mw`; largest current first |
| `pads` | `name` (`REF.PAD`), `voltage_mv` of every pad on solved copper; highest first |
| `max_current_density_a_mm2`, `max_current_density_at` | largest density of a free copper cell and its `layer`, `x_mm`, `y_mm` (cell centre) |
| `copper_loss_mw` | loss in copper and via barrels (parts not included) |
| `conservation_error_ppb` | `|Σ in − Σ out| / Σ |in|` in parts per 10⁹ |

`--compare` directions: `max_current_density_a_mm2`, `copper_loss_mw`,
`loss_mw` and `conservation_error_ppb` lower is better; all others `changed`.

`--loss-out <file>`: first line one JSON object (`format`
`mspice-dc-loss`, `version` 1, `unit` `W`, `order` `layer,y,x`, `grid_mm`,
`origin_mm` [x, y] of the grid corner, `nx`, `ny`, `layers`, `cells`), then
`cells` little-endian f64 values: loss per cell in W. Each conductance gives
half its loss to each of its two cells.

`--png <file>`: one image per copper layer, one pixel per cell, layers one
below the other with 4 grey rows between. Grey: no copper; black to red to
yellow: current density 0 to the largest, square-root scale. Pads, vias and
areas show black (ideal conductors).

