# 002 - Summary

- Result: done. `rust` is the new `dev` and `main`. `dev` merged into
  `rust` and into `main` with `--no-ff` on 2026-12-02. No tag.
- Merged into: `dev`, `rust`, `main`
- Version impact: X
- Last complete progress: no ticket branch and no `PROGRESS.md`. See
  [rd.md](rd.md#decisions-and-assumptions).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-01 | Takeover on `main` before the release accepted, option A | [decision](../../../decisions/closed/2026-12-01-002-early-takeover.md) |
| 2026-12-02 | Changes to protected files accepted | Henry's review |
| 2026-12-02 | Red Linux golden test accepted for the takeover | Henry's acceptance of LoHuWiKa#001 |
| 2026-12-02 | Merge `dev` into `rust` once, so all three branches are equal | Henry's order ("4 b"), exception from R6 |
| 2026-12-02 | Push of `dev`, `rust` and `main` released | Henry's order |

## Rejected approaches

- Leave `rust` frozen at `49d1984`: Henry chose the merge.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Windows GNU, MSYS2 linker, 2026-12-02, `f324ffa`) | 620 passed, 0 failed, 4 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | exit 0 |

## Test changes

None.

## Not verified, open points

- Linux CI: 4 golden cases still fail, see LoHuWiKa#001.
- R1 to R4 did not happen in the planned order, see rd.md.
