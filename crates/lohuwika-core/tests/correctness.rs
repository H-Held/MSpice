// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/correctness_test.cpp (ctests `correctness_gnd`, `correctness_bdf2`,
//! `correctness_nmos`, `correctness_led`): ground aliases, BDF2 step control, a MOSFET load line
//! against an independent bisection oracle, and a stable LED-clamped ladder.
#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for independent reference values, not for engine input
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use lohuwika_core::sim::circuit::{Circuit, Method, Settings, Waveform};
use lohuwika_core::Error;

/// Drain voltage of the resistor/MOS load line at `gate` (independent bisection oracle).
fn drain(gate: f64) -> f64 {
    let (mut lo, mut hi) = (0.0_f64, 12.0_f64);
    for _ in 0..70 {
        let vd = (lo + hi) / 2.0;
        let ov = gate - 2.0;
        let id = if ov <= 0.0 {
            0.0
        } else {
            (if vd < ov {
                0.5 * (ov * vd - 0.5 * vd * vd)
            } else {
                0.25 * ov * ov
            }) * (1.0 + 0.01 * vd)
        };
        if id > (12.0 - vd) / 100.0 {
            hi = vd;
        } else {
            lo = vd;
        }
    }
    (lo + hi) / 2.0
}

#[test]
fn ground_aliases_and_trace_driver_on_ground() {
    let mut c = Circuit::new();
    for name in ["0", "GND", "gnd", "Gnd", "gNd"] {
        assert_eq!(c.node(name), 0, "{name} is ground");
    }
    c.voltage(
        "IN",
        "gnd",
        Waveform {
            high: 5.0,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    c.resistor("IN", "OuT", 1000.0).unwrap();
    c.resistor("OuT", "GnD", 1000.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 1e-5,
            max_step: 1e-6,
            ..Settings::default()
        })
        .unwrap();
    assert_eq!(r.nodes.len(), 3);
    assert!((r.samples.last().unwrap().volts[2] - 2.5).abs() <= 1e-9);
    let err = c
        .trace_driver(
            "OUT",
            "gNd",
            &[lohuwika_core::sim::circuit::WavePoint {
                time: 0.0,
                volts: 0.0,
            }],
            100.0,
        )
        .unwrap_err();
    assert!(matches!(err, Error::InvalidArgument(_)));
}

#[test]
fn bdf2_steps_are_bounded_and_shortened_at_the_edge() {
    let mut c = Circuit::new();
    let w = Waveform {
        pulse: true,
        delay: 10.5e-6,
        high: 1.0,
        on: 1.0,
        period: 2.0,
        ..Waveform::default()
    };
    c.voltage("IN", "0", w, "").unwrap();
    c.resistor("IN", "OUT", 1000.0).unwrap();
    c.capacitor("OUT", "0", 1e-6).unwrap();
    let r = c
        .run(&Settings {
            stop: 100e-6,
            max_step: 10e-6,
            method: Method::BDF2,
            ..Settings::default()
        })
        .unwrap();
    let mut previous = 0.0_f64;
    let mut shortened = false;
    for pair in r.samples.windows(2) {
        let dt = pair[1].time - pair[0].time;
        assert!(
            !(previous > 0.0 && dt > 2.0 * previous * (1.0 + 1e-8)),
            "BDF2 step grew more than 2x"
        );
        if dt < 0.75e-6 {
            shortened = true;
        }
        assert!(pair[1].volts[2].is_finite());
        previous = dt;
    }
    assert!(shortened, "a step lands on the edge");
    assert!(r.samples.last().unwrap().volts[2] > 0.0);
}

#[test]
fn nmos_load_line_matches_oracle() {
    let w = Waveform {
        pulse: true,
        high: 5.0,
        delay: 10e-6,
        rise: 100e-9,
        fall: 100e-9,
        on: 50e-6,
        period: 100e-6,
        ..Waveform::default()
    };
    let mut c = Circuit::new();
    c.voltage(
        "VDD",
        "0",
        Waveform {
            high: 12.0,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    c.voltage("G", "0", w.clone(), "").unwrap();
    c.resistor("VDD", "D", 100.0).unwrap();
    c.nmos("D", "G", "0", 0.5, 2.0, 0.01).unwrap();
    let r = c
        .run(&Settings {
            stop: 70e-6,
            max_step: 10e-9,
            method: Method::BackwardEuler,
            ..Settings::default()
        })
        .unwrap();
    let mut worst = 0.0_f64;
    for i in 2..r.samples.len() {
        let a = &r.samples[i - 1];
        let b = &r.samples[i];
        for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let t = a.time + f * (b.time - a.time);
            let model = a.volts[3] + f * (b.volts[3] - a.volts[3]);
            worst = worst.max((model - drain(w.at(t))).abs());
        }
    }
    println!("max oracle error V={worst} samples={}", r.samples.len());
    assert!(worst <= 0.01, "oracle error {worst}");
    assert!(r.rejected > 0, "the edges must reject steps");
}

#[test]
fn led_clamp_ladder_stays_finite_and_bounded() {
    // Independent DC diode equation at exponent > 40 (the old continuation was wrong).
    let mut dc_c = Circuit::new();
    dc_c.current("0", "LED", 1e-3).unwrap();
    dc_c.diode("LED", "0", 1e-25, 0.0517).unwrap();
    let r = dc_c
        .run(&Settings {
            stop: 2e-8,
            max_step: 2e-8,
            ..Settings::default()
        })
        .unwrap();
    let expected = 0.0517 * (1e-3_f64 / 1e-25).ln_1p();
    assert!((r.samples.last().unwrap().volts[1] - expected).abs() <= 1e-6);

    for channels in [1, 6] {
        let mut c = Circuit::new();
        let w = Waveform {
            pulse: true,
            high: 5.0,
            delay: 1e-6,
            rise: 100e-9,
            fall: 100e-9,
            on: 1e-6,
            period: 4e-6,
            ..Waveform::default()
        };
        c.voltage(
            "VIN",
            "0",
            Waveform {
                high: 24.0,
                ..Waveform::default()
            },
            "",
        )
        .unwrap();
        c.voltage("G", "0", w, "").unwrap();
        for j in 0..channels {
            let prefix = format!("L{j}_");
            c.resistor("VIN", &format!("{prefix}0"), 150.0).unwrap();
            for k in 0..6 {
                c.diode(
                    &format!("{prefix}{k}"),
                    &format!("{prefix}{}", k + 1),
                    1e-25,
                    0.0517,
                )
                .unwrap();
            }
            c.nmos(&format!("{prefix}6"), "G", "0", 0.5, 2.0, 0.01)
                .unwrap();
        }
        let s = Settings {
            stop: 7e-6,
            max_step: 20e-9,
            method: Method::BackwardEuler,
            ..Settings::default()
        };
        let wave = c.run(&s).unwrap();
        for sample in &wave.samples {
            for &v in &sample.volts {
                assert!(
                    v.is_finite() && (-1e-3..=24.001).contains(&v),
                    "voltage {v} out of range"
                );
            }
        }
        assert!((wave.samples.last().unwrap().time - s.stop).abs() <= 1e-12);
    }
}
