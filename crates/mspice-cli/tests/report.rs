// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! MSpice#055: `mspice run --report json|junit <file>` (eval C1 to C12).

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use support::cli;

const MEAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/meas");
const SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/api/report.schema.json"
);

static N: AtomicUsize = AtomicUsize::new(0);

/// Fresh scratch directory per test.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "mspice-report-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("scratch");
        Self(p)
    }

    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn data(name: &str) -> String {
    format!("{MEAS}/{name}")
}

fn read_json(path: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("report file")).expect("JSON")
}

/// Errors of `v` against the subset of JSON Schema used by `report.schema.json`: `type`,
/// `enum`, `required`, `properties`, `additionalProperties: false`, `items`, `minimum`.
fn schema_errors(schema: &Value, v: &Value, at: &str) -> Vec<String> {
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
                Some(s) => errs.extend(schema_errors(s, x, &format!("{at}.{k}"))),
                None if schema.get("additionalProperties") == Some(&Value::Bool(false)) => {
                    errs.push(format!("{at}: unknown '{k}'"));
                }
                None => {}
            }
        }
    }
    if let (Some(items), Some(arr)) = (schema.get("items"), v.as_array()) {
        for (i, x) in arr.iter().enumerate() {
            errs.extend(schema_errors(items, x, &format!("{at}[{i}]")));
        }
    }
    errs
}

fn validate(v: &Value) -> Vec<String> {
    let schema: Value =
        serde_json::from_str(&fs::read_to_string(SCHEMA).expect("schema")).expect("schema JSON");
    schema_errors(&schema, v, "$")
}

fn xml(path: &str) -> String {
    let text = fs::read_to_string(path).expect("xml file");
    roxmltree::Document::parse(&text).unwrap_or_else(|e| panic!("not well-formed: {e}\n{text}"));
    text
}

