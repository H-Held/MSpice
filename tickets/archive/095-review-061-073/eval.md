# 095 - Review of 061 and 073: E1040 text, licence page - Eval

## Setup

`cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release --locked -p lohuwika-cli --test op c7_no_convergence_is_e1040` | text starts with `... did not converge (largest update ` and ends ` at node x)` |
| C2 | R1 | negative | `grep -rn "last residual" crates docs` | no hit |
| C3 | R2 | positive | `cargo test --release --locked -p lohuwika-cli --test site c7_licence_page_names_all_licences` | `GPL-3.0-or-later` in the eda row |
| C4 | R3 | positive | same test | exact Commons Clause sentence of R3 |
| C5 | R4 | negative | `grep -rn "LoHuWiKa is free to use" site` | no hit |
| C6 | R1-R4 | positive | `cargo test --workspace --release --locked` | all pass |

## Required tests

- `op`, `site` and all fast tests.

## Done when

- All checks pass.
