# Changelog

Style: Keep a Changelog. Every entry ends with its version impact: `(X)`, `(Y)`
or `(Z)`. Rules: [docs/WORKFLOW.md](docs/WORKFLOW.md#versions).

## [Unreleased]

### Changed

- Engine, SPICE import, CLI and library validator rewritten in Rust. The C++
  engine and validator are removed. (X)

### Fixed

- CLI golden test expects the platform path separator (TC-001-1). (Z)
- `DoubleDouble::pow` of a negative base with an integer exponent gives the
  signed power like `f64::powf`, not NaN. (Z)
- LTE statistics output in English: `LTE-limit`. (Z)
- CI builds clippy, tests and the library check with `--locked`. (Z)

### Added

- New crate `mspice-math`: `exp`, `ln`, `ln_1p`, `powf`, `sin`, `cos`,
  `atan`, `tanh`, `sinh`, `cosh`, `cbrt` with the same result bits on every
  system and CPU (no FMA, no runtime path). Not used by the engine yet
  (MSpice#009). (Y)
- Co-simulation protocol draft (version 0) in `docs/protocol/DRAFT.md`:
  transport, framing, handshake, time model, 13 messages, error codes. Draft
  only, may still change. (Z)
- Shared agent workflow, product plan, ticket and decision system. (Z)
