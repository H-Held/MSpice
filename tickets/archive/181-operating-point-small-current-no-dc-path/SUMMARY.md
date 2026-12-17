# 181 - Summary

- Result: done. The check of 179 no longer needs 1 kV. It looks at nodes where current
  sources could explain the voltage across the helper conductance: 0.5 nA into 10 pF starts
  at 0 V with the warning, not at 500 V.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `ad2b78d`, `tickets/181-operating-point-small-current-no-dc-path/PROGRESS.md`

## How it works

- `fed_nodes`: net current of I sources and behavioural or controlled current sources (B, G)
  into each node, at the operating point. Doubtful when it points the same way as the
  voltage and is at least half the helper current (1e-12 S), and the node is above 1 mV.
- Then the second solve of 180 (1e-11 S, step 1e12 s): such a node that moves by more than
  10 % has no DC path. The limit of 179 (1 kV, 10 times the sources) is gone.
- Leakage of junctions is no current source: nodes between blocking diodes stay.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `small_currents_into_capacitors_start_from_zero`, 8 circuits incl. 5 pA under a 12 V supply, B and G sources, both solvers; on `45c4e32` 500 V |
| C2 | pass: `op_of_a_small_current_into_a_capacitor_is_an_error` |
| C3, C4 | pass: `leakage_nodes_and_high_resistances_keep_their_operating_point` (diodes at 325 V, off MOSFET, 1 GOhm, 10 MOhm, capacitors in series) |
| C5 | pass: golden tests; suite50 50 of 50 byte-identical to `59d82dd`; 58 netlists of a user project pass, run time +0.8 % (noise, 8 parallel runs) |

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-17 | Current sources decide which nodes are checked, not a voltage limit | Leakage nodes have no current source; 179 missed 5 pA below a 12 V supply |
| 2026-12-17 | Pin drivers (`drive`) not counted | Norton source with its own resistor, always a DC path |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux container, Chromium) | 1608 passed, 0 failed, 14 ignored |
| fmt, clippy `-D warnings` | pass |

## Test changes

None. New tests only.

## Not verified, open points

- Windows: only by CI.
- Found, not fixed: `V1 s 0 325`, `D1 x s ds` (`is=1e-7`), `C1 x 0 10p` finds no operating
  point (Newton), also on `45c4e32` and before 179. Same with `is=1e-9`. Like 169.
- A node with more than about 100 parts with GMIN moves less than 10 % and is not found.