#[test]
fn c1_passing_run_json_validates() {
    let d = Dir::new();
    let r = cli(&[
        "run",
        &data("rc_check_pass.cir"),
        "--report",
        "json",
        &d.file("r.json"),
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    let v = read_json(&d.file("r.json"));
    assert_eq!(validate(&v), Vec::<String>::new());
    assert_eq!(v["status"], "ok");
    assert_eq!(v["report_version"], "1.0");
    assert_eq!(v["netlist"], data("rc_check_pass.cir"));
    assert_eq!(v["measurements"][0]["name"], "vmax");
    assert_eq!(v["measurements"][0]["result"], "PASS");
    assert_eq!(v["measurements"][1]["result"], "-");
    assert_eq!(v["measurements"][1]["min"], Value::Null);
    assert_eq!(v["errors"], serde_json::json!([]));
}

#[test]
fn c2_failing_check_json_status_failed() {
    let d = Dir::new();
    let r = cli(&[
        "run",
        &data("rc_check_fail.cir"),
        "--report",
        "json",
        &d.file("r.json"),
    ]);
    assert_eq!(r.code, 3, "{}", r.err);
    let v = read_json(&d.file("r.json"));
    assert_eq!(validate(&v), Vec::<String>::new());
    assert_eq!(v["status"], "failed");
    let rise = &v["measurements"][1];
    assert_eq!(
        (rise["name"].as_str(), rise["result"].as_str()),
        (Some("rise"), Some("FAIL"))
    );
    assert_eq!(rise["max"].as_f64(), Some(2e-3));
    assert_eq!(v["errors"][0]["code"], "E1001");
    assert_eq!(v["errors"][0]["message"], "1 of 2 checks failed");
}

#[test]
fn c3_passing_run_junit() {
    let d = Dir::new();
    let r = cli(&[
        "run",
        &data("rc_check_pass.cir"),
        "--report",
        "junit",
        &d.file("r.xml"),
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    let text = xml(&d.file("r.xml"));
    let doc = roxmltree::Document::parse(&text).expect("xml");
    let suite = doc.root_element();
    assert_eq!(suite.tag_name().name(), "testsuite");
    assert_eq!(suite.attribute("name"), Some("rc_check_pass.cir"));
    assert_eq!(suite.attribute("tests"), Some("1"));
    assert_eq!(suite.attribute("failures"), Some("0"));
    let cases: Vec<_> = suite
        .children()
        .filter(|n| n.has_tag_name("testcase"))
        .collect();
    assert_eq!(cases.len(), 1);
    assert_eq!(cases[0].attribute("name"), Some("vmax"));
    assert_eq!(cases[0].children().filter(|n| n.is_element()).count(), 0);
}

#[test]
fn c4_failing_check_junit_failure() {
    let d = Dir::new();
    let r = cli(&[
        "run",
        &data("rc_check_fail.cir"),
        "--report",
        "junit",
        &d.file("r.xml"),
    ]);
    assert_eq!(r.code, 3, "{}", r.err);
    let text = xml(&d.file("r.xml"));
    let doc = roxmltree::Document::parse(&text).expect("xml");
    let suite = doc.root_element();
    assert_eq!(
        (suite.attribute("tests"), suite.attribute("failures")),
        (Some("2"), Some("1"))
    );
    let failures: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("failure"))
        .collect();
    assert_eq!(failures.len(), 1);
    assert_eq!(
        failures[0].attribute("message"),
        Some("value 0.0021972 s outside [-, 0.002]")
    );
    assert_eq!(
        failures[0].parent().and_then(|p| p.attribute("name")),
        Some("rise")
    );
}

#[test]
fn c5_broken_netlist_junit_error() {
    let d = Dir::new();
    let net = d.file("bad.cir");
    fs::write(&net, "t\nV1 a 0 DC 1\nK1 a 0 1\n.tran 1u 1m\n.end\n").expect("netlist");
    let r = cli(&[
        "run",
        &net,
        "--report",
        "junit",
        &d.file("r.xml"),
        "--report",
        "json",
        &d.file("r.json"),
    ]);
    assert_eq!(r.code, 1, "{}", r.err);
    let text = xml(&d.file("r.xml"));
    let doc = roxmltree::Document::parse(&text).expect("xml");
    let suite = doc.root_element();
    assert_eq!(
        (suite.attribute("tests"), suite.attribute("errors")),
        (Some("1"), Some("1"))
    );
    let case = doc
        .descendants()
        .find(|n| n.has_tag_name("testcase"))
        .expect("testcase");
    assert_eq!(case.attribute("name"), Some("simulation"));
    let error = case
        .children()
        .find(|n| n.has_tag_name("error"))
        .expect("error");
    let msg = error.attribute("message").expect("message");
    assert!(msg.starts_with("E1012: "), "{msg}");
    assert!(msg.contains("bad.cir:3:"), "{msg}");
    let v = read_json(&d.file("r.json"));
    assert_eq!(validate(&v), Vec::<String>::new());
    assert_eq!(v["status"], "error");
    assert_eq!(v["errors"][0]["code"], "E1012");
    // Simulation failure: E1013. Coded import error: own code.
    let net = d.file("par.cir");
    fs::write(
        &net,
        "t\nV1 a 0 DC 1\nV2 a 0 DC 2\nR1 a 0 1k\n.tran 10u 1m\n.end\n",
    )
    .expect("netlist");
    let r = cli(&["run", &net, "--report", "json", &d.file("p.json")]);
    assert_eq!(r.code, 1);
    assert_eq!(read_json(&d.file("p.json"))["errors"][0]["code"], "E1013");
    let net = d.file("sig.cir");
    fs::write(
        &net,
        "t\nV1 a 0 DC 1\nR1 a 0 1k\n.tran 10u 1m\n.meas tran m max v(x)\n.end\n",
    )
    .expect("netlist");
    let r = cli(&["run", &net, "--report", "json", &d.file("s.json")]);
    assert_eq!(r.code, 1);
    let v = read_json(&d.file("s.json"));
    assert_eq!(v["errors"][0]["code"], "E1000");
    assert!(v["errors"][0]["message"]
        .as_str()
        .unwrap_or("")
        .ends_with("sig.cir:5: .meas m: unknown signal 'v(x)'"));
    // Netlist not readable.
    let r = cli(&[
        "run",
        &d.file("none.cir"),
        "--report",
        "json",
        &d.file("n.json"),
    ]);
    assert_eq!(r.code, 1);
    assert_eq!(read_json(&d.file("n.json"))["errors"][0]["code"], "E1012");
}

#[test]
fn c6_both_formats_agree() {
    let d = Dir::new();
    let (j, x) = (d.file("a.json"), d.file("a.xml"));
    let r = cli(&[
        "run",
        &data("rc_check_fail.cir"),
        "--report",
        "json",
        &j,
        "--report",
        "junit",
        &x,
    ]);
    assert_eq!(r.code, 3);
    let v = read_json(&j);
    let text = xml(&x);
    let doc = roxmltree::Document::parse(&text).expect("xml");
    let checked: Vec<&Value> = v["measurements"]
        .as_array()
        .expect("list")
        .iter()
        .filter(|m| m["result"] != "-")
        .collect();
    let cases: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("testcase"))
        .collect();
    assert_eq!(checked.len(), cases.len());
    for (m, c) in checked.iter().zip(&cases) {
        assert_eq!(m["name"].as_str(), c.attribute("name"));
        let failed = c.children().any(|n| n.has_tag_name("failure"));
        assert_eq!(m["result"] == "FAIL", failed);
    }
}

#[test]
fn c7_unknown_format_is_e1010() {
    let d = Dir::new();
    let r = cli(&["run", &data("rc.cir"), "--report", "yaml", &d.file("x")]);
    assert_eq!(r.code, 2);
    assert!(
        r.err
            .contains("error E1010: unknown report format 'yaml'; known: json, junit"),
        "{}",
        r.err
    );
    assert!(r.out.is_empty());
    assert!(!Path::new(&d.file("x")).exists());
    let r = cli(&["run", &data("rc.cir"), "--report", "json"]);
    assert_eq!(r.code, 2);
}

#[test]
fn c8_unwritable_report_is_e1011_and_csv_is_complete() {
    let d = Dir::new();
    let bad = d.file("missing/r.json");
    let plain = cli(&["run", &data("rc.cir")]);
    let r = cli(&[
        "run",
        &data("rc.cir"),
        "--report",
        "json",
        &bad,
        "--report",
        "junit",
        &d.file("ok.xml"),
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.err
            .contains(&format!("error E1011: cannot write report {bad}: ")),
        "{}",
        r.err
    );
    assert_eq!(r.out, plain.out, "CSV unchanged");
    xml(&d.file("ok.xml"));
}

#[test]
fn c9_special_characters_stay_well_formed() {
    let d = Dir::new();
    // `<`, `>` and `"` are not allowed in Windows file names: they go into the check name.
    let dir = d.0.join("a&b 'q'");
    fs::create_dir_all(&dir).expect("dir");
    let net = dir.join("x&'.cir");
    fs::write(
        &net,
        "t\nV1 a 0 DC 1\nR1 a 0 1k\n.tran 10u 1m\n.meas tran m&<\"x max v(a)\n.check m&<\"x max=0.5\n.end\n",
    )
    .expect("netlist");
    let r = cli(&[
        "run",
        &net.to_string_lossy(),
        "--report",
        "junit",
        &d.file("r.xml"),
    ]);
    assert_eq!(r.code, 3, "{}", r.err);
    let text = xml(&d.file("r.xml"));
    let doc = roxmltree::Document::parse(&text).expect("xml");
    assert_eq!(doc.root_element().attribute("name"), Some("x&'.cir"));
    let case = doc
        .descendants()
        .find(|n| n.has_tag_name("testcase"))
        .expect("case");
    assert_eq!(case.attribute("name"), Some("m&<\"x"));
}

#[test]
fn c11_same_path_twice_is_e1014_and_nothing_written() {
    let d = Dir::new();
    let p = d.file("a.json");
    let r = cli(&[
        "run",
        &data("rc.cir"),
        "--report",
        "json",
        &p,
        "--report",
        "junit",
        &p,
    ]);
    assert_eq!(r.code, 2);
    assert!(
        r.err
            .contains(&format!("error E1014: --report path {p} given twice")),
        "{}",
        r.err
    );
    assert!(!Path::new(&p).exists());
    assert!(r.out.is_empty());
}

#[test]
fn c12_schema_rejects_a_report_without_status() {
    let d = Dir::new();
    let r = cli(&[
        "run",
        &data("rc_check_pass.cir"),
        "--report",
        "json",
        &d.file("r.json"),
    ]);
    assert_eq!(r.code, 0);
    let mut v = read_json(&d.file("r.json"));
    v.as_object_mut().expect("object").remove("status");
    assert_eq!(validate(&v), ["$: required 'status' missing"]);
    let mut v = read_json(&d.file("r.json"));
    v["status"] = Value::from("maybe");
    assert_eq!(validate(&v).len(), 1);
}

#[test]
fn no_report_without_the_option_and_usage_error_writes_none() {
    let d = Dir::new();
    let p = d.file("r.json");
    let r = cli(&["run", "--report", "json", &p]);
    assert_eq!(r.code, 2);
    assert!(!Path::new(&p).exists());
}

#[test]
fn report_without_format_or_file_is_a_usage_error() {
    for args in [
        &["run", "x.cir", "--report"][..],
        &["run", "x.cir", "--report", "json"][..],
    ] {
        let r = cli(args);
        assert_eq!(r.code, 2, "{args:?}");
        assert_eq!(
            r.err,
            "mspice: error: option --report needs a format and a file name\n\
             Run 'mspice --help' for usage.\n"
        );
        assert!(r.out.is_empty());
    }
}
