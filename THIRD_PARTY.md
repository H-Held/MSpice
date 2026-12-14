# Third-party components

LoHuWiKa is written in Rust. The engine crates (`lohuwika-core`, `lohuwika-spice`,
`lohuwika-cli`) have no third-party dependencies. The library crates use the
crates below; `cargo deny check` enforces the licence allowlist in
[deny.toml](deny.toml).

## Rust crates (lohuwika-libformat, lohuwika-libcheck)

Direct dependencies:

| Crate | Version | Licence | How it is used |
|---|---|---|---|
| toml_edit | 0.22.27 | MIT OR Apache-2.0 | Parses TOML for the library validator (`lohuwika-libformat`, default features off, `parse` only). |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | Dev-dependency of the tests only: reads the JSON output of the tool. |

Transitive dependencies of the two direct dependencies:

| Crate | Version | Licence |
|---|---|---|
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 |
| winnow | 0.7.15 | MIT |
| indexmap | 2.14.2 | Apache-2.0 OR MIT |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| equivalent | 1.0.3 | Apache-2.0 OR MIT |
| serde_core | 1.0.229 | MIT OR Apache-2.0 |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| memchr | 2.8.3 | Unlicense OR MIT |
| zmij | 1.0.23 | MIT |

The former C++ implementation used toml++ (MIT) and could optionally link
SuiteSparse KLU (LGPL-2.1-or-later) dynamically. Both were removed with the
C++ code in phase R4 of the [Rust migration](docs/RUST_MIGRATION.md).
