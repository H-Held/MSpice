// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! The conformance vectors of `docs/protocol/conformance/` through the receive checks of
//! the engine client (LoHuWiKa#057): handshake agreement, message type, capability, fields,
//! time inside the horizon. The engine does not offer `power`; the vectors set the agreed
//! capabilities themselves.
#![allow(clippy::unwrap_used)]

use lohuwika_cosim::protocol::{
    agree, capability_of, check_time, decode, message_type, not_agreed, Incoming, ProtocolError,
};
use lohuwika_cosim::value::{from_json, Value};

const VECTORS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/protocol/conformance/power.jsonl"
);

fn strings(v: &Value) -> Vec<String> {
    match v {
        Value::List(l) => l
            .iter()
            .map(|x| match x {
                Value::Text(t) => t.clone(),
                _ => panic!("not text"),
            })
            .collect(),
        _ => panic!("not a list"),
    }
}

fn uint(v: &Value) -> u64 {
    match v {
        Value::Uint(n) => *n,
        _ => panic!("not an integer"),
    }
}

/// The receive checks in the order of the client (`Session::recv`).
fn receive(
    state: &str,
    agreed: &[String],
    t_acc: u64,
    until: u64,
    m: &Value,
) -> Result<(), ProtocolError> {
    let ty = message_type(m)?;
    if state != "running" {
        return Err(ProtocolError::unexpected(ty, state));
    }
    if let Some(cap) = capability_of(ty) {
        if !agreed.iter().any(|a| a == cap) {
            return Err(not_agreed(ty, cap));
        }
    }
    match decode(ty, m)? {
        Incoming::Power { t, .. } => check_time(t, t_acc, until),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn power_vectors() {
    let text = std::fs::read_to_string(VECTORS).unwrap();
    let mut n = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let v = from_json(line.as_bytes()).unwrap();
        let case = match v.get("case") {
            Some(Value::Text(t)) => t.clone(),
            _ => panic!("case"),
        };
        let agreed = strings(v.get("agreed").unwrap());
        match v.get("kind") {
            Some(Value::Text(k)) if k == "handshake" => {
                let engine = strings(v.get("engine").unwrap());
                let engine: Vec<&str> = engine.iter().map(String::as_str).collect();
                let endpoint = strings(v.get("endpoint").unwrap());
                assert_eq!(agree(&engine, &endpoint), agreed, "{case}");
            }
            Some(Value::Text(k)) if k == "message" => {
                let state = match v.get("state") {
                    Some(Value::Text(s)) => s.clone(),
                    _ => panic!("state"),
                };
                let got = receive(
                    &state,
                    &agreed,
                    uint(v.get("t_acc").unwrap()),
                    uint(v.get("until").unwrap()),
                    v.get("message").unwrap(),
                );
                match v.get("expect").unwrap() {
                    Value::Text(a) if a == "accept" => assert_eq!(got, Ok(()), "{case}"),
                    e => {
                        let code = match e.get("code") {
                            Some(Value::Text(c)) => c.clone(),
                            _ => panic!("code"),
                        };
                        let want = match e.get("text") {
                            Some(Value::Text(c)) => c.clone(),
                            _ => panic!("text"),
                        };
                        let got = got.unwrap_err();
                        assert_eq!(
                            (got.code, got.text.as_str()),
                            (code.as_str(), want.as_str()),
                            "{case}"
                        );
                    }
                }
            }
            _ => panic!("{case}: kind"),
        }
        n += 1;
    }
    assert_eq!(n, 23);
}

// Negative: a changed expectation is found.
#[test]
fn a_wrong_time_is_found() {
    assert!(check_time(999, 1000, 2000).is_err());
    assert!(check_time(2001, 1000, 2000).is_err());
    assert_eq!(check_time(1000, 1000, 2000), Ok(()));
    assert_eq!(check_time(2000, 1000, 2000), Ok(()));
}
