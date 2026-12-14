# 030 - Periodic steady state by shooting - Eval

## Setup

Windows GNU: linker as in [TESTING.md](../../docs/TESTING.md). Circuits `buck.cir`, `dc.cir`, `growing.cir` from `crates/lohuwika-cli/tests/data/steady/` (LoHuWiKa#018).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1,R2 | positive | `lohuwika run --shoot 1e-5 buck.cir` | exit 0; residual <= 1 |
| C2 | R1 | negative | `--shoot 0` | `error[E0362]: shooting: period must be > 0`, exit 1 |
| C3 | R1 | negative | `--shoot auto` without `--steady` | `error[E0361]: --shoot auto needs --steady <probe>` |
| C4 | R2 | negative | `--shoot-iter 1` on `buck.cir` | `error[E0360]: shooting: no convergence after 1 iterations, residual ...` |
| C5 | R2 | positive | `dc.cir` | converges in <= 2 iterations |
| C6 | R3 | positive | Compare with long transient (20 periods past settling) | at 20 sample points of the last period within `reltol` 1e-3 / `abstol` 1e-6 |
| C7 | R3 | negative | `growing.cir` (no periodic solution) | `E0360` or `E0363`, exit 1, no CSV |
| C8 | R4 | positive | API test | `phi` is n x n, `phi * dx` matches finite-difference response within 1e-3 relative |
| C9 | R4 | negative | API with period 0 | `E0362` |
| C10 | R5 | positive | Runtime vs long transient | recorded in `SUMMARY.md`; shooting wall time <= long run time |
| C11 | R5 | negative | Period 10 % wrong (1.1e-5) | residual reported > tolerance or `E0360`; no silent success |

## Required tests

- `shoot030_c01` ... `shoot030_c11` in `crates/lohuwika-cli/tests/shooting.rs`; golden tests.

## Done when

- All checks pass; fmt, clippy, deny, libcheck commands pass. E-codes explained and tested.
