#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
"""Images of the website (LoHuWiKa#073): example plots and social preview images.

Usage: python3 scripts/site_images.py <lohuwika binary>

- site/img/example-rc-lowpass.svg, example-buck.svg: waveforms of the examples
  (059), simulated with the given lohuwika binary.
- site/img/social-<repo>.png, 1280 x 640: social preview images (needs Pillow
  and the Noto Sans or DejaVu Sans font).

Run from the repository root after an example or the engine changed; commit
the results. Output is the same for the same input.
"""

import csv
import io
import math
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
IMG = os.path.join(ROOT, "site", "img")

W, H = 800, 360
LEFT, RIGHT, TOP, BOTTOM = 70, 20, 20, 50
COLOURS = ["#0b5cad", "#c2410c"]


def simulate(lohuwika, example):
    netlist = os.path.join(ROOT, "examples", example, "circuit.cir")
    out = subprocess.run(
        [lohuwika, "run", netlist], check=True, capture_output=True, text=True
    ).stdout
    rows = list(csv.reader(io.StringIO(out)))
    head, data = rows[0], [[float(x) for x in r] for r in rows[1:]]
    return {name: [r[k] for r in data] for k, name in enumerate(head)}


def nice_ticks(lo, hi, count=5):
    raw = (hi - lo) / count
    mag = 10 ** math.floor(math.log10(raw))
    step = next(mag * f for f in (1, 2, 2.5, 5, 10) if mag * f >= raw)
    ticks = []
    t = math.ceil(lo / step - 1e-9) * step
    while t <= hi + 1e-9 * step:
        ticks.append(round(t, 12))
        t += step
    return ticks


def fmt(v):
    return f"{v:g}"


def svg_plot(path, x, series, x_label, y_label, x_scale, y_range):
    """Line plot; series: list of (label, values). x_scale: factor for the x axis text."""
    x0, x1 = x[0], x[-1]
    y0, y1 = y_range
    pw, ph = W - LEFT - RIGHT, H - TOP - BOTTOM

    def px(v):
        return LEFT + (v - x0) / (x1 - x0) * pw

    def py(v):
        return TOP + (1 - (v - y0) / (y1 - y0)) * ph

    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" '
        f'viewBox="0 0 {W} {H}" font-family="sans-serif" font-size="13">',
        f'<rect width="{W}" height="{H}" fill="#ffffff"/>',
    ]
    for t in nice_ticks(x0 * x_scale, x1 * x_scale, 8):
        X = px(t / x_scale)
        out.append(f'<line x1="{X:.1f}" y1="{TOP}" x2="{X:.1f}" y2="{TOP + ph}" stroke="#e3e7ec"/>')
        out.append(f'<text x="{X:.1f}" y="{TOP + ph + 18}" text-anchor="middle" fill="#4a5360">{fmt(t)}</text>')
    for t in nice_ticks(y0, y1, 5):
        Y = py(t)
        out.append(f'<line x1="{LEFT}" y1="{Y:.1f}" x2="{LEFT + pw}" y2="{Y:.1f}" stroke="#e3e7ec"/>')
        out.append(f'<text x="{LEFT - 8}" y="{Y + 4:.1f}" text-anchor="end" fill="#4a5360">{fmt(t)}</text>')
    out.append(f'<rect x="{LEFT}" y="{TOP}" width="{pw}" height="{ph}" fill="none" stroke="#9aa4b1"/>')
    out.append(f'<text x="{LEFT + pw / 2}" y="{H - 8}" text-anchor="middle" fill="#1b1f24">{x_label}</text>')
    out.append(
        f'<text x="16" y="{TOP + ph / 2}" text-anchor="middle" fill="#1b1f24" '
        f'transform="rotate(-90 16 {TOP + ph / 2})">{y_label}</text>'
    )
    for k, (label, ys) in enumerate(series):
        # At most one point per pixel column: keep min and max of each column.
        cols = {}
        for xv, yv in zip(x, ys):
            c = int(px(xv))
            lo, hi = cols.get(c, (yv, yv))
            cols[c] = (min(lo, yv), max(hi, yv))
        pts = []
        for c in sorted(cols):
            lo, hi = cols[c]
            pts.append(f"{c},{py(lo):.1f}")
            if hi != lo:
                pts.append(f"{c},{py(hi):.1f}")
        out.append(
            f'<polyline points="{" ".join(pts)}" fill="none" stroke="{COLOURS[k]}" stroke-width="2"/>'
        )
    # Legend bottom right, on white.
    lw = 110 * len(series)
    lx0, ly = LEFT + pw - lw - 10, TOP + ph - 30
    out.append(f'<rect x="{lx0}" y="{ly}" width="{lw}" height="22" fill="#ffffff" stroke="#e3e7ec"/>')
    for k, (label, _) in enumerate(series):
        lx = lx0 + 8 + k * 110
        out.append(f'<line x1="{lx}" y1="{ly + 11}" x2="{lx + 24}" y2="{ly + 11}" stroke="{COLOURS[k]}" stroke-width="3"/>')
        out.append(f'<text x="{lx + 30}" y="{ly + 15}" fill="#1b1f24">{label}</text>')
    out.append("</svg>\n")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out))


