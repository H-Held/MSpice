// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! MSpice#100: `mspice robust` (eval C1 to C14).

mod support;

use std::fs;

use serde_json::Value;
use support::{cli, Scratch, ROOT};

const SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/api/robust.schema.json"
);

/// 10 V divider, R1 = R2 = 10 kΩ, check 4.5 V to 5.5 V.
const DIVIDER: &str = "* 10 V divider
V1 in 0 10
R1 in out 10k
R2 out 0 10k
.tran 1u 10u
.meas tran vout avg v(out)
.check vout min=4.5 max=5.5
.end
";

/// NPN switch: Q1 has three pins.
const BJT: &str = "* npn switch
V1 vcc 0 5
R1 vcc c 1k
R2 vcc b 100k
Q1 c b 0 qn
.model qn npn bf=100
.tran 1u 10u
.meas tran vc avg v(c)
.check vc max=4.9
.end
";

/// Square root stage: `sqrt(6 - v(x))` has no real value once x rises above 6 V, so a
/// short of R1 or an open of R2 gives a NaN in the matrix (no convergence).
const SQRT: &str = "* square root stage
V1 in 0 10
R1 in x 10k
R2 x 0 10k
B1 out 0 V=sqrt(6-v(x))
R3 out 0 1k
.tran 1u 10u
.meas tran vx avg v(x)
.check vx min=4.5 max=5.5
.end
";

fn robust(s: &mut Scratch, netlist: &str, extra: &[&str]) -> support::Run {
    let path = s.write("t.cir", netlist);
    let mut args = vec!["robust", path.as_str()];
    args.extend_from_slice(extra);
    cli(&args)
}

/// Result column of the table rows, by `part fault` label.
fn rows(out: &str) -> Vec<(String, String)> {
    out.lines()
        .take_while(|l| !l.is_empty())
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split(" | ").map(str::trim).collect();
            (format!("{} {}", c[0], c[1]), c[2].to_owned())
        })
        .collect()
}

fn read_json(path: &std::path::Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("JSON file")).expect("JSON")
}

