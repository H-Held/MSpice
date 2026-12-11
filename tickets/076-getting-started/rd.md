# 076 - Getting started guide

- Status: in-progress
- Difficulty: easy (docs only, every command tested)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/076-getting-started
- Merge into: dev
- Needs: none
- Related: 059 (examples), 054–056 (CI pack), 077 (downloads), 073 (website links it), studio#015
- Decision: none
- Version impact: Z

## Goal

A new user gets from download to first own simulation and first CI run in
15 minutes, without asking anyone.

## Requirements

- R1: `docs/GETTING_STARTED.md`: install (archive of 077, or `cargo build`),
  first run of `examples/rc-lowpass`, read the CSV, change a value, add
  `.meas`/`.check` (054), run in GitHub Actions (056), open result in Studio
  (studio#008, studio#015). Windows (PowerShell) and Linux commands.
- R2: Every command in the guide is run by a test (`docs_commands` test or
  script) that extracts fenced blocks marked `sh` and `powershell` for the
  current OS and runs them in a temp folder.
- R3: Sections for features not yet on `dev` at merge time are left out
  (no "coming soon" text); each later ticket adds its section.
- R4: README "Getting started" link at the top.

## Edge cases and errors

- Guide command fails: test fails and prints the block and its output.

## Affected areas

- `docs/GETTING_STARTED.md` (new), `README.md`, test or script for R2.

## Out of scope

- Studio user manual. Translations.

## Decisions and assumptions

- 2026-12-09: English only (repo rule) (assumed).
