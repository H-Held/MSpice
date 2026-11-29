# Third-party components

| Component | Licence | How it is used |
|---|---|---|
| SuiteSparse KLU (optional) | LGPL-2.1-or-later | Not included. Linked dynamically only when built with `-DMSPICE_USE_KLU=ON`. |

## Rust crates (mspice-libformat, mspice-libcheck)

Direct dependencies:

| Crate | Version | Licence | How it is used |
|---|---|---|---|
| toml_edit | 0.22.27 | MIT OR Apache-2.0 | Parses TOML for the library validator (`mspice-libformat`, default features off, `parse` only). |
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
