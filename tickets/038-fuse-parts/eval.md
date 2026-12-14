# 038 - Fuse parts - Eval

## Setup

`cargo build --release --locked --workspace`. Small netlists in
`crates/lohuwika-core/tests/fixtures/fuse_*.cir`: current source through fuse to ground.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R6 | positive | `lohuwika-libcheck` on `library/` | every family of R1 listed, 0 errors |
| C2 | R1 | negative | part with `rating_a = 23` for blade regular | `error E0920: rating 23 A not available for 'generic_fuse_blade_regular'; allowed: ...` |
| C3 | R2, R3 | positive | every part, every curve test point | blows inside the time window of each point |
| C4 | R3 | negative | temporary copy: halve `C_th` of one part | libcheck reports `error E0921` for that part |
| C5 | R2 | positive | blade regular 24 A at 1.0 × I_N, 1 h | does not blow |
| C6 | R2 | negative | same at 3.5 × I_N | blows; time inside window of that point |
| C7 | R4 | positive | 24 A blade at 1.35 × I_N, ambient 25 °C vs 85 °C | blows earlier at 85 °C |
| C8 | R5 | positive | C6 | log line `fuse F1 blew at t = <s> s, I = <A> A, T_element = <°C> °C`; current after event < 10⁻⁸ A |
| C9 | E0922 | negative | `rating_a = 0` | `error E0922: rating must be > 0` |

## Required tests

- all.

## Done when

- All checks pass on Windows and Linux. Sources of curve limits listed per family in the part files.
