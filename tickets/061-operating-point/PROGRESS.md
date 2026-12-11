# 061 - Progress

Updated: 2026-12-11 08:40 UTC

## State

Lock set. Base `6e68fea`. Design below; engine work next.

## Next step

Engine: share the operating point code of the transient start; `Circuit::operating_point`.

## Decisions and assumptions

- 2026-12-11: the engine has no gmin or source stepping. The transient start
  always uses pseudo-transient continuation (backward-Euler steps at frozen
  t = 0, h from 1e-9 to 1e6). `.op` uses exactly this code (R4: same values,
  bit for bit). R3 notice: a direct Newton solve is tried first; only if it
  fails: `notice: op converged with pseudo-transient continuation`. Eval C5
  names "gmin stepping"; the aid is named as it is.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
