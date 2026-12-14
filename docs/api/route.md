# Autorouter (`lohuwika route`)

Routes the nets of a saved KiCad 10 board (`.kicad_pcb`) and writes a new board
with tracks and vias. PathFinder (negotiated congestion) on a grid, all cores.
Ticket LoHuWiKa#107; based on Henry's prototype. No KiCad needed at run time, no
KiCad code linked. Extensions (pairs, length matching, priorities, stitching,
fan-out): LoHuWiKa#108.

## Command line

```text
lohuwika route <board.kicad_pcb> [--out <file>] [--threads <n>] [--grid <mm>]
             [--nets <a,b,...>] [--max-passes <n>] [--json <file>]
             [--progress text|json] [--resume] [--config <file>]
```

| Option | Meaning |
|---|---|
| `--out <file>` | output board. Default `<board>-routed.kicad_pcb` next to the input. Never the input itself (E1363) |
| `--threads <n>` | worker threads. Default: all cores. The result is the same for every `n` |
| `--grid <mm>` | cell size, `> 0` and `≤ 1` mm (E1361). Default 0.1 |
| `--nets <list>` | route only these nets (comma separated). Other nets stay obstacles |
| `--max-passes <n>` | negotiation passes. Default 60 |
| `--json <file>` | write the result (below) |
| `--progress text\|json` | progress lines on standard error. Default `text` |
| `--resume` | continue from `<out>.route-state` |
| `--config <file>` | config with `[route.layers]`. Default `lohuwika-layout.toml` next to the board |

The original board is never changed. Existing tracks, vias and copper stay as
they are; the router only adds `segment` and `via` items before the last `)`
of the file. If `<board>.kicad_pro` or `<board>.kicad_dru` exist and the
output has none, they are copied next to the output, so KiCad checks the result
with the same rules.

## Exit codes and errors

| Exit | When |
|---|---|
| 0 | all nets routed |
| 1 | input error: board, rules, config, state (E1360, E1362, E1366 to E1369) |
| 2 | invalid command line (E1361, E1363, E1364, usage) |
| 3 | at least one net unrouted; the routed nets are written |
| 130 | stopped with Ctrl+C; state saved, no board written |

Errors go to standard error, one line, exact text:

| Code | Text |
|---|---|
| E1360 | `error E1360: cannot read board '<file>': <reason>`; reason also `not a KiCad 10 board (version <n>)`, `line <n>: <problem>` or `via at (<x>, <y>): layers '<a>', '<b>' are not copper layers` (blind or buried via) or `<n> copper layers; at most 63 are supported` (KiCad allows 32) |
| E1361 | `error E1361: --grid must be > 0 and ≤ 1 mm` |
| E1362 | `error E1362: route state belongs to another board (hash mismatch)` |
| E1363 | `error E1363: --out must differ from the input board`; input unchanged |
| E1364 | `error E1364: unknown net '<net>'` (`--nets`) |
| E1366 | `error E1366: cannot write '<file>': <reason>` (output, state, JSON) |
| E1367 | `error E1367: invalid config <file>:<line>: <problem>`, `error E1367: invalid config <file>: unknown copper layer '<layer>'`, `error E1367: cannot read config '<file>': <reason>`, `error E1367: invalid rules <file>: <problem>` (`.kicad_pro`, `.kicad_dru`) |
| E1368 | `error E1368: cannot use route state '<file>': <reason>`; reasons: `made with other options (grid, nets, layers or rules differ)`, `not a route state file`, `file is cut off`, `file is damaged`, a read error |
| E1369 | `error E1369: grid has <n> cells; raise --grid` (over 200 million cells on all routing layers; `<n>` is `more than 340282366920938463463374607431768211455` when the count does not fit 128 bits), `error E1369: board has <n> nets; at most 65533 are supported` |

E1365 is kept for LoHuWiKa#108 (`--stitch`).

Unrouted nets, on standard error before the exit with code 3:

```text
route: <n> nets unrouted: <net>, <net>, ...
```

Reasons (JSON `nets_unrouted[].reason`): `no path to <pad>, ...` (a pad or
group cannot be reached, for example inside a keepout), `conflict left after
the last pass` (net removed so that the rest is clean), `clearance check
failed` (own final check, should not happen).

## Progress and resume

After every pass, on standard error:

```text
route: pass <k>: <n> conflicts, <m> nets open
```

`<n>`: nets whose copper comes too close to another net. `<m>`: nets with a
conflict or an unreachable pad. With `--progress json` the same as one JSON
line: `{"conflict_cells":<c>,"conflicts":<n>,"open":<m>,"pass":<k>}`.

