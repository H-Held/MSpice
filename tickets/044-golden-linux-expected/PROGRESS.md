# 044 - Progress

Updated: 2026-12-08 14:30 UTC

## State

Code done on `ticket/044-golden-linux-expected` with the ceilings of R1.
Golden test on Linux still fails: the two BJT cases are far above their
ceiling 6e-9. Ceiling not raised (rd assumption). Waiting for
decision 2026-12-08-044 on `dev`.

## Next step

Henry answers the decision. Then set the BJT ceilings, run all tests, CI on
the branch (C6), `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-08: `compare_csv` gets a `limit` parameter (1e-9 for all normal
  cases, as before). A listed case is checked with its ceiling over **all**
  samples; the largest error must be above 1e-9.
- 2026-12-08: the R1 values "measured 2026-12-08" are the error at the
  **first** sample above 1e-9 (that is what the old test printed). The
  largest error over all samples is higher for the BJT cases (table below).
  First-sample values here equal Henry's WSL values bit for bit, so the
  largest values are very likely the same there.
- 2026-12-08: list `LINUX_EXPECTED` is empty on other systems
  (`cfg(not(target_os = "linux"))`), so Windows and macOS keep 1e-9 for all
  73 cases (R3).

Measured on Linux (i7-9850H, Rust 1.97.0, release):

| Case | first sample above 1e-9 | largest over all samples | ceiling R1 |
|---|---|---|---|
| `correctness_led_ladder1` | 4.255e-7 | 4.255e-7 | 5e-7 (passes) |
| `correctness_led_ladder6` | 4.255e-7 | 4.255e-7 | 5e-7 (passes) |
| `solver_bjt_no_charge_params` | 5.013e-9 | 3.392e-6 | 6e-9 (fails) |
| `solver_bjt_params_inverter` | 5.013e-9 | 3.392e-6 | 6e-9 (fails) |

## Ideas

## Rejected approaches

- Check only the first deviating sample: hides any larger error later in the
  waveform; not a strict check.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p mspice-core --test golden` (base `dev`) | 69/73, 4 differ (first-sample values above) |
| same, branch | 69/73, 2 listed; BJT cases fail at 8.71e-9 > 6e-9 |
| C2: ceiling of `correctness_led_ladder1` 4e-7 (temp) | fails, names the case and 4.255e-7 |
| C3: `correctness_led_ladder1.csv` replaced by the Linux result (temp) | fails with `golden case correctness_led_ladder1 now matches; remove it from the Linux list (MSpice#044)` |
| C4: `sim_rc_fixed.csv` one value off by 1e-8 (temp) | fails as before: `sim_rc_fixed: sample t=0.00004 got 0e0, reference 1e-8 (rel 1e0)` |
| edge case: unknown name in the list (temp) | `unknown case no_such_case in Linux list` |
| `cargo clippy -p mspice-core --tests -- -D warnings -A clippy::needless_range_loop`, Linux and `--target x86_64-pc-windows-gnu`; `cargo fmt --check` | exit 0. Local clippy 1.97 reports 4 `needless_range_loop` in `transient.rs` also on base (CI pins 1.100) |

## Test changes

- TC-044-1: Linux list of the 4 known golden deviations (R1, R2), comment at
  `LINUX_EXPECTED`. Evidence: decision 2026-12-01-001, Henry 2026-12-08.
  Ceilings of the BJT cases open (decision 2026-12-08-044).

## Open problems

- BJT ceilings (decision 2026-12-08-044).
- C5 (Windows GNU run) and C6 (CI) not run yet.
