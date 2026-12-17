# 173 - Shooting with detected period (`--shoot auto`)

- Status: blocked
- Difficulty: medium (glue between two finished parts: period from #018 into shooting from #030, two error paths)
- Task: ENG-13
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/173-shooting-auto-period
- Merge into: dev
- Needs: LoHuWiKa#018 (`PatternReport` with `period_s` and `--steady <probe>` on `dev`), LoHuWiKa#030 (`--shoot <period_s>` and `ShootResult` on `dev`)
- Related: LoHuWiKa#031 (period cache)
- Decision: none
- Version impact: Y

## Goal

Shooting without knowing the period. User names a probe, engine finds the period
(#018) and starts shooting (#030) with it. Split from #030 on 2026-12-17.

## Requirements

- R1: CLI `lohuwika run --shoot auto --steady <probe> [--shoot-iter <n>] [--shoot-tol <rel>]`. Other `--steady` options of #018 keep their meaning.
- R2: Engine runs the transient with the #018 detection until the pattern on `<probe>` is settled, takes `period_s` from `PatternReport`, then runs shooting (#030) from the state at that time with this period.
- R3: Result equals `--shoot <period_s>` with the detected period: same `x0` within `shoot-tol`, same CSV rules as #030 R3. Header comment line `# shooting: period=<s> s (auto, probe <probe>)`.
- R4: stderr line `shooting: period <s> s detected on '<probe>' at t=<s> s` before the shooting starts.

## Edge cases and errors

Codes from the range E0360-E0369 of #030.

- `--shoot auto` without `--steady`: `error[E0361]: --shoot auto needs --steady <probe>`, exit 1, no CSV, no simulation started.
- Pattern does not settle before the end of `.tran`: `error[E0364]: shooting: no period detected on '<probe>' before t=<stop> s`, exit 1, no CSV.
- Probe not found: error of #018 unchanged (`E0320`).
- `--shoot <number>` without `auto`: behaviour of #030 unchanged, `--steady` not needed.

## Affected areas

- `crates/lohuwika-cli/src/lib.rs`: option `auto`, link to #018 result.
- `crates/lohuwika-core/src/shooting.rs` (#030): entry point with start state and period from #018, if needed.
- Explain texts for E0361, E0364; `CHANGELOG.md`; `docs/TASKS.md` row ENG-13.
- New: `crates/lohuwika-cli/tests/shooting_auto.rs`.

## Out of scope

- Period detection itself (#018), the shooting algorithm (#030), cache (#031).
- Free-running oscillators beyond what #018 detects.

## Decisions and assumptions

- 2026-12-17: split from #030, so that #030 starts without #018 (Henry, 2026-12-17).
- 2026-12-17: E0364 for "no period detected" (assumed). Next free code in the #030 range.
- 2026-12-17: test circuits from `crates/lohuwika-cli/tests/data/shooting/` (#030) and `steady/` (#018), no new ones (assumed).
