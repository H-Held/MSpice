# 140 - KiCad DRC tests: parallel first start of kicad-cli fails - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `HOME=$(mktemp -d) cargo test -p mspice-route --release --locked --test kicad_drc -- --ignored` (KiCad 10) | 4 passed |
| C2 | R1 | negative | same on base (without the lock) | at least one test fails with `error 17: File exists` (race; repeat up to 5 times) |
| C3 | R1 | positive | `kicad-drc` CI job on the branch | green |
| C4 | R2 | negative | `git diff <base>..HEAD -- crates/mspice-route/tests/kicad_drc.rs` | empty |

## Required tests

- `kicad_drc` (ignored set), fast run of `mspice-route`.

## Done when

- All checks pass.