/// Errors of `v` against the JSON Schema subset of `robust.schema.json`: `type`, `enum`,
/// `required`, `properties`, `additionalProperties: false`, `items`, `minimum`, local
/// `$ref`.
fn schema_errors(root: &Value, schema: &Value, v: &Value, at: &str) -> Vec<String> {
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

fn validate_with(schema: &Value, v: &Value) -> Vec<String> {
    schema_errors(schema, schema, v, "$")
}

fn schema() -> Value {
    serde_json::from_str(&fs::read_to_string(SCHEMA).expect("schema")).expect("schema JSON")
}

#[test]
fn c1_open_and_short_of_both_resistors_break_the_check() {
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &[]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        rows(&r.out),
        [
            ("- baseline", "pass"),
            ("R1 open", "breaks: vout"),
            ("R1 short", "breaks: vout"),
            ("R2 open", "breaks: vout"),
            ("R2 short", "breaks: vout"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    assert!(r
        .out
        .ends_with("robust: 4 faults, 4 break at least one check\n"));
}

#[test]
fn c2_drift_of_5_percent_breaks_nothing() {
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &["--faults", "drift", "--drift", "5"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        rows(&r.out),
        [
            ("- baseline", "pass"),
            ("R1 drift +5%", "pass"),
            ("R1 drift -5%", "pass"),
            ("R2 drift +5%", "pass"),
            ("R2 drift -5%", "pass"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    assert!(r
        .out
        .ends_with("robust: 4 faults, 0 break at least one check\n"));
}

#[test]
fn drift_of_60_percent_breaks_the_check() {
    // 10 V * 16k / (4k + 16k) = 8 V: out of 4.5 V to 5.5 V.
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &["--faults", "drift", "--drift", "60"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r
        .out
        .ends_with("robust: 4 faults, 4 break at least one check\n"));
}

#[test]
fn named_source_gets_faults() {
    let mut s = Scratch::new();
    let r = robust(
        &mut s,
        DIVIDER,
        &["--parts", "v1", "--faults", "short,drift"],
    );
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        rows(&r.out),
        [
            ("- baseline", "pass"),
            ("V1 short", "breaks: vout"),
            ("V1 drift +20%", "breaks: vout"),
            ("V1 drift -20%", "breaks: vout"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
}

#[test]
fn c3_drift_out_of_range_is_e1313() {
    let mut s = Scratch::new();
    for d in ["0", "100", "-5", "150", "x", ""] {
        let r = robust(&mut s, DIVIDER, &["--drift", d]);
        assert_eq!(r.code, 2, "--drift {d}");
        assert_eq!(
            r.err,
            "mspice: error E1313: --drift must be > 0 and < 100\nRun 'mspice --help' for usage.\n"
        );
        assert!(r.out.is_empty());
    }
}

#[test]
fn c4_unknown_part_is_e1312() {
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &["--parts", "R1,R9"]);
    assert_eq!(r.code, 2);
    assert_eq!(
        r.err,
        "mspice: error E1312: unknown part 'R9'\nRun 'mspice --help' for usage.\n"
    );
    assert!(r.out.is_empty());
}

#[test]
fn parts_limits_the_faults() {
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &["--parts", "r2"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r
        .out
        .ends_with("robust: 2 faults, 2 break at least one check\n"));
}

#[test]
fn c5_netlist_without_check_is_e1310() {
    let mut s = Scratch::new();
    let text = DIVIDER.replace(".check vout min=4.5 max=5.5\n", "");
    let r = robust(&mut s, &text, &[]);
    assert_eq!(r.code, 1);
    assert!(
        r.err
            .ends_with("error E1310: robust needs at least one .check in the netlist\n"),
        "{}",
        r.err
    );
    assert!(r.out.is_empty());
}

#[test]
fn c6_failing_baseline_is_e1311() {
    let mut s = Scratch::new();
    let text = DIVIDER.replace("min=4.5 max=5.5", "min=1 max=2");
    let r = robust(&mut s, &text, &[]);
    assert_eq!(r.code, 1);
    assert!(
        r.err.ends_with(
            "error E1311: baseline run fails check 'vout'; fix it before the robustness test\n"
        ),
        "{}",
        r.err
    );
    assert!(r.out.is_empty());
}

#[test]
fn c7_json_is_valid_and_summary_printed() {
    let mut s = Scratch::new();
    let json = s.path("r.json");
    let r = robust(&mut s, DIVIDER, &["--json", json.to_str().expect("path")]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r
        .out
        .ends_with("robust: 4 faults, 4 break at least one check\n"));
    let v = read_json(&json);
    let _ = fs::remove_file(&json);
    assert_eq!(validate_with(&schema(), &v), Vec::<String>::new());
    assert_eq!(v["summary"]["faults"], 4);
    assert_eq!(v["summary"]["breaking"], 4);
    assert_eq!(v["variants"][0]["part"], "R1");
    assert_eq!(v["variants"][0]["fault"], "open");
    assert_eq!(v["variants"][0]["failed_checks"][0], "vout");
    assert_eq!(v["parts"][1]["part"], "R2");
    assert_eq!(v["parts"][1]["breaking"], 2);
    let base = v["baseline"]["measurements"][0]["value"]
        .as_f64()
        .expect("value");
    assert!((base - 5.0).abs() < 1e-6, "{base}");
}

#[test]
fn c8_schema_rejects_a_missing_required_field() {
    let mut s = Scratch::new();
    let json = s.path("r.json");
    let r = robust(&mut s, DIVIDER, &["--json", json.to_str().expect("path")]);
    assert_eq!(r.code, 0, "{}", r.err);
    let v = read_json(&json);
    let _ = fs::remove_file(&json);
    let mut bad = v.clone();
    bad.as_object_mut().expect("object").remove("summary");
    assert_eq!(
        validate_with(&schema(), &bad),
        ["$: required 'summary' missing"]
    );
    let mut bad = v.clone();
    bad["variants"][2]
        .as_object_mut()
        .expect("variant")
        .remove("failed_checks");
    assert_eq!(
        validate_with(&schema(), &bad),
        ["$.variants[2]: required 'failed_checks' missing"]
    );
    let mut bad = v;
    bad["variants"][0]["result"] = Value::from("maybe");
    assert_eq!(validate_with(&schema(), &bad).len(), 1);
}

#[test]
fn c9_variant_without_convergence_breaks_and_run_continues() {
    let mut s = Scratch::new();
    let json = s.path("r.json");
    let r = robust(&mut s, SQRT, &["--json", json.to_str().expect("path")]);
    assert_eq!(r.code, 0, "{}", r.err);
    let v = read_json(&json);
    let _ = fs::remove_file(&json);
    let variants = v["variants"].as_array().expect("variants");
    let label = |x: &Value| {
        format!(
            "{} {}",
            x["part"].as_str().expect("part"),
            x["fault"].as_str().expect("fault")
        )
    };
    let failed: Vec<String> = variants
        .iter()
        .filter(|x| !x["error"].is_null())
        .map(label)
        .collect();
    assert_eq!(failed, ["R1 short", "R2 open"]);
    for x in variants.iter().filter(|x| !x["error"].is_null()) {
        assert_eq!(x["result"], "breaks");
        assert_eq!(x["error"]["code"], "E1013");
        assert!(x["error"]["message"]
            .as_str()
            .expect("message")
            .starts_with("simulation failed: MNA has NaN or infinite coefficients"));
        assert!(x["measurements"].as_array().expect("array").is_empty());
    }
    // The run went on after the failures: all 8 variants have a result.
    assert_eq!(variants.len(), 8);
    assert_eq!(
        rows(&r.out)[2],
        (
            "R1 short".to_owned(),
            "breaks: no convergence (E1013: simulation failed: MNA has NaN or infinite coefficients (t=0 s, dt=9.54e-14 s))".to_owned()
        )
    );
    assert!(r
        .out
        .ends_with("robust: 8 faults, 4 break at least one check\n"));
}

#[test]
fn c10_json_is_the_same_for_1_and_8_threads() {
    let mut s = Scratch::new();
    let path = s.write("t.cir", BJT);
    let mut texts = Vec::new();
    for t in ["1", "8"] {
        let json = s.path(&format!("r{t}.json"));
        let r = cli(&[
            "robust",
            &path,
            "--faults",
            "open,short,drift",
            "--threads",
            t,
            "--json",
            json.to_str().expect("path"),
        ]);
        assert_eq!(r.code, 0, "{}", r.err);
        texts.push((r.out, fs::read(&json).expect("JSON")));
        let _ = fs::remove_file(&json);
    }
    assert_eq!(texts[0], texts[1]);
}

#[test]
fn c11_zero_threads_is_e1314() {
    let mut s = Scratch::new();
    for t in ["0", "-1", "two"] {
        let r = robust(&mut s, DIVIDER, &["--threads", t]);
        assert_eq!(r.code, 2, "--threads {t}");
        assert_eq!(
            r.err,
            "mspice: error E1314: --threads must be a whole number of at least 1\nRun 'mspice --help' for usage.\n"
        );
    }
}

#[test]
fn c12_three_pin_part_has_three_shorts() {
    let mut s = Scratch::new();
    let r = robust(&mut s, BJT, &["--parts", "Q1", "--faults", "short"]);
    assert_eq!(r.code, 0, "{}", r.err);
    let labels: Vec<String> = rows(&r.out).into_iter().map(|(l, _)| l).collect();
    assert_eq!(
        labels,
        [
            "- baseline",
            "Q1 short pins 1-2",
            "Q1 short pins 1-3",
            "Q1 short pins 2-3"
        ]
    );
    assert!(r.out.contains("robust: 3 faults, "));
}

#[test]
fn c13_baseline_is_the_first_row() {
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &[]);
    let mut lines = r.out.lines();
    assert_eq!(lines.next(), Some("part | fault    | result"));
    assert_eq!(lines.next(), Some("-    | baseline | pass"));
    assert_eq!(lines.next(), Some("R1   | open     | breaks: vout"));
}

#[test]
fn c14_converging_variant_is_not_marked_no_convergence() {
    let mut s = Scratch::new();
    let json = s.path("r.json");
    let r = robust(&mut s, DIVIDER, &["--json", json.to_str().expect("path")]);
    assert_eq!(r.code, 0, "{}", r.err);
    let v = read_json(&json);
    let _ = fs::remove_file(&json);
    for x in v["variants"].as_array().expect("variants") {
        assert!(x["error"].is_null(), "{x}");
    }
    assert!(!r.out.contains("no convergence"));
}

#[test]
fn unknown_fault_and_usage_errors() {
    let mut s = Scratch::new();
    let r = robust(&mut s, DIVIDER, &["--faults", "open,melt"]);
    assert_eq!(r.code, 2);
    assert_eq!(
        r.err,
        "mspice: error E1315: unknown fault 'melt'; known: open, short, drift\nRun 'mspice --help' for usage.\n"
    );
    let r = cli(&["robust"]);
    assert_eq!(
        (r.code, r.err.as_str()),
        (
            2,
            "mspice: error: robust needs a netlist file\nRun 'mspice --help' for usage.\n"
        )
    );
    let r = robust(&mut s, DIVIDER, &["--json"]);
    assert_eq!(
        (r.code, r.err.as_str()),
        (
            2,
            "mspice: error: option --json needs a file name\nRun 'mspice --help' for usage.\n"
        )
    );
    let r = robust(&mut s, DIVIDER, &["--fast"]);
    assert_eq!(
        (r.code, r.err.as_str()),
        (
            2,
            "mspice: error: unknown option '--fast'\nRun 'mspice --help' for usage.\n"
        )
    );
}

#[test]
fn missing_netlist_is_exit_1() {
    let r = cli(&["robust", "no-such-file.cir"]);
    assert_eq!(r.code, 1);
    assert_eq!(r.err, "mspice: error: cannot read 'no-such-file.cir'\n");
}

#[test]
fn rc_example_runs() {
    // RC low pass of examples/ with a drift that keeps its checks.
    let path = format!("{ROOT}/examples/rc-lowpass/circuit.cir");
    let r = cli(&["robust", &path, "--faults", "drift", "--drift", "1"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.contains("robust: 4 faults, "), "{}", r.out);
}
