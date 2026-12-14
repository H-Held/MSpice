# 001 - Summary

- Result: done. C++ engine and validator replaced by Rust (R0 to R4). Accepted
  by Henry on 2026-12-02 with one exception: 4 golden cases fail on Linux.
- Merged into: `rust`, `dev`, `main` (`49d1984` on 2026-11-30, see LoHuWiKa#002)
- Version impact: X
- Last complete progress: no ticket branch and no `PROGRESS.md`. The entry of
  2026-12-01 in [rd.md](rd.md#decisions-and-assumptions) replaces it.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-01 | Henry's AI fixed the CLI golden test without a lock (`218f4d0`, TC-001-1) | Henry's order. CI on Linux was red |
| 2026-12-02 | Henry overrides the teammate claim and accepts 001 himself | Henry's choice |
| 2026-12-02 | Linux golden test: option C, own maths functions on all platforms | [decision](../../../decisions/closed/2026-12-01-001-golden-linux.md) |

## Rejected approaches

- Option A (Linux reference files) and B (larger limit on Linux): Henry chose C.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Windows GNU, MSYS2 linker, 2026-12-02, `f324ffa`) | 620 passed, 0 failed, 4 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | exit 0 |

## Test changes

- TC-001-1, CLI golden test, see [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Not verified, open points

- Linux: 4 golden cases fail (`correctness_led_ladder1`, `correctness_led_ladder6`,
  both `solver_bjt_*`). Not run locally on Linux for this summary. Fix:
  LoHuWiKa#005 plus the engine ticket that switches to it.
- Benchmark of R4 not repeated for this acceptance.
