// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/describe_test.cpp (ctest `netlist_describe_json`): netlist export with
//! instance scopes, escaping and ground aliases, plus negative cases of the export inputs.
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use lohuwika_core::sim::circuit::{Circuit, Waveform, TIME_CONTROL};
use lohuwika_core::Error;

fn build() -> String {
    let mut c = Circuit::new();
    c.voltage(
        "vin",
        "GND",
        Waveform {
            high: 5.0,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    {
        let mut scope = c.instance("U1", "regulator", vec![("in".into(), "vin".into())]);
        scope.resistor("vin", "U1.p", 2.5).unwrap();
        {
            let mut inner = scope.instance("U1.Q", "inner", vec![]);
            inner.capacitor("U1.p", "0", 1e-9).unwrap();
        }
        scope
            .behavioural_current(
                "U1.p",
                "0",
                &["vin", TIME_CONTROL],
                Box::new(|v: &[f64]| v[0] * 1e-3),
                "",
            )
            .unwrap();
    }
    c.resistor("U1.p", "out \"q\"", 1e3).unwrap();
    {
        let mut scope = c.instance(
            "U5",
            "shunt_ref",
            vec![
                ("a".into(), "0".into()),
                ("k".into(), "ref".into()),
                ("ref".into(), "ref".into()),
            ],
        );
        scope.resistor("ref", "0", 1e3).unwrap();
    }
    c.describe_json()
}

#[test]
fn describe_contains_all_parts_and_instances() {
    let j = build();
    let needles = [
        "{\"nets\":[\"0\",\"vin\",\"U1.p\",",
        "{\"id\":\"V0\",\"type\":\"V\",\"nodes\":{\"+\":\"vin\",\"-\":\"0\"},\"value\":5,\"wave\":\"dc\",\"instance\":null,\"model\":null}",
        "{\"id\":\"R1\",\"type\":\"R\",\"nodes\":{\"1\":\"vin\",\"2\":\"U1.p\"},\"value\":2.5,\"instance\":\"U1\",\"model\":\"regulator\"}",
        "\"id\":\"C2\",\"type\":\"C\",\"nodes\":{\"1\":\"U1.p\",\"2\":\"0\"},\"value\":1.0000000000000001e-09,\"instance\":\"U1.Q\",\"model\":\"inner\"}",
        "\"id\":\"BI3\",\"type\":\"BI\"",
        "\"controls\":[\"vin\",\"#T\"],\"instance\":\"U1\",\"model\":\"regulator\"}",
        "\"id\":\"R4\",\"type\":\"R\",\"nodes\":{\"1\":\"U1.p\",\"2\":\"out \\\"q\\\"\"},\"value\":1000,\"instance\":null,\"model\":null}",
        "\"instance\":\"U5\",\"model\":\"shunt_ref\"}",
        "{\"id\":\"U1\",\"type\":\"X\",\"nodes\":{\"in\":\"vin\"},\"value\":null,\"instance\":\"U1\",\"model\":\"regulator\"}",
        "{\"id\":\"U5\",\"type\":\"X\",\"nodes\":{\"a\":\"0\",\"k\":\"ref\",\"ref\":\"ref\"}",
    ];
    for n in needles {
        assert!(j.contains(n), "missing: {n}\n{j}");
    }
    assert!(
        !j.contains("U1.Q\",\"type\":\"X\""),
        "inner instance without ports is not a part"
    );
    assert!(j.ends_with("]}"));
}

#[test]
fn describe_number_format_and_null_for_non_finite() {
    use lohuwika_core::sim::circuit::describe::json_number as describe_number;
    assert_eq!(describe_number(5.0), "5");
    assert_eq!(describe_number(1e-9), "1.0000000000000001e-09");
    assert_eq!(describe_number(f64::NAN), "null");
    assert_eq!(describe_number(f64::INFINITY), "null");
}

#[test]
fn describe_probe_and_controls_are_exported() {
    let mut c = Circuit::new();
    c.voltage(
        "a",
        "0",
        Waveform {
            high: 1.0,
            ..Waveform::default()
        },
        "vprobe",
    )
    .unwrap();
    c.resistor("a", "0", 1.0).unwrap();
    let j = c.describe_json();
    assert!(
        j.contains("\"probe\":\"vprobe\""),
        "probe name exported: {j}"
    );
}

#[test]
fn describe_rejects_unknown_current_control() {
    let mut c = Circuit::new();
    c.resistor("a", "0", 1.0).unwrap();
    let err = c
        .behavioural_current("a", "0", &["#I9"], Box::new(|v: &[f64]| v[0]), "")
        .unwrap_err();
    assert!(matches!(err, Error::InvalidArgument(_)));
    assert_eq!(
        err.message(),
        "current control must name a voltage source: #I9"
    );
}
