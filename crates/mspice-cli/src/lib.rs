// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! `mspice` command line front end (port of `engine/apps/cli`), callable in-process.
//!
//! Commands: `run [-o file] [--fixed-step] <netlist>`, `layout <tool> <board>`, `--version`,
//! `--help`. Exit codes:
//! [`EXIT_OK`] (0), [`EXIT_INPUT`] (1: netlist or simulation error), [`EXIT_USAGE`] (2).
//!
//! ```
//! let mut out = Vec::new();
//! let mut err = Vec::new();
//! let code = mspice_cli::run(&["--version".to_owned()], &mut out, &mut err);
//! assert_eq!(code, 0);
//! assert_eq!(String::from_utf8(out).unwrap(), "MSpice 0.1.0-dev\n");
//! ```

mod csv;
mod layout_cmd;

use std::fs::File;
use std::io::{BufWriter, Write};

use mspice_spice::import::{build_simulation, ImportOptions};
use mspice_spice::netlist::{load_spice_file, FlattenOptions, ReadOptions};

pub use csv::{format_g10, write_csv};

/// Success.
pub const EXIT_OK: i32 = 0;
/// Netlist error or failed simulation.
pub const EXIT_INPUT: i32 = 1;
/// Invalid command line.
pub const EXIT_USAGE: i32 = 2;

const USAGE_TEXT: &str = "Usage:
  mspice run [options] <netlist>   simulate a SPICE netlist (.tran) and print CSV
  mspice layout <tool> <board.kicad_pcb> [options]
                                   analyse a saved KiCad 10 board (tools: info)
  mspice --version                 print the version
  mspice --help                    print this help

Options of run:
  -o, --output <file>   write the CSV to <file> instead of standard output
  --fixed-step          fixed steps of the .tran maximum step instead of adaptive steps

Options of layout (docs/api/layout.md):
  --config <file>       config file (default: mspice-layout.toml next to the board)
  --group <name>        only the entries of this config group
  --json                one JSON object instead of text
  --detail full|summary full (default) or totals, findings and the worst 10 entries
  --save-baseline       save the result as baseline next to the board
  --compare             compare with the saved baseline

Exit codes: 0 success, 1 netlist or simulation error, 2 invalid command line.
layout: 0 run ok (findings are not errors), 1 input or config error, 2 invalid
command line or --compare without baseline.
";

/// Banner and usage text on `out` (no arguments, `--help`, `-h`).
fn usage(out: &mut dyn Write, version: &str) -> i32 {
    let _ = write!(
        out,
        "MSpice {version} - transient circuit simulator\n\n{USAGE_TEXT}"
    );
    EXIT_OK
}

/// Run the command line tool on `args` (without the program name). Standard output goes to
/// `out`, diagnostics to `err`; returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let version = mspice_core::version::version();
    match args {
        [] => usage(out, version),
        [a] if a == "--help" || a == "-h" => usage(out, version),
        [a] if a == "--version" => {
            let _ = writeln!(out, "MSpice {version}");
            EXIT_OK
        }
        [cmd, rest @ ..] if cmd == "run" => run_command(rest, out, err),
        [cmd, rest @ ..] if cmd == "layout" => layout_cmd::layout_command(rest, out, err),
        [cmd, ..] => usage_error(err, &format!("unknown command '{cmd}'")),
    }
}

/// Usage error: message plus a hint, exit code 2.
pub(crate) fn usage_error(err: &mut dyn Write, msg: &str) -> i32 {
    let _ = writeln!(err, "mspice: error: {msg}");
    let _ = writeln!(err, "Run 'mspice --help' for usage.");
    EXIT_USAGE
}

/// The `run` command.
fn run_command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut netlist = String::new();
    let mut output = String::new();
    let mut opt = ImportOptions::default();
    let mut k = 0;
    while k < args.len() {
        let a = args[k].as_str();
        if a == "-o" || a == "--output" {
            k += 1;
            match args.get(k) {
                Some(file) => output = file.clone(),
                None => return usage_error(err, &format!("option {a} needs a file name")),
            }
        } else if a == "--fixed-step" {
            opt.adaptive = false;
        } else if a.starts_with('-') {
            return usage_error(err, &format!("unknown option '{a}'"));
        } else if netlist.is_empty() {
            netlist = a.to_owned();
        } else {
            return usage_error(err, "more than one netlist given");
        }
        k += 1;
    }
    if netlist.is_empty() {
        return usage_error(err, "run needs a netlist file");
    }

    if File::open(&netlist).is_err() {
        let _ = writeln!(err, "mspice: error: cannot read '{netlist}'");
        return EXIT_INPUT;
    }
    let flat = load_spice_file(
        &netlist,
        &ReadOptions::default(),
        &FlattenOptions::default(),
    );
    let simulation = match build_simulation(&flat, &opt) {
        Ok(s) => s,
        Err(e) => {
            for d in e.diagnostics() {
                let _ = writeln!(err, "{}", d.format());
            }
            return EXIT_INPUT;
        }
    };
    for w in &simulation.warnings {
        let _ = writeln!(err, "{}", w.format_with("warning"));
    }

    let result = match simulation.circuit.run(&simulation.settings) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(err, "{netlist}: error: simulation failed: {}", e.message());
            return EXIT_INPUT;
        }
    };
    if output.is_empty() {
        // Like the C++ tool, a failing standard output is not checked.
        let _ = write_csv(&result, simulation.start, out);
        return EXIT_OK;
    }
    let written = File::create(&output).and_then(|f| {
        let mut w = BufWriter::new(f);
        write_csv(&result, simulation.start, &mut w)?;
        w.flush()
    });
    match written {
        Ok(()) => EXIT_OK,
        Err(_) => {
            let _ = writeln!(err, "mspice: error: cannot write '{output}'");
            EXIT_INPUT
        }
    }
}
