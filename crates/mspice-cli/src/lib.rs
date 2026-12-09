// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! `mspice` command line front end (port of `engine/apps/cli`), callable in-process.
//!
//! Commands: `run [-o file] [--fixed-step] <netlist>`, `layout <tool> <board>`, `trace stats`,
//! `trace compare`, `--version`, `--help`; global option `--trace <dir>` (or env
//! `MSPICE_TRACE`). Exit codes:
//! [`EXIT_OK`] (0), [`EXIT_INPUT`] (1: netlist or simulation error), [`EXIT_USAGE`] (2),
//! [`EXIT_CHECK`] (3: a `.check` failed).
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
mod measure_cmd;
mod trace_cmd;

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
/// At least one `.check` failed (MSpice#054).
pub const EXIT_CHECK: i32 = 3;

const USAGE_TEXT: &str = "Usage:
  mspice [--trace <dir>] <command>
  mspice run [options] <netlist>   simulate a SPICE netlist (.tran) and print CSV
  mspice layout <tool> <board.kicad_pcb> [options]
                                   analyse a saved KiCad 10 board (tools: info, dc, field)
  mspice trace stats <file|dir> [--json]
                                   calls, answer sizes, times and errors per tool
  mspice trace compare <old> <new> [--json] [--fail-above <percent>]
                                   change of answer sizes per tool between two traces
  mspice --version                 print the version
  mspice --help                    print this help

Global options:
  --trace <dir>         write a trace of this call to <dir> (JSON lines, see
                        docs/api/trace.md); also env MSPICE_TRACE=<dir>

Options of run:
  -o, --output <file>   write the CSV to <file> instead of standard output
  --fixed-step          fixed steps of the .tran maximum step instead of adaptive steps
  Measurements in the netlist (docs/api/measurements.md): .meas tran <name> ...
  (max, min, avg, rms, pp, integ, find, trig/targ, duty) and .check <name>
  [min=<v>] [max=<v>]; table on standard error, exit code 3 when a .check fails.

Options of layout (docs/api/layout.md):
  --config <file>       config file (default: mspice-layout.toml next to the board)
  --group <name>        only the entries of this config group
  --json                one JSON object instead of text
  --detail full|summary full (default) or totals, findings and the worst 10 entries
  --save-baseline       save the result as baseline next to the board
  --compare             compare with the saved baseline
  --loss-out <file>     dc: loss per grid cell (JSON header line, then f64 values)
  --png <file>          dc: image of the current density per copper layer
  --png-dir <dir>       field: one image per copper layer in <dir>
  --view <file>         field: interactive HTML viewer of the current flow
  --ref-net <net>       field: net whose lowest voltage shows as 0 mV

Exit codes: 0 success, 1 netlist or simulation error, 2 invalid command line,
3 at least one .check failed.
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
/// `out`, diagnostics to `err`; returns the exit code. Reads env `MSPICE_TRACE`.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let env = std::env::var("MSPICE_TRACE").ok();
    run_with_trace_env(args, env.as_deref(), out, err)
}

/// [`run`] with the value of `MSPICE_TRACE` given by the caller (`None`: not set). An empty
/// value is off; `--trace <dir>` wins over it.
pub fn run_with_trace_env(
    args: &[String],
    trace_env: Option<&str>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut trace_dir = trace_env.filter(|d| !d.is_empty()).map(str::to_owned);
    let mut k = 0;
    while let Some(a) = args.get(k) {
        if a == "--trace" {
            match args.get(k + 1) {
                Some(d) if !d.is_empty() => trace_dir = Some(d.clone()),
                _ => return usage_error(err, "option --trace needs a directory"),
            }
            k += 2;
        } else if let Some(d) = a.strip_prefix("--trace=") {
            if d.is_empty() {
                return usage_error(err, "option --trace needs a directory");
            }
            trace_dir = Some(d.to_owned());
            k += 1;
        } else {
            break;
        }
    }
    let args = &args[k..];
    let Some(dir) = trace_dir else {
        return dispatch(args, out, err);
    };
    let trace = trace_cmd::open_trace(&dir, err);
    trace_cmd::traced(&trace, args, out, err, |o, e| dispatch(args, o, e))
}

/// Run one command (global options already removed).
fn dispatch(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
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
        [cmd, rest @ ..] if cmd == "trace" => trace_cmd::trace_command(rest, out, err),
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
    } else {
        let written = File::create(&output).and_then(|f| {
            let mut w = BufWriter::new(f);
            write_csv(&result, simulation.start, &mut w)?;
            w.flush()
        });
        if written.is_err() {
            let _ = writeln!(err, "mspice: error: cannot write '{output}'");
            return EXIT_INPUT;
        }
    }
    measure_cmd::report(&simulation.measures, &result, err)
}
