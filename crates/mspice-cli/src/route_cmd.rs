// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! `mspice route <board.kicad_pcb> [options]` (MSpice#107). Format: `docs/api/route.md`.

use std::io::Write;
use std::path::PathBuf;

use mspice_route::{run, Options, STOP};

use crate::usage_error;

/// Install the Ctrl+C handler once: it sets [`STOP`]; the router saves and stops.
fn install_ctrl_c() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = ctrlc::set_handler(|| STOP.store(true, std::sync::atomic::Ordering::SeqCst));
    });
}

pub(crate) fn route_command(args: &[String], _out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut board: Option<&str> = None;
    let mut opts = Options::new("");
    let mut k = 0;
    while k < args.len() {
        let a = args[k].as_str();
        let (name, inline) = match a.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_owned())),
            _ => (a, None),
        };
        let takes_value = matches!(
            name,
            "--out"
                | "--threads"
                | "--grid"
                | "--nets"
                | "--max-passes"
                | "--json"
                | "--config"
                | "--progress"
        );
        let value = if takes_value {
            match inline {
                Some(v) => Some(v),
                None => {
                    k += 1;
                    args.get(k).cloned()
                }
            }
        } else {
            if inline.is_some() {
                return usage_error(err, &format!("option {name} takes no value"));
            }
            None
        };
        if takes_value && value.as_deref().map_or(true, str::is_empty) {
            return usage_error(err, &format!("option {name} needs a value"));
        }
        let v = value.unwrap_or_default();
        let number = |what: &str| -> Result<usize, String> {
            v.parse::<usize>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| format!("{what} must be a whole number > 0, got '{v}'"))
        };
        match name {
            "--out" => opts.out = Some(PathBuf::from(&v)),
            "--json" => opts.json = Some(PathBuf::from(&v)),
            "--config" => opts.config = Some(PathBuf::from(&v)),
            "--threads" => match number("--threads") {
                Ok(n) => opts.threads = n,
                Err(m) => return usage_error(err, &m),
            },
            "--max-passes" => match number("--max-passes") {
                Ok(n) => opts.max_passes = n,
                Err(m) => return usage_error(err, &m),
            },
            "--grid" => match v.parse::<f64>() {
                Ok(g) => opts.grid = g,
                Err(_) => {
                    // Same check and text as the library: not a number is not > 0.
                    let _ = writeln!(err, "error E1361: --grid must be > 0 and ≤ 1 mm");
                    return mspice_route::EXIT_USAGE;
                }
            },
            "--nets" => {
                opts.nets = Some(
                    v.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .collect(),
                )
            }
            "--progress" => match v.as_str() {
                "json" => opts.progress_json = true,
                "text" => opts.progress_json = false,
                other => {
                    return usage_error(
                        err,
                        &format!("--progress must be 'text' or 'json', got '{other}'"),
                    )
                }
            },
            "--resume" => opts.resume = true,
            _ if a.starts_with('-') => return usage_error(err, &format!("unknown option '{a}'")),
            _ => {
                if board.is_some() {
                    return usage_error(err, &format!("unexpected argument '{a}'"));
                }
                board = Some(a);
            }
        }
        k += 1;
    }
    let Some(board) = board else {
        return usage_error(
            err,
            "route needs a board file: mspice route <board.kicad_pcb>",
        );
    };
    opts.board = PathBuf::from(board);
    install_ctrl_c();
    match run(&opts, err, &STOP) {
        Ok(r) => r.exit,
        Err(e) => {
            let _ = writeln!(err, "{e}");
            e.exit
        }
    }
}
