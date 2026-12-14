# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
"""Build the KiCad 10 test boards of lohuwika-layout with KiCad's own Python API.

Run from this folder: python3 make_fixtures.py
Needs KiCad 10 (module pcbnew) with its standard footprint libraries. Prints the
reference counts that README.md lists. No user data: parts from the KiCad
standard libraries, nets and positions invented.
"""

import os
import sys

import pcbnew

FP = os.environ.get("KICAD10_FOOTPRINT_DIR", "/usr/share/kicad/footprints")
MM = pcbnew.VECTOR2I_MM


def footprint(board, lib, name, ref, x, y, rot=0.0, back=False):
    fp = pcbnew.FootprintLoad(os.path.join(FP, lib + ".pretty"), name)
    if fp is None:
        sys.exit(f"footprint {lib}:{name} not found in {FP}")
    fp.SetReference(ref)
    fp.SetPosition(MM(x, y))
    board.Add(fp)
    if back:
        fp.Flip(fp.GetPosition(), pcbnew.FLIP_DIRECTION_TOP_BOTTOM)
    fp.SetOrientationDegrees(rot)
    return fp


def net(board, name):
    n = pcbnew.NETINFO_ITEM(board, name)
    board.Add(n)
    return n


def pad(fp, number):
    return [p for p in fp.Pads() if p.GetNumber() == number][0]


def segment(board, a, b, width, layer, n):
    t = pcbnew.PCB_TRACK(board)
    t.SetStart(MM(*a))
    t.SetEnd(MM(*b))
    t.SetWidth(pcbnew.FromMM(width))
    t.SetLayer(layer)
    t.SetNet(n)
    board.Add(t)


def arc(board, a, mid, b, width, layer, n):
    t = pcbnew.PCB_ARC(board)
    t.SetStart(MM(*a))
    t.SetMid(MM(*mid))
    t.SetEnd(MM(*b))
    t.SetWidth(pcbnew.FromMM(width))
    t.SetLayer(layer)
    t.SetNet(n)
    board.Add(t)


def via(board, at, n):
    v = pcbnew.PCB_VIA(board)
    v.SetPosition(MM(*at))
    v.SetWidth(pcbnew.FromMM(0.6))
    v.SetDrill(pcbnew.FromMM(0.3))
    v.SetNet(n)
    board.Add(v)


def outline(board, x0, y0, x1, y1):
    r = pcbnew.PCB_SHAPE(board)
    r.SetShape(pcbnew.SHAPE_T_RECT)
    r.SetStart(MM(x0, y0))
    r.SetEnd(MM(x1, y1))
    r.SetLayer(pcbnew.Edge_Cuts)
    r.SetWidth(pcbnew.FromMM(0.05))
    board.Add(r)


def zone(board, layer, n, pts):
    z = pcbnew.ZONE(board)
    z.SetLayer(layer)
    z.SetNet(n)
    ol = z.Outline()
    ol.NewOutline()
    for x, y in pts:
        ol.Append(pcbnew.FromMM(x), pcbnew.FromMM(y))
    board.Add(z)


def own_pad(board, ref, x, y, w, h, n):
    """Footprint with one rectangular SMD pad on F.Cu (036 boards)."""
    fp = pcbnew.FOOTPRINT(board)
    fp.SetReference(ref)
    p = pcbnew.PAD(fp)
    p.SetNumber("1")
    p.SetAttribute(pcbnew.PAD_ATTRIB_SMD)
    p.SetShape(pcbnew.PADSTACK.ALL_LAYERS, pcbnew.PAD_SHAPE_RECT)
    p.SetSize(pcbnew.PADSTACK.ALL_LAYERS, MM(w, h))
    p.SetLayerSet(p.SMDMask())
    fp.Add(p)
    fp.SetPosition(MM(x, y))
    board.Add(fp)
    p.SetNet(n)
    return fp


def plane(board, n, x0, y0, x1, y1):
    """Copper zone on F.Cu with solid pad connection, filled by KiCad."""
    z = pcbnew.ZONE(board)
    z.SetLayer(pcbnew.F_Cu)
    z.SetNet(n)
    z.SetPadConnection(pcbnew.ZONE_CONNECTION_FULL)
    ol = z.Outline()
    ol.NewOutline()
    for x, y in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]:
        ol.Append(pcbnew.FromMM(x), pcbnew.FromMM(y))
    board.Add(z)


