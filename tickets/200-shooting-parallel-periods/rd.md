# 200 - Shooting: perturbed periods in parallel

- Status: blocked
- Difficulty: hard (needs the shooting of 030)
- Task: none
- Requested by: Dennis (2026-12-18, performance order: resources, recording, parallel runs)
- Locked by: none
- Base: dev
- Branch: ticket/200-shooting-parallel-periods
- Merge into: dev
- Needs: 030
- Related: 030, 173, 062
- Decision: none
- Version impact: Z

## Goal

Shooting (030) needs the monodromy matrix: N periods with perturbed start values,
independent of each other. They can run on the workers of 062, one core each.

## Requirements

- R1: The perturbed periods of one shooting iteration run on `--jobs` workers; result bits equal to one worker.
- R2: Speed-up of the shooting phase at least 0.6 x workers for N >= 8 (assumed).

## Edge cases and errors

- N smaller than the workers: N workers.

## Affected areas

- shooting code of 030, `step_cmd.rs` runner.

## Out of scope

- GPU batch (see decision 201).

## Decisions and assumptions

- 2026-12-18: from the performance order (Dennis).
