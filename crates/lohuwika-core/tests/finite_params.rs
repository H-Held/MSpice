// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#050: NMOS, diode and LED curve reject non-finite parameters like PMOS does.

use lohuwika_core::sim::circuit::{Circuit, LedCurve};
use lohuwika_core::Error;

const BAD: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

fn message(r: lohuwika_core::Result<()>) -> String {
    match r {
        Err(Error::InvalidArgument(m)) => m,
        other => panic!("expected InvalidArgument, got {other:?}"),
    }
}

#[test]
fn c1_nmos_rejects_each_non_finite_parameter() {
    for x in BAD {
        for (k, vth, lambda) in [(x, 0.7, 0.0), (1e-3, x, 0.0), (1e-3, 0.7, x)] {
            let mut c = Circuit::new();
            assert_eq!(
                message(c.nmos("d", "g", "0", k, vth, lambda)),
                "invalid NMOS parameters",
                "k {k} vth {vth} lambda {lambda}"
            );
        }
    }
}

#[test]
fn c2_nmos_accepts_finite_values_and_negative_vth() {
    let mut c = Circuit::new();
    c.nmos("d", "g", "0", 1e-3, 0.7, 0.0).expect("enhancement");
    c.nmos("d2", "g", "0", 1e-3, -1.0, 0.02)
        .expect("negative vth");
}

#[test]
fn c3_diode_rejects_non_finite_is_and_vt() {
    for x in [f64::NAN, f64::INFINITY] {
        for (is, vt) in [(x, 0.02585), (1e-14, x)] {
            let mut c = Circuit::new();
            assert_eq!(
                message(c.diode("a", "0", is, vt)),
                "invalid diode parameters",
                "is {is} vt {vt}"
            );
        }
    }
    let mut c = Circuit::new();
    c.diode("a", "0", 1e-14, 0.02585).expect("finite diode");
}

#[test]
fn c4_led_curve_rejects_infinite_k_s_p() {
    let good = LedCurve {
        k: 1.0,
        u0: 2.0,
        s: 0.1,
        p: 2.0,
        ..LedCurve::default()
    };
    let mut c = Circuit::new();
    c.led_strand("a", "0", &good, "").expect("finite curve");
    for x in [f64::INFINITY, f64::NAN] {
        for curve in [
            LedCurve { k: x, ..good },
            LedCurve { s: x, ..good },
            LedCurve { p: x, ..good },
        ] {
            let mut c = Circuit::new();
            assert_eq!(
                message(c.led_strand("a", "0", &curve, "")),
                "invalid LED curve parameters"
            );
        }
    }
}