def strip():
    """036 C1: copper strip 50 mm x 5 mm between the inner edges of two 5 mm pads."""
    b = pcbnew.BOARD()
    n = net(b, "S")
    own_pad(b, "J1", 2.5, 5, 5, 5, n)
    own_pad(b, "J2", 57.5, 5, 5, 5, n)
    segment(b, (2.5, 5), (57.5, 5), 5, pcbnew.F_Cu, n)
    outline(b, 0, 0, 60, 10)
    return b


def fan(input_y):
    """036 C4/C5: square plane, input pad J1, four output pads at the edge middles."""
    b = pcbnew.BOARD()
    n = net(b, "P")
    own_pad(b, "J1", 20, input_y, 4, 4, n)
    for ref, (x, y) in [("J2", (20, 3)), ("J3", (37, 20)), ("J4", (20, 37)), ("J5", (3, 20))]:
        own_pad(b, ref, x, y, 4, 4, n)
    plane(b, n, 0, 0, 40, 40)
    outline(b, 0, 0, 40, 40)
    pcbnew.ZONE_FILLER(b).Fill(b.Zones())
    return b


def plane_with(slot):
    """046 C7/C8: plane 60 x 30 mm, input pad J1 left, output pad J2 right; with `slot`
    a keepout 1 x 24 mm in the middle between them (slot ends at y = 3 and 27,
    3 mm of copper left at each end)."""
    b = pcbnew.BOARD()
    n = net(b, "G")
    own_pad(b, "J1", 5, 15, 4, 4, n)
    own_pad(b, "J2", 55, 15, 4, 4, n)
    plane(b, n, 0, 0, 60, 30)
    if slot:
        k = pcbnew.ZONE(b)
        k.SetIsRuleArea(True)
        k.SetDoNotAllowZoneFills(True)
        k.SetDoNotAllowTracks(False)
        k.SetDoNotAllowVias(False)
        k.SetDoNotAllowPads(False)
        k.SetDoNotAllowFootprints(False)
        k.SetLayer(pcbnew.F_Cu)
        ol = k.Outline()
        ol.NewOutline()
        for x, y in [(29.5, 3), (30.5, 3), (30.5, 27), (29.5, 27)]:
            ol.Append(pcbnew.FromMM(x), pcbnew.FromMM(y))
        b.Add(k)
    outline(b, 0, 0, 60, 30)
    pcbnew.ZONE_FILLER(b).Fill(b.Zones())
    return b


def tracks_only():
    """046 C6: no plane. J1 feeds J2 by tracks on F.Cu and J3 by a detour over B.Cu
    through two vias."""
    b = pcbnew.BOARD()
    n = net(b, "GND")
    own_pad(b, "J1", 5, 10, 2, 2, n)
    own_pad(b, "J2", 45, 5, 2, 2, n)
    own_pad(b, "J3", 45, 15, 2, 2, n)
    f, bk = pcbnew.F_Cu, pcbnew.B_Cu
    segment(b, (5, 10), (25, 10), 2, f, n)
    segment(b, (25, 10), (25, 5), 1, f, n)
    segment(b, (25, 5), (45, 5), 1, f, n)
    segment(b, (25, 10), (25, 15), 1, f, n)
    via(b, (25, 15), n)
    segment(b, (25, 15), (40, 15), 1, bk, n)
    via(b, (40, 15), n)
    segment(b, (40, 15), (45, 15), 1, f, n)
    outline(b, 0, 0, 50, 20)
    return b


