# mspice-layout test boards

No user data. Parts from the KiCad standard libraries, nets and positions
invented.

| File | Made with | Purpose |
|---|---|---|
| `two_layer_small.kicad_pcb` | KiCad 10.0.8 `pcbnew` Python API, `make_fixtures.py` | main board of the eval (C1, C3, C7, C9) |
| `thirty_findings.kicad_pcb` | same | 15 resistors without nets: 30 findings (C12, C13) |
| `kicad6_board.kicad_pcb` | by hand, KiCad 6 header (`version 20211014`) | rejected as not KiCad 10 (C2). KiCad 6 itself was not available |
| `two_layer_small.info.json` | `mspice layout info two_layer_small.kicad_pcb --json`, checked against the counts below | golden output for byte stability (C7, C8) |

Rebuild the KiCad 10 boards: `python3 make_fixtures.py` in this folder (needs
KiCad 10 with `pcbnew` and the standard footprints). The script prints the
reference values below from KiCad's own API.

## two_layer_small.kicad_pcb: reference counts

Counted once by hand from `make_fixtures.py` and confirmed with KiCad 10.0.8
`pcbnew` on 2026-12-09.

| Item | Count | Detail |
|---|---|---|
| footprints | 4 | U1 SOIC-8 at (20, 15) 90 deg; R1 0603 at (10, 10); R2 0603 at (30, 10) on the back; C1 0603 at (10, 20) 180 deg |
| pads | 14 | 8 + 2 + 2 + 2 |
| pads without net | 5 | U1.1, U1.3, U1.5, U1.6, U1.7 |
| nets | 3 | GND, SIG, VCC |
| tracks | 6 | 5 straight, 1 arc |
| arcs | 1 | VCC, (5, 10) over (3.535534, 13.535534) to (5, 15) |
| vias | 2 | SIG at (25, 10), GND at (12, 22); size 0.6, drill 0.3 |
| zones | 1 | GND on B.Cu, outline (1, 1) to (39, 29): 1064 mm2 |
| copper layers | 2 | F.Cu, B.Cu |
| board size | 40 x 30 mm | Edge.Cuts rectangle (0, 0) to (40, 30), centre line. KiCad's `GetBoardEdgesBoundingBox` gives 40.05 x 30.05 because it adds the 0.05 mm line width |

Track length per net from KiCad (`GetLength`): VCC 15.550816 mm, SIG
12.344327 mm, GND 0 mm.

Pad positions from KiCad (`GetPosition`), mm: R1.1 (9.175, 10), R1.2
(10.825, 10); U1.1 (18.095, 17.475), U1.8 (18.095, 12.525); C1.1 (10.775, 20);
R2.1 (29.175, 10), R2.2 (30.825, 10).

## thirty_findings.kicad_pcb

15 footprints R1 to R15 (0603) at x = 5 + 3k, y = 10; 30 pads, none with a
net; Edge.Cuts rectangle 50 x 20 mm; no tracks, vias, zones.
