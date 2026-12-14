# 138 - Summary

- Result: done. CLI `version_line` checks the pre-release with the rule of
  core `version_form` (SemVer 2.0.0: dot-separated non-empty identifiers of
  `[0-9A-Za-z-]`). Test code only.
- Merge into: `dev` (by the main session; it also archives, removes `LOCK.md`,
  updates board and index)
- Version impact: none (CHANGELOG entry `(none)`)
- Base commit: `abc8eaf`. No `PROGRESS.md` was kept (short ticket, one session).

## Requirements

| Req | Result |
|---|---|
| R1 | pass: both checkers use the same split at the first `-`, same number rule, same identifier rule; same case list (`1.0.0-rc-1`, `1.2.3-rc.1` ok; `0.1.0-a..b`, `0.1.0-dev.`, `0.1.0-` rejected) in both files |
| R2 | pass: see C1, C2 |

## Eval checks

| # | Kind | Result |
|---|---|---|
| C1 | positive | pass: `1.0.0-rc-1`, `1.2.3-rc.1` accepted in `c3_wrong_version_lines_fail` (CLI) and `version_form_accepts_releases_and_pre_releases` (core) |
| C2 | negative | pass: CLI `not x.y.z[-pre]: "0.1.0-a..b"`, `not x.y.z[-pre]: "0.1.0-dev."`; core `bad pre-release: "0.1.0-a..b"`, `bad pre-release: "0.1.0-dev."`. Old helper on `dev`: `1.0.0-rc-1` gave `Err("not x.y.z[-pre]: \"1.0.0-rc-1\"")`, `0.1.0-a..b` gave `Ok(())` (seen 2026-12-14) |
| C3 | positive | pass: see Tests |

## Tests

| Command | Result |
|---|---|
| `cargo test --release -p lohuwika-cli --test version` | 11 passed, 0 failed |
| `cargo test --release -p lohuwika-core --test core_version` | 3 passed, 0 failed |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 1250 passed, 0 failed, 4 ignored |
| `cargo test --release --locked -p lohuwika-cli -p lohuwika-core -- speed_medium` | 5 passed, 0 failed |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker `rust:1.100`) | pass |

Not run: slow tests, `cargo deny` (no dependency change), library check (no
library change). Not verified: Windows, macOS (CI).

## Test changes

- TC-138-1: `version_line` helper and new cases (CLI), new cases (core). Row
  in `docs/TEST_CHANGES.md`, comment at `version_line`, commit trailer
  `Test-Change: TC-138-1`. Board row "Test changes": for the merger (board on
  `dev` not touched here).

## Decisions

- 2026-12-14: CLI error text stays `not x.y.z[-pre]: "<v>"` for all form
  errors; core keeps `not x.y.z` / `bad pre-release`. Reason: no old expected
  text changes; ticket asks for the same rule, not the same text.
- 2026-12-14: no shared helper (out of scope, decision of 132): the two copies
  have the same structure and the same case list instead.
- 2026-12-14: `match` instead of `Option::is_none_or`: `rust-version = "1.80"`,
  `is_none_or` needs 1.82.

## Deviations

- `PROGRESS.md` not used; `docs/TASKS.md` unchanged (ticket has `Task: none`).
