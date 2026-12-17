# 171 - Classic SPICE device bypassing in Newton iterations - Eval

## Setup

Run from repository root `MSpice`:

```powershell
cargo test -p lohuwika-core
cargo clippy -p lohuwika-core --all-targets -- -D warnings
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | Run unit test with `Settings::bypass = false` on a diode/MOSFET circuit | `device_bypasses == 0` and sample bytes match baseline bit-for-bit |
| C2 | R1, R2 | negative | Run existing golden test suite `cargo test -p lohuwika-core` with default settings | Exits 0, no golden case changes |
| C3 | R3 | positive | Run unit test with `Settings::bypass = true` on an idle/slowly-varying diode/MOSFET circuit | `device_bypasses > 0` and node voltages match `bypass = false` within `abs_tol + rel_tol * |v|` |
| C4 | R4 | negative | Run unit test with `Settings::bypass = true` on a fast-switching step (large terminal `dV`) and check `it == 0` | No device is bypassed on `it == 0` or when `dV > abs_tol + rel_tol * max(|v_old|, |v_new|)`; Newton converges accurately |
| C5 | R5 | positive | Run `cargo clippy -p lohuwika-core --all-targets -- -D warnings` | Exits 0 with zero warnings |

## Required tests

- `cargo test -p lohuwika-core`

## Done when

- All checks C1–C5 and required tests pass, no out-of-scope file changed.
