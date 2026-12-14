# LoHuWiKa

LoHuWiKa is a circuit simulator for transient analysis of board-level
electronics. It runs from the command line on Windows and Linux and comes
with an open part library format that people and language models can extend.

> Status: early. The engine was taken over from an internal research project
> in C++ and has been rewritten in Rust ([migration](docs/RUST_MIGRATION.md)).
> Interfaces and file formats will change before version 1.0.

## What is in this repository

| Folder | Content |
|---|---|
| [crates/](crates/) | Rust workspace: simulator core, SPICE front end, the `lohuwika` command line tool and the library validator `lohuwika-libcheck` |
| [library/](library/) | Part library format, generic parts, load models, guides |
| [engine-golden/](engine-golden/) | Reference outputs of the former C++ engine and the benchmark comparison |
| [docs/](docs/) | Design notes, [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md), [tasks](docs/TASKS.md), [open questions](docs/OPEN_QUESTIONS.md), [versioning](docs/VERSIONING.md), [product plan](docs/PRODUCT_PLAN.md), [workflow](docs/WORKFLOW.md), [testing](docs/TESTING.md) |
| [tickets/](tickets/) | Ticket board and tickets. Valid only on `dev` |
| [decisions/](decisions/) | Open and closed decisions. Valid only on `dev` |

Related repositories: [lohuwika-studio](https://github.com/H-Held/lohuwika-studio) (GUI, planned),
[lohuwika-emu](https://github.com/H-Held/lohuwika-emu) (firmware in the loop, planned).

## Building

Requirements: a stable Rust toolchain (1.80 or newer, from [rustup](https://rustup.rs/))
on Windows or Linux (macOS should work but is not tested in CI).

```sh
cargo build --release
cargo test --workspace
target/release/lohuwika run circuit.cir -o circuit.csv
target/release/lohuwika-libcheck check library/
```

The short alias `lhw` runs the same tool. Früher MSpice; der alte Befehl `mspice` funktioniert weiter. <!-- alter-name-fallback -->

Details, the command line usage and the supported netlist subset are in
[crates/README.md](crates/README.md).

## Contributing

Bug reports, ideas and pull requests are welcome. Please read
[CONTRIBUTING.md](CONTRIBUTING.md) first; every commit needs a
`Signed-off-by` line (`git commit -s`).

New parts are especially welcome. The library guide explains how to describe a
part from its datasheet and how to check it before you open a pull request.

## Licence

The code is licensed under the Apache License 2.0 with the Commons Clause
condition: you may use, modify and redistribute it, also inside a company, but
you may not sell LoHuWiKa itself or a service whose value comes substantially
from it. See [LICENSE](LICENSE).

Part models in `library/parts` are licensed under CC BY 4.0 unless the file
states otherwise.

The software is provided "as is", without warranty of any kind. The authors
accept no liability for damage resulting from its use, including damage to
hardware built from simulation results.

LoHuWiKa is not affiliated with Cadence (PSpice), Synopsys (HSPICE) or Analog
Devices (LTspice). Product names are trademarks of their respective owners
and are used only to describe compatibility.
