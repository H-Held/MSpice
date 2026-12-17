// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Helpers shared by the CLI integration tests: paths, scratch files, CSV parsing and
//! in-process calls.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

/// Netlists of the command line tests (formerly the C++ `engine/tests/cli`).
pub const CLI_FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/cli");
/// The SPICE fixture directory (`basic.cir`, `lib.lib`, `inc/`).
pub const SPICE_FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../lohuwika-spice/tests/data/spice"
);
/// Golden outputs of the C++ command line tool.
pub const CLI_GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../engine-golden/cli");
/// Repository root (docs, scripts, examples).
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
/// Malformed netlists used by the differential test.
pub const MALFORMED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/malformed");

/// Warning of a transient without its operating point, as `lohuwika run` prints it.
pub const NO_OP_WARNING: &str = "warning: Operating point not found; transient starts from 0 V.\n";
/// Netlist lines for each solver: none (compiled solver), `gear` (general solver).
pub const SOLVERS: [&str; 2] = ["", ".options method=gear\n"];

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
    let code = lohuwika_cli::run(&args, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).expect("CLI output is UTF-8"),
        err: String::from_utf8(err).expect("CLI diagnostics are UTF-8"),
    }
}

/// A port with nothing listening, held until drop.
pub struct ClosedPort {
    pub port: u16,
    /// Bound without `listen`: no parallel test gets the port, a connection is refused
    /// (LoHuWiKa#153).
    _bound: socket2::Socket,
}

pub fn closed_port() -> ClosedPort {
    use socket2::{Domain, Socket, Type};
    let any = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let bound = Socket::new(Domain::IPV4, Type::STREAM, None).expect("socket");
    bound.bind(&any.into()).expect("bind");
    let address = bound.local_addr().expect("local address");
    ClosedPort {
        port: address.as_socket().expect("IPv4 address").port(),
        _bound: bound,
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
        let dir = unique_temp_dir("lohuwika-cli-test");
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

/// Cells of measurement `name` in the table on standard error (header row skipped).
pub fn meas_row(err: &str, name: &str) -> Vec<String> {
    err.lines()
        .filter(|l| l.contains(" | "))
        .skip(1)
        .map(|l| l.split('|').map(|c| c.trim().to_owned()).collect())
        .find(|r: &Vec<String>| r[0] == name)
        .unwrap_or_else(|| panic!("no row {name} in {err}"))
}

/// Value of measurement `name` in the table on standard error.
pub fn meas_value(err: &str, name: &str) -> f64 {
    meas_row(err, name)[1].parse().expect("number")
}

/// Path of a fixture in `dir`.
pub fn fixture(dir: &str, name: &str) -> String {
    Path::new(dir).join(name).to_string_lossy().into_owned()
}

/// Run the built `lohuwika` binary with `args` in `dir`; output as text with CRLF normalised.
pub fn binary(dir: &str, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_lohuwika"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run lohuwika binary");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Relative links of a markdown text that do not exist next to `base` (doc link checks of
/// LoHuWiKa#056 and LoHuWiKa#077).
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

/// GitHub anchor of a heading (protocol draft link checks, LoHuWiKa#097 and LoHuWiKa#043).
pub fn anchor(heading: &str) -> String {
    heading
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Links `](#x)` and `](file#x)` whose anchor is missing; `docs` maps a file name of
/// the protocol folder to its text.
pub fn broken_anchors(text: &str, docs: &[(&str, &str)]) -> Vec<String> {
    let anchors = |t: &str| -> std::collections::BTreeSet<String> {
        t.lines()
            .filter(|l| l.starts_with('#'))
            .map(anchor)
            .collect()
    };
    let mut out = Vec::new();
    for (p, _) in text.match_indices("](") {
        let rest = &text[p + 2..];
        let Some(end) = rest.find(')') else { continue };
        let link = &rest[..end];
        let Some((file, frag)) = link.split_once('#') else {
            continue;
        };
        let target = if file.is_empty() {
            Some(text)
        } else {
            docs.iter()
                .find(|(n, _)| file.ends_with(n))
                .map(|(_, t)| *t)
        };
        if let Some(t) = target {
            if !anchors(t).contains(frag) {
                out.push(link.to_owned());
            }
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

/// Errors of `v` against the JSON Schema subset of the schemas in `docs/api`
/// (`robust.schema.json`, `report.schema.json`, `mech.schema.json`): `type`, `enum`,
/// `required`, `properties`, `additionalProperties: false`, `items`, `minimum`, local
/// `$ref`. `root` is the schema that `$ref` points into.
pub fn schema_errors(root: &Value, schema: &Value, v: &Value, at: &str) -> Vec<String> {
    if let Some(r) = schema.get("$ref").and_then(Value::as_str) {
        let target = r
            .strip_prefix("#/")
            .expect("local $ref")
            .split('/')
            .fold(root, |s, k| &s[k]);
        return schema_errors(root, target, v, at);
    }
    let mut errs = Vec::new();
    if let Some(t) = schema.get("type") {
        let types: Vec<&str> = match t {
            Value::String(s) => vec![s.as_str()],
            Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        let ok = types.iter().any(|t| match *t {
            "object" => v.is_object(),
            "array" => v.is_array(),
            "string" => v.is_string(),
            "number" => v.is_number(),
            "integer" => v.is_u64() || v.is_i64(),
            "null" => v.is_null(),
            "boolean" => v.is_boolean(),
            _ => false,
        });
        if !ok {
            errs.push(format!("{at}: type {t} expected, got {v}"));
            return errs;
        }
    }
    if let Some(e) = schema.get("enum").and_then(Value::as_array) {
        if !e.contains(v) {
            errs.push(format!("{at}: {v} not in {e:?}"));
        }
    }
    if let (Some(min), Some(x)) = (schema.get("minimum").and_then(Value::as_f64), v.as_f64()) {
        if x < min {
            errs.push(format!("{at}: {x} below {min}"));
        }
    }
    if let Some(obj) = v.as_object() {
        let props = schema.get("properties").and_then(Value::as_object);
        for r in schema
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let key = r.as_str().unwrap_or_default();
            if !obj.contains_key(key) {
                errs.push(format!("{at}: required '{key}' missing"));
            }
        }
        for (k, x) in obj {
            match props.and_then(|p| p.get(k)) {
                Some(s) => errs.extend(schema_errors(root, s, x, &format!("{at}.{k}"))),
                None if schema.get("additionalProperties") == Some(&Value::Bool(false)) => {
                    errs.push(format!("{at}: unknown '{k}'"));
                }
                None => {}
            }
        }
    }
    if let (Some(items), Some(arr)) = (schema.get("items"), v.as_array()) {
        for (i, x) in arr.iter().enumerate() {
            errs.extend(schema_errors(root, items, x, &format!("{at}[{i}]")));
        }
    }
    errs
}

/// Errors of `v` against `schema` (see [`schema_errors`]); empty when `v` is valid.
pub fn validate_schema(schema: &Value, v: &Value) -> Vec<String> {
    schema_errors(schema, schema, v, "$")
}
