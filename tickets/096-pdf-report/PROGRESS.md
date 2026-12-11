# 096 - Progress

Updated: 2026-12-11 13:00 UTC

## State

Started. Design decided (below). Code not yet written.

## Next step

PDF writer with own stroke font, check sources, CLI `report`, watch.

## Decisions and assumptions

- 2026-12-11: PDF written by own code (no crate): PDF 1.7, uncompressed
  streams, own Type 3 stroke font (glyphs drawn by MSpice code), so the font
  is embedded and no font file with a foreign licence is shipped.
- 2026-12-11: Watching by polling (100 ms) only. File-event crate `notify` is
  CC0-1.0, not in the `deny.toml` allowlist.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
