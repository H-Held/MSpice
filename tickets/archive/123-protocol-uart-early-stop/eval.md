# 123 - Protocol draft: multi-byte `uart` input after an early stop - Eval

## Setup

None.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | read section 7 "Speculative inputs" | per-byte rule and resend rule present |
| C2 | R1 | negative | rule text for a message fully before `t_e` | nothing discarded |
| C3 | R2 | positive | section 11 | example with 3 bytes, cut after byte 1 |
| C4 | R3 | positive | change list | entry present |

## Required tests

- Doc tests of the protocol draft, if any; otherwise none.

## Done when

- All checks pass.
