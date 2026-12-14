# 136 - Summary

- Result: C5 checks the coupled/single ripple ratio against 0.625 +-10 %
  (0.5625 to 0.6875); formula check 0.625 +-2 % stays.
- Merged into: dev (2026-12-14)
- Version impact: none
- Last complete progress: this branch, no PROGRESS.md (one small commit).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-13 | Band 0.625 +-10 % | Henry, option C (`decisions/closed/2026-12-11-109-coupled-ripple-ratio.md`) |
| 2026-12-13 | Archived 109 `eval.md` unchanged | archive is history; the closed decision and this ticket record the new band |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test -p lohuwika-core --test inductor_types` | 15 passed, 0 failed |

## Test changes

| Test | Old | New | Reason |
|---|---|---|---|
| `c5_inverse_coupling_lowers_the_phase_ripple` | ratio in 0.375..=0.625 | ratio in 0.5625..=0.6875 | Henry's limit change (option C) |

## Not verified, open points

- None. Simulated ratio about 0.6247 (109 SUMMARY), now inside the band, not at its edge.
