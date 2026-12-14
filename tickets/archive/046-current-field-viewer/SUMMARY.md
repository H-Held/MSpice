# 046 - Summary

- Result: done. Tool `lohuwika layout field`: current flow on the board from
  the `dc` solution. Self-contained HTML viewer without network (potential
  as colour, current density arrows, click info, streamlines from pads and
  vias across layers), hotspots in the JSON (largest |J|, overloaded vias,
  necks), `--png <dir>` per layer (now `--png-dir`), `--ref-net`. Codes E0940 to E0942.
  Screenshot: [fan_asym-view.png](fan_asym-view.png).
- Merged into: `dev`
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`db0eb04`),
  replaced by this summary.

## Decisions and assumptions

- 2026-12-09: streamlines are computed in the browser on click (one
  implementation, no precomputed lines for every pad). Seeds along the pad
  edge in proportion to the current that crosses it (64 lines), so more
  lines go where more current goes (C5: 41 of 64 to branch 1 at 6.35 of
  10 A). Half-cell steps along J; at a track corner (step leaves the copper)
  the line moves to the neighbour cell with the largest flow. Through a via
  land the line goes on at the land on the layer that feeds the copper.
- 2026-12-09: viewer checks in a headless browser in `cargo test`
  (`LOHUWIKA_TEST_BROWSER`, else Chromium, Chrome or Edge); no skip: without
  a browser the tests fail with a message. CI runners have Chrome (Linux)
  and Chrome and Edge (Windows).
- 2026-12-09: reference net: 0 mV at its lowest solved voltage; default the
  first sink. E0941 (assumed) when the net exists but has no path to a sink;
  E0942 (assumed) for write errors of `--view` and `--png`.
- 2026-12-09: hotspot list of |J|: 10 spots at least 1 mm (and 2 cells)
  apart, else all 10 sit at one pad corner. Necks: connected areas above
  5 × median of the net (median of cells with current), one entry each.
- 2026-12-09: fixture `plane_slot` with a 24 mm slot (3 mm copper left at
  each end). A 14 mm slot gave 4.8 × median at the slot end, below the
  assumed factor 5.
- 2026-12-09: `--png` of `field` is a directory (one file per layer); for
  `dc` it stays a file.
- Arrows on a log scale by default (3 decades); linear arrows were too
  small away from the pads.

## Tests

CI run 48372030484: fmt + clippy + test on ubuntu-latest (Chrome) and
windows-latest (Chrome or Edge), the 17 field tests included; cargo deny:
success.


| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 816 passed, 4 ignored |
| `cargo test -p lohuwika-layout --test field` | 17 passed, about 2 s (Chromium) |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

Eval: C1 CSP and no request, page loads, layers listed; C2 every arrow of
the strip in +x, |J| 5.714 within 1 %; C3 manual: sign of `jx`, `jy`
flipped in the export, C2, C4, C5, C6 fail; C4 click in the strip middle:
|J| 5.714, 0°, V 2.4 mV, width 5 mm; C5 J1 10 A into the copper, lines to
all 4 pads, most to J2; C6 J3 of `tracks_only`: lines F.Cu, B.Cu, F.Cu to
J1; C7 both slot ends necks (96.9 A/mm², median 9.56); C8 no neck there
without the slot; C9 HTML and JSON byte-identical; C10 E0940. R8: unit
test of the size warning.

Runtime `field fan_asym --json --view` (release, median of 5): 333 ms.

## Test changes

- TC-046-1: `unknown_tool_is_an_error` expects `(tools: info, dc, field)`.

## Open points

- None of the assumptions: Henry confirmed a) to d) on 2026-12-09; e)
  became `--png-dir <dir>` (follow-up on `dev`, see `rd.md`).
- 037 (thermal) can show its temperature in this viewer.
