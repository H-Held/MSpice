# 032 - Summary

- Result: done. New crate `lohuwika-layout`: own s-expression reader for the
  saved KiCad 10 board (`.kicad_pcb`, no KiCad at run time), board model
  (footprints, pads with absolute position, tracks, arcs, vias, zones,
  copper layers, Edge.Cuts box), config `lohuwika-layout.toml` (entries,
  groups, `same_percent`), byte-identical JSON, SHA-256 of board and config,
  baseline save and compare with trend per value, `--detail summary|full`.
  Tool `info`. CLI `lohuwika layout <tool> <board> [options]`, recorded by
  `--trace` as tool `layout <tool>`. Docs `docs/api/layout.md`.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`387fa1f`),
  replaced by this summary.

## Decisions and assumptions (2026-12-09)

- E0701 limit `version >= 20250000`: KiCad 9.0 writes 20241229, KiCad
  10.0.8 writes 20260206 (checked with `pcbnew` 10.0.8). Syntax errors also
  give E0701, with the line.
- KiCad 10 writes nets only by name (`(net "VCC")`), no net table.
- Pad position = footprint position + rotate(local, footprint angle),
  `x' = x cos a + y sin a`, `y' = -x sin a + y cos a`; back side already
  mirrored in the file. Checked against `pcbnew` for 0, 30, 90, -120 deg,
  front and back.
- Board size = box of Edge.Cuts centre lines (KiCad's own box adds the line
  width).
- `info` findings: pad with a number, no net, not `np_thru_hole`.
- `info` values have no better/worse direction: trend `changed` beyond
  `same_percent`; list entries only on one side: `new` / `gone`. Lists are
  matched by `name`, `ref` or `item`; zones are named `net@layers`.
- `board` and `config` in the JSON are file names only (no local paths in
  baselines).
- Extra codes: E0705 config not readable or invalid, E0706 unknown tool,
  E0707 baseline not valid JSON, E0708 baseline not writable. E0703 also for
  unknown group and unknown group member.
- Config parser: `lohuwika-libformat::toml` (line numbers for E0702).
- Geometry through `lohuwika-math` (`sin`, `cos`, `atan`), own `atan2` and
  `sqrt` distance: same bits on Windows and Linux.
- Own SHA-256 (FIPS vectors) instead of a new crate.
- `--save-baseline` always saves the full answer without compare fields.

## Rejected approaches

- KiCad library or `kicad-cli` at run time: licence and build size.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `387fa1f`) | 764 passed, 0 failed, 4 ignored |
| fmt + clippy `-D warnings` (Docker `rust:1.100-slim-bookworm`) | clean |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |
| CI run 48296674454 (`387fa1f`) | ubuntu-latest, windows-latest (fmt, clippy, all tests), cargo deny: success |

Eval map:

| Check | Test |
|---|---|
| C1 | `c1_counts_equal_the_hand_counts`, `c1_track_lengths_and_zone_area_equal_kicad` (`tests/info.rs`), `c1_info_json_through_the_binary` (`lohuwika-cli/tests/layout_cli.rs`) |
| C2 | `c2_kicad6_board_is_rejected`, `c2_other_files_are_not_boards` |
| C3 | `c3_unknown_tokens_are_skipped` |
| C4 | `c4_group_limits_the_entries`, `c4_default_config_next_to_the_board`, `c4_unknown_group` (`tests/config_baseline.rs`) |
| C5 | `c5_unknown_key_names_file_and_line` |
| C6 | `c6_unknown_names` |
| C7 | `c7_same_input_gives_byte_identical_json_equal_to_the_golden_file` |
| C8 | `c8_unfixed_float_format_would_be_caught` |
| C9 | `c9_baseline_compare_after_moving_a_footprint`, `c9_new_and_gone_entries_and_same_percent`, `c9_group_baseline_has_its_own_file` |
| C10 | `c10_compare_without_baseline` |
| C11 | `c11_missing_board_file` |
| C12 | `c12_summary_shortens_lists_to_10` |
| C13 | `c13_full_keeps_all_30` |

Fixtures are made with KiCad 10.0.8 `pcbnew`
(`crates/lohuwika-layout/tests/fixtures/make_fixtures.py`); reference values
from KiCad in the fixture `README.md`. `tests/doc.rs` checks that
`docs/api/layout.md` names every error code of the source.

## Test changes

None.

## Open points

- 033 to 036 add tools to `TOOLS` and give their values a direction
  (`better`/`worse`).
- LoHuWiKa#042 wraps `lohuwika layout` for MCP.