After every pass the state goes to `<out>.route-state`. Ctrl+C stops after the
current batch of nets (exit 130,
`route: interrupted after pass <k>; state saved to '<file>', continue with --resume`).
`--resume` continues with pass `k + 1` and gives the same result as a run
without stop. The state names the board by its SHA-256 (E1362) and the
options grid, nets, layers and rules (E1368).

State format: line `LOHUWIKA-ROUTE-STATE 1`, one JSON line (board hash, options
hash, pass, present factor as `f32` bits, nets to route, current and best
routes as grid states), then the history as little-endian `f32` per routing
layer and cell.

## Config file `lohuwika-layout.toml`

```toml
[route.layers]
"In1.Cu" = "blocked"
"In2.Cu" = "blocked"
```

Per copper layer `route` (default) or `blocked`. A blocked layer carries no
tracks; vias pass through it. Copper zones of a net on a blocked layer
(planes) are reached with a via. Other sections of the file belong to
`lohuwika layout` and are skipped.

## What is read

- Copper layers of the `(layers ...)` table (`signal`, `power`, `mixed`,
  `jumper`).
- Pads with net, shape (`rect`, `roundrect`, `oval`, `circle`, `trapezoid`,
  `custom` as its box), local clearance, drill. Mechanical holes.
- Existing tracks, arcs and vias: fixed. They are obstacles for other nets and
  connections of their own net.
- Copper graphics on copper layers (`gr_*`, `fp_*`): obstacles.
- Rule areas (keepouts) with `tracks not_allowed` or `vias not_allowed`.
- Copper zones: on blocked layers via targets of their net. Zones on routing
  layers are ignored: refill zones after routing (KiCad: `B`).
- Board outline from `Edge.Cuts`; cells outside are blocked.
- Rules: net classes (clearance, track width, via size and drill) from
  `<board>.kicad_pro` (`net_settings.classes`, `netclass_patterns` with `*`
  and `?`, `netclass_assignments`), board minimums (edge clearance, hole
  clearance, hole to hole, track width, clearance). Without project file the
  KiCad 10 defaults (clearance 0.2, track 0.2, via 0.6 / 0.3, edge 0.5, hole
  clearance 0.25, hole to hole 0.25 mm).
- `<board>.kicad_dru` constraints `clearance`, `track_width`, `via_diameter`,
  `hole_size`, `edge_clearance`, `hole_clearance`, `hole_to_hole` (`min`,
  `opt`; units mm, mil, in, um). Conditions `A.NetClass == 'x'`,
  `A.NetName == 'x'`, `A.hasNetclass('x')` (also `B.`), joined with `||`. A
  rule with another condition applies to all nets (stricter is safe) and gives
  `route: warning: rule '<name>': condition not understood, applied to all nets`.

## Method

- Grid with cell size `--grid` over the board outline; track centre lines run
  through cell centres in 8 directions; vias are through vias.
- A cell is free for a net when its centre keeps `half width + clearance +
  margin` from copper of other nets; margin `g² / (4 h) + 0.002` mm for the
  required distance `h`, so the straight pieces between two cell centres keep
  the clearance too.
- Each net is a tree: A* from the routed part to the nearest open pad group.
- Cost of a cell `(1 + history) · (1 + present · occupancy)`. Present factor
  0.5, times 1.3 per pass, at most 30. Conflict cells get history 0.6 per pass
  plus 3.2 spread over 3 cells around. Every 4th pass routes all nets again,
  other passes only the conflicting ones.
- Batches of 16 nets run in parallel against the same occupancy and are
  committed in order; a net that collides with an earlier net of its batch is
  routed again. Fixed batches make the result independent of `--threads`.
- Occupancy is shared: one count per cell and item size (`u16`), no masks per
  net.
- After the last pass: the best pass, nets with conflicts removed (most
  conflict cells first), then 45° smoothing of each piece between fixed points
  (branch points, vias, pad ends), then an exact geometric clearance check.

## JSON (`--json`)

| Field | Meaning |
|---|---|
| `board`, `out`, `board_sha256` | input, output, hash of the input |
| `grid_mm`, `threads`, `passes`, `converged` | run values; `converged`: no conflict left |
| `nets_routed`, `nets_unrouted` | count; list of `{net, reason}` |
| `tracks`, `vias`, `track_length_mm` | added copper |
| `grid_bytes` | memory of the grid maps (owners, occupancy, history, search buffers) |
| `peak_rss_bytes` | peak resident memory of the process (Linux), else `null` |
| `project_files_copied` | `.kicad_pro` / `.kicad_dru` copied next to the output |
| `warnings` | rule and board warnings |

## Checks

`check::check_board` checks a whole board without KiCad: clearances to copper
of other nets, keepouts, board edge, holes; connectivity per net. The tests
run it on every result; `crates/lohuwika-route/tests/kicad_drc.rs` also runs
`kicad-cli pcb drc` (ignored without KiCad).
