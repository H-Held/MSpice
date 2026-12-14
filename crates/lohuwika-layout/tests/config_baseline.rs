// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Config (R3), addressing (R4), baseline (R6), exit codes (R7): eval checks C4, C5, C6, C9, C10.

mod common;

use std::fs;

use common::{error, info, json, Dir};
use lohuwika_layout::{baseline_path, run, EXIT_NO_BASELINE};
use serde_json::{json, Value};

const CONFIG: &str = r#"# test config
[compare]
same_percent = 1.0

[[info.entry]]
name = "power"
nets = ["VCC", "GND"]

[[info.entry]]
name = "signal"
nets = ["SIG"]
pads = ["U1.2"]

[[info.entry]]
name = "driver"
refs = ["U1"]

[[group]]
name = "a"
members = ["power"]

[[group]]
name = "b"
members = ["signal", "driver"]
"#;

fn names(v: &Value) -> Vec<String> {
    v["results"]["entries"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| e["name"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn c4_group_limits_the_entries() {
    let d = Dir::new("c4");
    let board = d.copy("two_layer_small.kicad_pcb");
    let cfg = d.write("cfg.toml", CONFIG);
    let mut o = info(&board);
    o.config = Some(cfg.clone());
    assert_eq!(names(&json(&o)), vec!["power", "signal", "driver"]);
    o.group = Some("a".to_owned());
    let v = json(&o);
    assert_eq!(names(&v), vec!["power"]);
    assert_eq!(v["group"], "a");
    let e = &v["results"]["entries"][0];
    // VCC 3 pads + GND 3 pads; tracks of VCC; via of GND.
    assert_eq!((&e["pads"], &e["vias"]), (&json!(6), &json!(1)));
    assert!((e["track_length_mm"].as_f64().unwrap_or(0.0) - 15.5508).abs() < 1e-3);
    o.group = Some("b".to_owned());
    let v = json(&o);
    assert_eq!(names(&v), vec!["signal", "driver"]);
    // signal: SIG pads U1.2, R1.2, R2.1 plus U1.2 again: 3. driver: all 8 pads of U1.
    assert_eq!(v["results"]["entries"][0]["pads"], 3);
    assert_eq!(v["results"]["entries"][1]["pads"], 8);
    assert_eq!(v["config"], "cfg.toml");
    assert_eq!(v["config_sha256"].as_str().map(str::len), Some(64));
}

#[test]
fn c4_default_config_next_to_the_board() {
    let d = Dir::new("c4-default");
    let board = d.copy("two_layer_small.kicad_pcb");
    d.write("lohuwika-layout.toml", CONFIG);
    let v = json(&info(&board));
    assert_eq!(v["config"], "lohuwika-layout.toml");
    assert_eq!(names(&v).len(), 3);
}

#[test]
fn c4_unknown_group() {
    let d = Dir::new("c4-neg");
    let board = d.copy("two_layer_small.kicad_pcb");
    let mut o = info(&board);
    o.group = Some("x".to_owned());
    assert_eq!(error(&o).to_string(), "error E0703: unknown group 'x'");
    d.write("lohuwika-layout.toml", CONFIG);
    assert_eq!(error(&o).to_string(), "error E0703: unknown group 'x'");
}

#[test]
fn c5_unknown_key_names_file_and_line() {
    let d = Dir::new("c5");
    let board = d.copy("two_layer_small.kicad_pcb");
    for (text, key, line) in [
        ("[[info.entry]]\nname = \"p\"\ncolour = 1\n", "colour", 3),
        ("# c\ncolour = 1\n", "colour", 2),
        ("[compare]\nsame = 2\n", "same", 2),
        (
            "[[group]]\nname = \"g\"\nmembers = []\nlist = []\n",
            "list",
            4,
        ),
        ("[loops]\n", "loops", 1),
        ("[info]\nentries = []\n", "entries", 2),
    ] {
        let cfg = d.write("c.toml", text);
        let mut o = info(&board);
        o.config = Some(cfg.clone());
        let e = error(&o);
        assert_eq!(e.exit, 1);
        assert_eq!(
            e.to_string(),
            format!(
                "error E0702: unknown key '{key}' in {}:{line}",
                cfg.display()
            ),
            "{text}"
        );
    }
}

#[test]
fn invalid_config_values() {
    let d = Dir::new("c5-invalid");
    let board = d.copy("two_layer_small.kicad_pcb");
    for (text, msg) in [
        ("[[info.entry]]\nnets = [\"VCC\"]\n", "1: 'name' missing"),
        (
            "[[info.entry]]\nname = \"p\"\nnets = \"VCC\"\n",
            "3: 'nets' must be an array of strings",
        ),
        (
            "[compare]\nsame_percent = -1\n",
            "2: same_percent must be a number >= 0",
        ),
        (
            "[[info.entry]]\nname = \"p\"\n[[group]]\nname = \"p\"\nmembers = []\n",
            "3: name 'p' used twice",
        ),
        ("info = 3\n", "1: 'info' must be a table"),
    ] {
        let cfg = d.write("c.toml", text);
        let mut o = info(&board);
        o.config = Some(cfg.clone());
        assert_eq!(
            error(&o).to_string(),
            format!("error E0705: invalid config {}:{msg}", cfg.display()),
            "{text}"
        );
    }
    let cfg = d.write("c.toml", "[compare\n");
    let mut o = info(&board);
    o.config = Some(cfg.clone());
    let e = error(&o).to_string();
    assert!(
        e.starts_with(&format!(
            "error E0705: invalid config {}:1: ",
            cfg.display()
        )),
        "{e}"
    );
    let missing = d.path().join("nope.toml");
    o.config = Some(missing.clone());
    let e = error(&o).to_string();
    assert!(
        e.starts_with(&format!(
            "error E0705: cannot read config '{}': ",
            missing.display()
        )),
        "{e}"
    );
}

#[test]
fn c6_unknown_names() {
    let d = Dir::new("c6");
    let board = d.copy("two_layer_small.kicad_pcb");
    for (text, msg) in [
        (
            "[[info.entry]]\nname = \"p\"\npads = [\"U9.1\"]\n",
            "unknown pad 'U9.1'",
        ),
        (
            "[[info.entry]]\nname = \"p\"\npads = [\"U1.99\"]\n",
            "unknown pad 'U1.99'",
        ),
        (
            "[[info.entry]]\nname = \"p\"\nnets = [\"VDD\"]\n",
            "unknown net 'VDD'",
        ),
        (
            "[[info.entry]]\nname = \"p\"\nrefs = [\"Q1\"]\n",
            "unknown ref 'Q1'",
        ),
        (
            "[[group]]\nname = \"g\"\nmembers = [\"nothing\"]\n",
            "unknown entry 'nothing'",
        ),
    ] {
        let cfg = d.write("c.toml", text);
        let mut o = info(&board);
        o.config = Some(cfg);
        let e = error(&o);
        assert_eq!(
            (e.exit, e.to_string()),
            (1, format!("error E0703: {msg}")),
            "{text}"
        );
    }
}

#[test]
fn c9_baseline_compare_after_moving_a_footprint() {
    let d = Dir::new("c9");
    let board = d.copy("two_layer_small.kicad_pcb");
    let mut o = info(&board);
    o.save_baseline = true;
    let saved = run(&o).expect("save").stdout;
    let base = baseline_path(&board, "info", None);
    assert_eq!(
        base,
        d.path().join(".lohuwika-layout").join("baseline-info.json")
    );
    assert_eq!(fs::read_to_string(&base).expect("baseline"), saved);

    // Unchanged: every value same, no warning.
    let mut c = info(&board);
    c.compare = true;
    let v = json(&c);
    assert_eq!(v["warnings"], json!([]));
    assert_eq!(
        v["results"]["counts"]["vias"],
        json!({"baseline": 2, "now": 2, "delta": 0, "delta_percent": 0.0, "trend": "same"})
    );
    assert_eq!(
        v["compare"]["baseline"],
        ".lohuwika-layout/baseline-info.json"
    );

    // Move R1 by 1 mm in x.
    let text = fs::read_to_string(&board).expect("read");
    assert_eq!(
        text.matches("\t\t(at 10 10)\n").count(),
        1,
        "R1 position is unique"
    );
    fs::write(&board, text.replace("\t\t(at 10 10)\n", "\t\t(at 11 10)\n")).expect("write");
    let v = json(&c);
    assert_eq!(
        v["warnings"],
        json!(["board changed since baseline (sha256 differs)"])
    );
    let r1 = v["results"]["footprints"]
        .as_array()
        .and_then(|a| a.iter().find(|f| f["ref"] == "R1"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(r1["x_mm"]["baseline"], 10.0);
    assert_eq!(r1["x_mm"]["now"], 11.0);
    assert_eq!(r1["x_mm"]["delta"], 1.0);
    assert_eq!(r1["x_mm"]["delta_percent"], 10.0);
    assert_eq!(r1["x_mm"]["trend"], "changed");
    assert_eq!(r1["y_mm"]["trend"], "same");
    // Every number of the results has a trend.
    fn all_trends(v: &Value, path: &str, missing: &mut Vec<String>) {
        match v {
            Value::Object(m) if m.contains_key("trend") => {}
            Value::Object(m) => m
                .iter()
                .for_each(|(k, x)| all_trends(x, &format!("{path}.{k}"), missing)),
            Value::Array(a) => a
                .iter()
                .enumerate()
                .for_each(|(i, x)| all_trends(x, &format!("{path}[{i}]"), missing)),
            Value::Number(_) => missing.push(path.to_owned()),
            _ => {}
        }
    }
    let mut missing = Vec::new();
    all_trends(&v["results"], "results", &mut missing);
    assert!(missing.is_empty(), "numbers without trend: {missing:?}");
    // Text form shows the change.
    let mut t = c.clone();
    t.json = false;
    let text = run(&t).expect("text").stdout;
    assert!(
        text.contains("x_mm: 10.0000 -> 11.0000 (+1.0000, +10.0000 %, changed)"),
        "{text}"
    );
    assert!(
        text.contains("warning: board changed since baseline (sha256 differs)"),
        "{text}"
    );
}

#[test]
fn c9_new_and_gone_entries_and_same_percent() {
    let d = Dir::new("c9-list");
    let board = d.copy("two_layer_small.kicad_pcb");
    let mut o = info(&board);
    o.save_baseline = true;
    run(&o).expect("save");
    let text = fs::read_to_string(&board).expect("read");
    // Rename net SIG to DATA: SIG gone, DATA new.
    fs::write(&board, text.replace("(net \"SIG\")", "(net \"DATA\")")).expect("write");
    let mut c = info(&board);
    c.compare = true;
    let v = json(&c);
    let nets = v["results"]["nets"].as_array().cloned().unwrap_or_default();
    let by = |n: &str| {
        nets.iter()
            .find(|x| x["name"] == n)
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(by("DATA")["pads"]["trend"], "new");
    assert_eq!(by("DATA")["pads"]["baseline"], Value::Null);
    assert_eq!(by("SIG")["pads"]["trend"], "gone");
    assert_eq!(by("SIG")["pads"]["now"], Value::Null);
    // same_percent 50: a 10 % move is `same`.
    fs::write(&board, text.replace("\t\t(at 10 10)\n", "\t\t(at 11 10)\n")).expect("write");
    let cfg = d.write("lohuwika-layout.toml", "[compare]\nsame_percent = 50\n");
    let mut c = info(&board);
    c.compare = true;
    c.config = Some(cfg);
    let v = json(&c);
    assert!(v["warnings"]
        .as_array()
        .is_some_and(|w| w.contains(&json!("config changed since baseline (sha256 differs)"))));
    let r1 = v["results"]["footprints"]
        .as_array()
        .and_then(|a| a.iter().find(|f| f["ref"] == "R1"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(r1["x_mm"]["trend"], "same");
}

#[test]
fn c9_group_baseline_has_its_own_file() {
    let d = Dir::new("c9-group");
    let board = d.copy("two_layer_small.kicad_pcb");
    d.write("lohuwika-layout.toml", CONFIG);
    let mut o = info(&board);
    o.group = Some("a".to_owned());
    o.save_baseline = true;
    run(&o).expect("save");
    assert!(d
        .path()
        .join(".lohuwika-layout/baseline-info-a.json")
        .is_file());
    assert!(!d
        .path()
        .join(".lohuwika-layout/baseline-info.json")
        .exists());
}

#[test]
fn c10_compare_without_baseline() {
    let d = Dir::new("c10");
    let board = d.copy("two_layer_small.kicad_pcb");
    let mut c = info(&board);
    c.compare = true;
    let e = error(&c);
    let base = baseline_path(&board, "info", None);
    assert_eq!(e.exit, EXIT_NO_BASELINE);
    assert_eq!(
        e.to_string(),
        format!(
            "error E0704: no baseline at '{}'; run with --save-baseline first",
            base.display()
        )
    );
    assert!(!base.exists());
}

#[test]
fn broken_baseline_is_an_input_error() {
    let d = Dir::new("bad-base");
    let board = d.copy("two_layer_small.kicad_pcb");
    let base = baseline_path(&board, "info", None);
    fs::create_dir_all(base.parent().expect("dir")).expect("mkdir");
    fs::write(&base, "{broken").expect("write");
    let mut c = info(&board);
    c.compare = true;
    let e = error(&c);
    assert_eq!(e.exit, 1);
    assert!(
        e.to_string().starts_with(&format!(
            "error E0707: baseline '{}' is not valid JSON: ",
            base.display()
        )),
        "{e}"
    );
}

#[test]
fn baseline_that_cannot_be_written_is_e0708() {
    // Cleanup 084: E0708 had no test. `.lohuwika-layout` is a file, so its directory cannot
    // be created.
    let d = Dir::new("e0708");
    let board = d.copy("two_layer_small.kicad_pcb");
    d.write(".lohuwika-layout", "not a directory");
    let mut o = info(&board);
    o.save_baseline = true;
    let e = error(&o);
    assert_eq!(e.code, "E0708");
    assert_eq!(e.exit, 1);
    assert!(
        e.to_string()
            .starts_with("error E0708: cannot write baseline '"),
        "{e}"
    );
    // Positive pair: without the blocking file the baseline is written.
    fs::remove_file(d.path().join(".lohuwika-layout")).expect("remove");
    run(&o).expect("save");
    assert!(baseline_path(&board, "info", None).exists());
}

#[test]
fn route_section_is_left_to_lohuwika_route() {
    // LoHuWiKa#107: `[route.layers]` in the shared config does not break the layout tools;
    // a misspelt section name stays an error.
    let d = Dir::new("route-section");
    let board = d.copy("two_layer_small.kicad_pcb");
    let cfg = d.write("c.toml", "[route.layers]\n\"In1.Cu\" = \"blocked\"\n");
    let mut o = info(&board);
    o.config = Some(cfg);
    assert!(lohuwika_layout::run(&o).is_ok());
    let cfg = d.write("c2.toml", "[routes.layers]\n\"In1.Cu\" = \"blocked\"\n");
    let mut o = info(&board);
    o.config = Some(cfg.clone());
    assert_eq!(
        error(&o).to_string(),
        format!("error E0702: unknown key 'routes' in {}:1", cfg.display())
    );
}
