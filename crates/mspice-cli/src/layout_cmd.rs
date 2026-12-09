// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! `mspice layout <tool> <board> [options]` (MSpice#032). Format: `docs/api/layout.md`.

use std::io::Write;
use std::path::PathBuf;

use mspice_layout::{run, Detail, Options};

use crate::usage_error;

pub(crate) fn layout_command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut positional: Vec<&str> = Vec::new();
    let mut opts = Options::new("", "");
    let mut k = 0;
    while k < args.len() {
        let a = args[k].as_str();
        let mut value = |name: &str| -> Result<String, i32> {
            k += 1;
            match args.get(k) {
                Some(v) if !v.is_empty() => Ok(v.clone()),
                _ => Err(usage_error(err, &format!("option {name} needs a value"))),
            }
        };
        match a {
            "--config" => match value(a) {
                Ok(v) => opts.config = Some(PathBuf::from(v)),
                Err(code) => return code,
            },
            "--group" => match value(a) {
                Ok(v) => opts.group = Some(v),
                Err(code) => return code,
            },
            "--detail" => match value(a).as_deref() {
                Ok("full") => opts.detail = Detail::Full,
                Ok("summary") => opts.detail = Detail::Summary,
                Ok(other) => {
                    return usage_error(
                        err,
                        &format!("--detail must be 'full' or 'summary', got '{other}'"),
                    )
                }
                Err(code) => return *code,
            },
            "--loss-out" => match value(a) {
                Ok(v) => opts.loss_out = Some(PathBuf::from(v)),
                Err(code) => return code,
            },
            "--png" => match value(a) {
                Ok(v) => opts.png = Some(PathBuf::from(v)),
                Err(code) => return code,
            },
            "--png-dir" => match value(a) {
                Ok(v) => opts.png_dir = Some(PathBuf::from(v)),
                Err(code) => return code,
            },
            "--view" => match value(a) {
                Ok(v) => opts.view = Some(PathBuf::from(v)),
                Err(code) => return code,
            },
            "--ref-net" => match value(a) {
                Ok(v) => opts.ref_net = Some(v),
                Err(code) => return code,
            },
            "--json" => opts.json = true,
            "--save-baseline" => opts.save_baseline = true,
            "--compare" => opts.compare = true,
            _ if a.starts_with('-') => return usage_error(err, &format!("unknown option '{a}'")),
            _ => positional.push(a),
        }
        k += 1;
    }
    let [tool, board] = positional[..] else {
        return usage_error(
            err,
            "layout needs a tool and a board file: mspice layout <tool> <board.kicad_pcb>",
        );
    };
    opts.tool = tool.to_owned();
    opts.board = PathBuf::from(board);
    match run(&opts) {
        Ok(o) => {
            let _ = out.write_all(o.stdout.as_bytes());
            mspice_layout::EXIT_OK
        }
        Err(e) => {
            let _ = writeln!(err, "{e}");
            e.exit
        }
    }
}
