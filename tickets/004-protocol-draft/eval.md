# 004 - Protocol draft - Eval

## Setup

Python 3 (only standard library) for link, JSON and table checks. Scripts are
temporary and not committed.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | read the transport and framing sections | all 3 transports, both encodings, byte order, maximum frame size in bytes and timeouts in ms are defined |
| C2 | R1 | negative | look up a frame one byte over the maximum | exactly one error code, text and connection state apply |
| C3 | R2 | positive | work through an example with overlapping versions | exactly one version results; capabilities and target list are included |
| C4 | R2 | negative | work through an example without a common version | exact error code and text with both ranges |
| C5 | R3 | positive | work through an example: `advance`, event before the horizon, `stopped` | every time value follows from the rules |
| C6 | R3 | negative | work through an event before the start of the granted horizon | exact error code and text; accepted time unchanged |
| C7 | R4 | positive | script: parse every valid JSON example and compare its fields with the field tables | all 13 messages exist, all examples parse, all required fields exist |
| C8 | R4 | negative | same script on a temporary copy with one required field missing from an example | script fails, names message and field |
| C9 | R5 | positive | compare the error list with R5 | all 6 errors have a unique code, exact text, connection state and example |
| C10 | R5 | negative | check the invalid examples or event sequences against the rules | each violates exactly the rule of its error |
| C11 | R6 | positive | script: check all relative links in `docs/protocol/`; `git diff --name-only origin/dev...HEAD` | all links exist, draft is marked, only docs and ticket files changed |
| C12 | R6 | negative | same link script on a temporary copy with a deliberately broken link | script fails, names the link |

## Required tests

- All fast tests. No further tests: documentation only.

## Done when

- All checks and required tests pass. SIL-00 is still open.
