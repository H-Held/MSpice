// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Helpers shared by the CLI integration tests: paths, scratch files, CSV parsing and
//! in-process calls.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Netlists of the command line tests (formerly the C++ `engine/tests/cli`).
pub const CLI_FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/cli");
/// The SPICE fixture directory (`basic.cir`, `lib.lib`, `inc/`).
pub const SPICE_FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mspice-spice/tests/data/spice"
);
/// Golden outputs of the C++ command line tool.
pub const CLI_GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../engine-golden/cli");
/// Repository root (docs, scripts, examples).
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
/// Malformed netlists used by the differential test.
pub const MALFORMED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/malformed");

/// Result of one in-process call.
pub struct Run {
    pub code: i32,
    pub out: String,
    pub err: String,
}

/// Call the command line tool in process.
pub fn cli(args: &[&str]) -> Run {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = mspice_cli::run(&args, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).expect("CLI output is UTF-8"),
        err: String::from_utf8(err).expect("CLI diagnostics are UTF-8"),
    }
}

/// New path `<temp>/<tag>-<process>-<n>`, unique per call (tests run in parallel threads
/// of one process); an old folder of that name is removed. Not created.
pub fn unique_temp_dir(tag: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let k = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("{tag}-{}-{k}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// Scratch directory of one test process; netlists written by tests go here.
pub struct Scratch {
    dir: PathBuf,
    written: Vec<PathBuf>,
}

impl Scratch {
    /// New scratch directory, one per instance: tests run in parallel threads, and a
    /// shared directory was removed by one test's `Drop` while another wrote into it
    /// (seen on the Windows runner, dev `9fb5a15`).
    pub fn new() -> Self {
        let dir = unique_temp_dir("mspice-cli-test");
        fs::create_dir_all(&dir).expect("scratch directory");
        Self {
            dir,
            written: Vec::new(),
        }
    }

    /// Write `text` to `name` in the scratch directory and return the absolute path.
    pub fn write(&mut self, name: &str, text: &str) -> String {
        let path = self.dir.join(name);
        fs::write(&path, text).expect("write netlist");
        self.written.push(path.clone());
        path.to_string_lossy().into_owned()
    }

    /// Path of `name` in the scratch directory (not created).
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        for p in &self.written {
            let _ = fs::remove_file(p);
        }
        let _ = fs::remove_dir(&self.dir);
    }
}

/// Parsed CSV: column name to values.
pub struct Table {
    pub names: Vec<String>,
    pub cols: BTreeMap<String, Vec<f64>>,
}

impl Table {
    /// Parse CSV text with a header line.
    pub fn parse(text: &str) -> Table {
        let mut lines = text.lines();
        let names: Vec<String> = lines
            .next()
            .unwrap_or("")
            .split(',')
            .map(str::to_owned)
            .collect();
        let mut cols: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for n in &names {
            cols.insert(n.clone(), Vec::new());
        }
        for line in lines {
            for (k, cell) in line.split(',').enumerate() {
                if let Some(name) = names.get(k) {
                    let v: f64 = cell.parse().expect("CSV number");
                    cols.get_mut(name).expect("column").push(v);
                }
            }
        }
        Table { names, cols }
    }

    /// Column `name`.
    pub fn col(&self, name: &str) -> &[f64] {
        &self.cols[name]
    }

    /// Linear interpolation of column `name` at time `t` (the C++ test helper).
    pub fn at(&self, name: &str, t: f64) -> f64 {
        let time = self.col("time");
        let y = self.col(name);
        for i in 1..time.len() {
            if time[i] >= t {
                let f = (t - time[i - 1]) / (time[i] - time[i - 1]);
                return y[i - 1] + f * (y[i] - y[i - 1]);
            }
        }
        *y.last().expect("non-empty column")
    }
}

/// Path of a fixture in `dir`.
pub fn fixture(dir: &str, name: &str) -> String {
    Path::new(dir).join(name).to_string_lossy().into_owned()
}

/// Run the built `mspice` binary with `args` in `dir`; output as text with CRLF normalised.
pub fn binary(dir: &str, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_mspice"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run mspice binary");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Relative links of a markdown text that do not exist next to `base` (doc link checks of
/// MSpice#056 and MSpice#077).
pub fn broken_links(text: &str, base: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (p, _) in text.match_indices("](") {
        let rest = &text[p + 2..];
        let Some(end) = rest.find(')') else { continue };
        let target = rest[..end].split('#').next().unwrap_or("");
        if target.is_empty() || target.contains("://") {
            continue;
        }
        if !base.join(target).exists() {
            out.push(target.to_owned());
        }
    }
    out
}

/// Text of the markdown file `rel` under [`ROOT`] and its directory (base of its links).
pub fn repo_doc(rel: &str) -> (String, PathBuf) {
    let path = Path::new(ROOT).join(rel);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"));
    (text, path.parent().expect("doc directory").to_owned())
}