def font(style):
    """Noto Sans or DejaVu Sans file of `style` (Bold, Regular)."""
    names = [f"NotoSans-{style}.ttf", "DejaVuSans-Bold.ttf" if style == "Bold" else "DejaVuSans.ttf"]
    for d in ("/usr/share/fonts/noto", "/usr/share/fonts/truetype/noto",
              "/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu"):
        for n in names:
            if os.path.exists(os.path.join(d, n)):
                return os.path.join(d, n)
    sys.exit(f"font {style} not found (Noto Sans or DejaVu Sans)")


def social(repo, title, tagline):
    from PIL import Image, ImageDraw, ImageFont

    bold = ImageFont.truetype(font("Bold"), 96)
    regular = ImageFont.truetype(font("Regular"), 40)
    img = Image.new("RGB", (1280, 640), "#0f2a47")
    d = ImageDraw.Draw(img)
    # Step response as decoration.
    pts = []
    for i in range(0, 1081, 4):
        t = i / 1080 * 6
        v = 0 if t < 1 else 1 - 2.718281828 ** -(t - 1)
        pts.append((100 + i, 560 - v * 150))
    d.line(pts, fill="#5aa9f0", width=6)
    d.text((100, 120), title, font=bold, fill="#ffffff")
    d.text((100, 260), tagline, font=regular, fill="#c9dcf0")
    img.save(os.path.join(IMG, f"social-{repo}.png"), optimize=True)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    lohuwika = sys.argv[1]
    os.makedirs(IMG, exist_ok=True)
    rc = simulate(lohuwika, "rc-lowpass")
    svg_plot(
        os.path.join(IMG, "example-rc-lowpass.svg"),
        rc["time"],
        [("v(in)", rc["v(in)"]), ("v(out)", rc["v(out)"])],
        "time / ms",
        "voltage / V",
        1e3,
        (0.0, 5.5),
    )
    buck = simulate(lohuwika, "buck-12v-to-5v")
    svg_plot(
        os.path.join(IMG, "example-buck.svg"),
        buck["time"],
        [("v(out)", buck["v(out)"])],
        "time / ms",
        "voltage / V",
        1e3,
        (0.0, math.ceil(max(buck["v(out)"]) * 1.1)),
    )
    social("LoHuWiKa", "LoHuWiKa", "Circuit simulation with checks and CI")
    social("lohuwika-studio", "LoHuWiKa Studio", "Simulate, inspect waveforms, edit parts")
    social("lohuwika-emu", "lohuwika-emu", "Firmware in the loop for LoHuWiKa")
    social("lohuwika-eda", "lohuwika-eda", "Schematic and board editor for LoHuWiKa")


if __name__ == "__main__":
    main()
