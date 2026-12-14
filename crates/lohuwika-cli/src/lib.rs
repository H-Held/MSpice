// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `lohuwika` command line front end (port of `engine/apps/cli`), callable in-process.
//!
//! Commands: `run [-o file] [--fixed-step] <netlist>`, `--version`, `--help`. Exit codes:
//! [`EXIT_OK`] (0), [`EXIT_INPUT`] (1: netlist or simulation error), [`EXIT_USAGE`] (2).
//!
//! ```
//! let mut out = Vec::new();
//! let mut err = Vec::new();
//! let code = lohuwika_cli::run(&["--version".to_owned()], &mut out, &mut err);
//! assert_eq!(code, 0);
//! assert_eq!(String::from_utf8(out).unwrap(), "LoHuWiKa 0.1.0-dev\n");
//! ```

mod csv;

use std::fs::File;
use std::io::{BufWriter, Write};

use lohuwika_spice::import::{build_simulation, ImportOptions};
use lohuwika_spice::netlist::{load_spice_file, FlattenOptions, ReadOptions};

pub use csv::{format_g10, write_csv};

/// Shared `main` of every binary of this crate (`lohuwika`, `lhw` and the old-name alias):
/// runs [`run`] on the process arguments and flushes both streams.
pub fn run_main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    let code = run(&args, &mut out, &mut err);
    let _ = out.flush();
    let _ = err.flush();
    std::process::ExitCode::from(u8::try_from(code).unwrap_or(1))
}

/// Success.
pub const EXIT_OK: i32 = 0;
/// Netlist error or failed simulation.
pub const EXIT_INPUT: i32 = 1;
/// Invalid command line.
pub const EXIT_USAGE: i32 = 2;

const USAGE_TEXT: &str = "Usage:
  lohuwika run [options] <netlist>   simulate a SPICE netlist (.tran) and print CSV
  lohuwika --version                 print the version
  lohuwika --help                    print this help

Options of run:
  -o, --output <file>   write the CSV to <file> instead of standard output
  --fixed-step          fixed steps of the .tran maximum step instead of adaptive steps

Exit codes: 0 success, 1 netlist or simulation error, 2 invalid command line.
";

/// Run the command line tool on `args` (without the program name). Standard output goes to
/// `out`, diagnostics to `err`; returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let version = lohuwika_core::version::version();
    match args {
        [] => {
            let _ = write!(
                out,
                "LoHuWiKa {version} - transient circuit simulator\n\n{USAGE_TEXT}"
            );
            EXIT_OK
        }
        [a] if a == "--help" || a == "-h" => {
            let _ = write!(
                out,
                "LoHuWiKa {version} - transient circuit simulator\n\n{USAGE_TEXT}"
            );
            EXIT_OK
        }
        [a] if a == "--version" => {
            let _ = writeln!(out, "LoHuWiKa {version}");
            EXIT_OK
        }
        [cmd, rest @ ..] if cmd == "run" => run_command(rest, out, err),
        [cmd, ..] => usage_error(err, &format!("unknown command '{cmd}'")),
    }
}

/// Usage error: message plus a hint, exit code 2.
fn usage_error(err: &mut dyn Write, msg: &str) -> i32 {
    let _ = writeln!(err, "lohuwika: error: {msg}");
    let _ = writeln!(err, "Run 'lohuwika --help' for usage.");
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
        let _ = writeln!(err, "lohuwika: error: cannot read '{netlist}'");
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
            let _ = writeln!(err, "lohuwika: error: cannot write '{output}'");
            EXIT_INPUT
        }
    }
}