def two_layer_small():
    b = pcbnew.BOARD()
    gnd, vcc, sig = net(b, "GND"), net(b, "VCC"), net(b, "SIG")
    u1 = footprint(b, "Package_SO", "SOIC-8_3.9x4.9mm_P1.27mm", "U1", 20, 15, 90)
    r1 = footprint(b, "Resistor_SMD", "R_0603_1608Metric", "R1", 10, 10)
    r2 = footprint(b, "Resistor_SMD", "R_0603_1608Metric", "R2", 30, 10, 0, back=True)
    c1 = footprint(b, "Capacitor_SMD", "C_0603_1608Metric", "C1", 10, 20, 180)
    pad(u1, "8").SetNet(vcc)
    pad(u1, "4").SetNet(gnd)
    pad(u1, "2").SetNet(sig)
    pad(r1, "1").SetNet(vcc)
    pad(r1, "2").SetNet(sig)
    pad(r2, "1").SetNet(sig)
    pad(r2, "2").SetNet(gnd)
    pad(c1, "1").SetNet(vcc)
    pad(c1, "2").SetNet(gnd)
    segment(b, (10.825, 10), (15, 10), 0.25, pcbnew.F_Cu, sig)
    segment(b, (15, 10), (18.095, 12.525), 0.25, pcbnew.F_Cu, sig)
    segment(b, (9.175, 10), (5, 10), 0.4, pcbnew.F_Cu, vcc)
    arc(b, (5, 10), (3.535534, 13.535534), (5, 15), 0.4, pcbnew.F_Cu, vcc)
    segment(b, (5, 15), (5, 20), 0.4, pcbnew.F_Cu, vcc)
    via(b, (25, 10), sig)
    via(b, (12, 22), gnd)
    segment(b, (25, 10), (29.175, 10), 0.25, pcbnew.B_Cu, sig)
    outline(b, 0, 0, 40, 30)
    zone(b, pcbnew.B_Cu, gnd, [(1, 1), (39, 1), (39, 29), (1, 29)])
    return b


def thirty_findings():
    b = pcbnew.BOARD()
    for k in range(15):
        footprint(b, "Resistor_SMD", "R_0603_1608Metric", f"R{k + 1}", 5 + 3 * k, 10)
    outline(b, 0, 0, 50, 20)
    return b


def counts(board):
    fps = list(board.GetFootprints())
    pads = [p for f in fps for p in f.Pads()]
    tracks = list(board.GetTracks())
    segs = [t for t in tracks if t.GetClass() == "PCB_TRACK"]
    arcs = [t for t in tracks if t.GetClass() == "PCB_ARC"]
    vias = [t for t in tracks if t.GetClass() == "PCB_VIA"]
    zones = list(board.Zones())
    nets = {i.GetNetname() for i in pads + tracks + zones if i.GetNetname()}
    bb = board.GetBoardEdgesBoundingBox()
    return {
        "footprints": len(fps),
        "pads": len(pads),
        "pads_without_net": len([p for p in pads if not p.GetNetname()]),
        "nets": len(nets),
        "tracks": len(segs) + len(arcs),
        "arcs": len(arcs),
        "vias": len(vias),
        "zones": len(zones),
        "copper_layers": board.GetCopperLayerCount(),
        "edges_bbox_mm": (pcbnew.ToMM(bb.GetX()), pcbnew.ToMM(bb.GetY()),
                          pcbnew.ToMM(bb.GetWidth()), pcbnew.ToMM(bb.GetHeight())),
    }


BOARDS = {
    "two_layer_small": two_layer_small,
    "thirty_findings": thirty_findings,
    "strip": strip,
    "fan_sym": lambda: fan(20),
    "fan_asym": lambda: fan(10),
    "plane_slot": lambda: plane_with(True),
    "plane_plain": lambda: plane_with(False),
    "tracks_only": tracks_only,
}

if __name__ == "__main__":
    # Names as arguments rebuild only those boards (new uuids change the files).
    for name in sys.argv[1:] or list(BOARDS):
        make = BOARDS[name]
        path = name + ".kicad_pcb"
        pcbnew.SaveBoard(path, make())
        print(name, counts(pcbnew.LoadBoard(path)))
        for f in pcbnew.LoadBoard(path).GetFootprints():
            p = [(q.GetNumber(), round(pcbnew.ToMM(q.GetPosition().x), 6),
                  round(pcbnew.ToMM(q.GetPosition().y), 6)) for q in f.Pads()]
            if name == "two_layer_small":
                print("  ", f.GetReference(), f.GetLayerName(), f.GetOrientationDegrees(), p)
