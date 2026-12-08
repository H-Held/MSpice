// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Port of tests/solver_fix_test.cpp (ctest `solver_regressions`): solver regressions (BJT
//! clamp, GMIN, backward-Euler restart) and the engine additions for SPICE import (current
//! waveforms, PULSE count, SIN, diode breakdown, BJT Vt, initial voltages, branch-current
//! probes, junction and diffusion charges). Negative cases of the C++ file are kept as Rust
//! assertions on the error variant and message.
#![allow(clippy::disallowed_methods)] // MSpice#009 R3: std maths only for independent reference values, not for engine input
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use mspice_core::sim::circuit::{
    BjtParams, Circuit, DiodeParams, Method, Sample, Settings, SimResult, WavePoint, Waveform,
};
use mspice_core::Error;

fn net_index(r: &SimResult, name: &str) -> usize {
    r.nodes
        .iter()
        .position(|n| n == name)
        .unwrap_or_else(|| panic!("missing net {name}"))
}

fn volts_at(r: &SimResult, name: &str, t: f64) -> f64 {
    let k = net_index(r, name);
    let mut best: &Sample = &r.samples[0];
    for x in &r.samples {
        if (x.time - t).abs() < (best.time - t).abs() {
            best = x;
        }
    }
    best.volts[k]
}

/// `|a - b| <= abs + rel * |b|`.
fn near(a: f64, b: f64, rel: f64, abs: f64) -> bool {
    (a - b).abs() <= abs + rel * b.abs()
}

fn zener_volts(m: &DiodeParams, supply: f64, r: f64) -> f64 {
    let mut c = Circuit::new();
    c.voltage(
        "P",
        "0",
        Waveform {
            high: -supply,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    c.resistor("P", "A", r).unwrap();
    c.diode_model("A", "0", m).unwrap();
    let s = Settings {
        stop: 1e-5,
        max_step: 1e-6,
        ..Settings::default()
    };
    let res = c.run(&s).unwrap();
    -res.samples.last().unwrap().volts[net_index(&res, "A")]
}

/// SPICE depletion charge (reference written independently of the engine).
fn depletion_charge(v: f64, cj0: f64, vj: f64, m: f64, fc: f64) -> f64 {
    if v < fc * vj {
        return vj * cj0 * (1.0 - (1.0 - v / vj).powf(1.0 - m)) / (1.0 - m);
    }
    let f1 = vj * (1.0 - (1.0 - fc).powf(1.0 - m)) / (1.0 - m);
    let f2 = (1.0 - fc).powf(1.0 + m);
    let f3 = 1.0 - fc * (1.0 + m);
    let d = fc * vj;
    cj0 * f1 + cj0 / f2 * (f3 * (v - d) + m / (2.0 * vj) * (v * v - d * d))
}

/// Charge delivered by probe current `k` between `t0` and `t1` (trapezoid quadrature).
fn probe_charge(r: &SimResult, k: usize, t0: f64, t1: f64) -> f64 {
    let mut q = 0.0;
    for w in r.samples.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if a.time >= t0 - 1e-15 && b.time <= t1 + 1e-15 {
            q += 0.5 * (a.amps[k] + b.amps[k]) * (b.time - a.time);
        }
    }
    q
}

fn wave(points: &[(f64, f64)]) -> Waveform {
    Waveform {
        trace: points
            .iter()
            .map(|&(time, volts)| WavePoint { time, volts })
            .collect(),
        ..Waveform::default()
    }
}

fn pulse(low: f64, high: f64, delay: f64, rise: f64, fall: f64, on: f64, period: f64) -> Waveform {
    Waveform {
        pulse: true,
        low,
        high,
        delay,
        rise,
        fall,
        on,
        period,
        ..Waveform::default()
    }
}

#[test]
fn npn_base_stays_below_knee() {
    // 5 V over 1 k into base, collector 1 k to 5 V; the real vbe stays below 0.9 V.
    let mut c = Circuit::new();
    c.voltage(
        "VCC",
        "0",
        Waveform {
            high: 5.0,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    c.resistor("VCC", "B", 1000.0).unwrap();
    c.resistor("VCC", "C", 1000.0).unwrap();
    c.npn("C", "B", "0", 1e-15, 100.0, 1.0, 0.02585).unwrap();
    let r = c
        .run(&Settings {
            stop: 1e-5,
            max_step: 1e-6,
            ..Settings::default()
        })
        .unwrap();
    let vb = r.samples.last().unwrap().volts[2];
    assert!(vb > 0.5 && vb < 0.9, "npn vbe={vb}");
}

#[test]
fn gmin_keeps_matrix_regular() {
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
    c.voltage("G", "0", Waveform::default(), "").unwrap();
    c.nmos("VDD", "G", "S", 0.1, 2.0, 0.0).unwrap();
    c.capacitor("S", "X", 1e-9).unwrap();
    c.resistor("X", "0", 1000.0).unwrap();
    c.run(&Settings {
        stop: 1e-6,
        max_step: 1e-7,
        ..Settings::default()
    })
    .expect("no singular matrix");
}

#[test]
fn trapezoid_restarts_after_source_step() {
    let w = pulse(0.0, 1.0, 1e-6, 0.0, 0.0, 1.0, 2.0);
    let mut c = Circuit::new();
    c.voltage("IN", "0", w, "").unwrap();
    c.resistor("IN", "OUT", 1e-3).unwrap();
    c.capacitor("OUT", "0", 1e-9).unwrap();
    let r = c
        .run(&Settings {
            stop: 3e-6,
            max_step: 1e-7,
            method: Method::Trapezoid,
            ..Settings::default()
        })
        .unwrap();
    let worst = r
        .samples
        .iter()
        .filter(|x| x.time > 1.05e-6)
        .map(|x| (x.volts[2] - 1.0).abs())
        .fold(0.0_f64, f64::max);
    assert!(worst <= 1e-3, "trap ringing {worst}");
}

#[test]
fn current_source_pwl() {
    let w = wave(&[(0.0, 0.0), (1e-3, 1e-3), (2e-3, 0.5e-3)]);
    let mut c = Circuit::new();
    c.current_wave("0", "N", w.clone()).unwrap();
    c.resistor("N", "0", 1000.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 2e-3,
            max_step: 1e-4,
            ..Settings::default()
        })
        .unwrap();
    let n = net_index(&r, "N");
    let worst = r
        .samples
        .iter()
        .map(|x| (x.volts[n] - w.at(x.time) * 1000.0).abs())
        .fold(0.0_f64, f64::max);
    assert!(worst <= 1e-9, "current PWL {worst}");
    assert!(near(r.samples.last().unwrap().volts[n], 0.5, 1e-9, 0.0));
}

#[test]
fn pulse_count_stops_and_zero_repeats() {
    let w = Waveform {
        cycles: 2,
        ..pulse(0.0, 1e-3, 0.0, 0.0, 0.0, 0.5e-3, 1e-3)
    };
    let mut c = Circuit::new();
    c.current_wave("0", "N", w.clone()).unwrap();
    c.resistor("N", "0", 1000.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 4e-3,
            max_step: 1e-4,
            ..Settings::default()
        })
        .unwrap();
    let expected = [1.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    let times = [0.3e-3, 0.8e-3, 1.3e-3, 1.8e-3, 2.3e-3, 3.3e-3];
    for (t, e) in times.iter().zip(expected) {
        assert!(
            near(volts_at(&r, "N", *t), e, 1e-9, 1e-9),
            "pulse count at {t}"
        );
    }
    let inf = Waveform {
        cycles: 0,
        ..w.clone()
    };
    assert!(w.next_event(1.9e-3) > 1.99e-3 && w.next_event(1.9e-3) < 2.01e-3);
    assert!(w.next_event(2.0e-3).is_infinite() && w.next_event(3.1e-3).is_infinite());
    assert!(inf.next_event(3.1e-3).is_finite());
    assert_eq!(inf.at(10.3e-3), 1e-3);
    assert_eq!(w.at(10.3e-3), 0.0);
}

#[test]
fn sine_voltage_and_current() {
    let w = Waveform {
        sine: true,
        low: 1.0,
        high: 2.0,
        freq: 1e3,
        delay: 1e-4,
        damping: 500.0,
        phase: 30.0,
        ..Waveform::default()
    };
    let mut c = Circuit::new();
    c.voltage("S", "0", w.clone(), "").unwrap();
    c.resistor("S", "0", 1000.0).unwrap();
    let iw = Waveform {
        low: 0.0,
        high: 1e-3,
        ..w.clone()
    };
    c.current_wave("0", "T", iw).unwrap();
    c.resistor("T", "0", 1000.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 2e-3,
            max_step: 1e-5,
            ..Settings::default()
        })
        .unwrap();
    let pi2: f64 = std::f64::consts::TAU;
    let mut worst = 0.0_f64;
    for x in &r.samples {
        let t = x.time;
        if t == 0.0 {
            continue;
        }
        let (want_v, want_t) = if t <= 1e-4 {
            (
                1.0 + 2.0 * (pi2 * 30.0 / 360.0).sin(),
                (pi2 * 30.0 / 360.0).sin(),
            )
        } else {
            let s = (pi2 * (1e3 * (t - 1e-4) + 30.0 / 360.0)).sin() * (-(t - 1e-4) * 500.0).exp();
            (1.0 + 2.0 * s, s)
        };
        worst = worst.max((x.volts[net_index(&r, "S")] - want_v).abs());
        worst = worst.max((x.volts[net_index(&r, "T")] - want_t).abs());
    }
    assert!(worst <= 1e-9, "sine {worst}");
    // Negative: a sine cannot also be a pulse; a pulse count needs a pulse.
    let mut d = Circuit::new();
    let bad = Waveform { pulse: true, ..w };
    assert!(matches!(
        d.voltage("S", "0", bad, ""),
        Err(Error::InvalidArgument(_))
    ));
    let neg = Waveform {
        cycles: 2,
        ..Waveform::default()
    };
    let err = d.current_wave("0", "T", neg).unwrap_err();
    assert_eq!(
        err.message(),
        "pulse count needs a pulse and must not be negative"
    );
}

#[test]
fn zener_breakdown_and_normal_region() {
    let m = DiodeParams {
        is: 1e-14,
        bv: 5.1,
        ibv: 5e-3,
        ..DiodeParams::default()
    };
    let vz = zener_volts(&m, 10.0, (10.0 - 5.1) / 5e-3);
    assert!(near(vz, 5.1, 0.0, 5e-3), "zener at ibv {vz}");

    let m2 = DiodeParams {
        is: 1e-14,
        bv: 12.0,
        ibv: 1e-3,
        nbv: 2.0,
        ..DiodeParams::default()
    };
    let vz2 = zener_volts(&m2, 20.0, 600.0);
    let mut i2 = 0.0_f64;
    for k in 0..50 {
        let v = if k > 0 {
            12.0 + 2.0 * 0.02585 * (i2 / 1e-3).ln()
        } else {
            12.0
        };
        i2 = (20.0 - v) / 600.0;
    }
    let vz2_ref = 12.0 + 2.0 * 0.02585 * (i2 / 1e-3).ln();
    assert!(
        near(vz2, vz2_ref, 0.0, 3e-3),
        "zener nbv {vz2} vs {vz2_ref}"
    );

    for supply in [5.0, -3.0] {
        let mut a = Circuit::new();
        let mut b = Circuit::new();
        for c in [&mut a, &mut b] {
            c.voltage(
                "P",
                "0",
                Waveform {
                    high: supply,
                    ..Waveform::default()
                },
                "",
            )
            .unwrap();
            c.resistor("P", "A", 1000.0).unwrap();
        }
        a.diode("A", "0", 1e-14, 0.02585).unwrap();
        b.diode_model("A", "0", &m).unwrap();
        let s = Settings {
            stop: 1e-5,
            max_step: 1e-6,
            ..Settings::default()
        };
        let ra = a.run(&s).unwrap();
        let rb = b.run(&s).unwrap();
        assert!(
            ra.samples.last().unwrap().volts == rb.samples.last().unwrap().volts
                && ra.newton_iterations == rb.newton_iterations,
            "breakdown changes the normal region"
        );
    }
    // Negative: zero breakdown current and invalid knee-related parameters.
    let mut c = Circuit::new();
    let bad = DiodeParams {
        ibv: 0.0,
        ..m.clone()
    };
    let err = c.diode_model("A", "0", &bad).unwrap_err();
    assert!(matches!(err, Error::InvalidArgument(_)));
    assert_eq!(err.message(), "invalid diode breakdown parameters");
}

#[test]
fn bjt_saturation_current_and_vt() {
    for vt in [0.02585, 0.0517] {
        let mut c = Circuit::new();
        c.voltage(
            "B",
            "0",
            Waveform {
                high: 0.65,
                ..Waveform::default()
            },
            "",
        )
        .unwrap();
        c.voltage(
            "C",
            "0",
            Waveform {
                high: 5.0,
                ..Waveform::default()
            },
            "vc",
        )
        .unwrap();
        c.npn("C", "B", "0", 1e-12, 100.0, 2.0, vt).unwrap();
        let r = c
            .run(&Settings {
                stop: 1e-5,
                max_step: 1e-6,
                ..Settings::default()
            })
            .unwrap();
        let ic = 1e-12 * ((0.65 / vt).exp() - 1.0) + 1e-12 * (1.0 + 1.0 / 2.0);
        assert_eq!(r.currents, vec!["vc".to_string()]);
        assert!(
            near(-r.samples.last().unwrap().amps[0], ic, 1e-3, 0.0),
            "npn vt {vt}"
        );
    }
}

#[test]
fn branch_current_probes() {
    let mut c = Circuit::new();
    c.voltage(
        "V",
        "0",
        Waveform {
            high: 5.0,
            ..Waveform::default()
        },
        "v1",
    )
    .unwrap();
    c.resistor("V", "X", 10.0).unwrap();
    c.inductor("X", "0", 1e-3, "l1").unwrap();
    let s = Settings {
        stop: 1e-3,
        max_step: 1e-6,
        ..Settings::default()
    };
    let r = c.run(&s).unwrap();
    let want = 0.5 * (1.0 - (-10.0_f64).exp());
    assert_eq!(r.currents, vec!["v1".to_string(), "l1".to_string()]);
    assert!(near(r.samples.last().unwrap().amps[1], want, 1e-3, 0.0));
    assert!(near(r.samples.last().unwrap().amps[0], -want, 1e-3, 0.0));
    assert_eq!(r.samples[0].amps[1], 0.0);

    let mut d = Circuit::new();
    d.voltage(
        "V",
        "0",
        Waveform {
            high: 5.0,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    let meter = d.ammeter("V", "Y").unwrap();
    d.resistor("Y", "0", 100.0).unwrap();
    d.probe_current(&meter, "im").unwrap();
    let rd = d.run(&s).unwrap();
    assert_eq!(rd.currents.len(), 1);
    assert!(
        near(rd.samples.last().unwrap().amps[0], 0.05, 1e-6, 0.0),
        "ammeter probe"
    );

    // Negative: probes must name a voltage-like branch.
    let mut e = Circuit::new();
    e.resistor("A", "0", 1.0).unwrap();
    assert!(matches!(
        e.probe_current("#I0", "x"),
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        e.probe_current("#Ix", "x"),
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        e.probe_current("#I7", "x"),
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        e.probe_current("V1", "x"),
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        e.probe_current("#I0", ""),
        Err(Error::InvalidArgument(_))
    ));
}

#[test]
fn initial_voltage_discharge() {
    let mut c = Circuit::new();
    c.capacitor("N", "0", 1e-6).unwrap();
    c.resistor("N", "0", 1000.0).unwrap();
    c.initial_voltage("N", 2.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 1e-3,
            max_step: 1e-5,
            adaptive: false,
            ..Settings::default()
        })
        .unwrap();
    let n = net_index(&r, "N");
    assert_eq!(r.samples[0].volts[n], 2.0);
    assert!(near(
        r.samples.last().unwrap().volts[n],
        2.0 * (-1.0_f64).exp(),
        2e-3,
        0.0
    ));
    // Negative: ground and non-finite values are rejected.
    let err = c.initial_voltage("GND", 1.0).unwrap_err();
    assert_eq!(
        err.message(),
        "initial voltage needs a non-ground net and a finite value"
    );
    let err = c.initial_voltage("N", f64::NAN).unwrap_err();
    assert_eq!(
        err.message(),
        "initial voltage needs a non-ground net and a finite value"
    );
}

#[test]
fn junction_depletion_charge_all_methods() {
    for method in [Method::Trapezoid, Method::BackwardEuler, Method::BDF2] {
        for peak in [-5.0, 0.6] {
            let mut c = Circuit::new();
            let w = wave(&[
                (0.0, 0.0),
                (1e-6, 0.0),
                (2e-6, peak),
                (3e-6, peak),
                (4e-6, 0.0),
                (5e-6, 0.0),
            ]);
            c.voltage("A", "0", w, "vs").unwrap();
            let d = DiodeParams {
                is: 1e-30,
                cjo: 10e-12,
                vj: 0.7,
                m: 0.4,
                fc: 0.5,
                ..DiodeParams::default()
            };
            c.diode_model("A", "0", &d).unwrap();
            let r = c
                .run(&Settings {
                    stop: 5e-6,
                    max_step: 5e-9,
                    method,
                    ..Settings::default()
                })
                .unwrap();
            let q1 = -probe_charge(&r, 0, 1e-6, 3e-6);
            let want = depletion_charge(peak, 10e-12, 0.7, 0.4, 0.5);
            let back = -probe_charge(&r, 0, 0.0, 5e-6);
            assert!(
                near(q1, want, 2e-3, 0.0),
                "cjo charge {method:?} peak {peak}: {q1} vs {want}"
            );
            assert!(
                back.abs() <= 1e-6 * want.abs(),
                "net charge returns to zero"
            );
        }
    }
}

#[test]
fn diffusion_recovery_storage_time() {
    let mut c = Circuit::new();
    c.voltage(
        "P",
        "0",
        pulse(10.0, -50.0, 100e-9, 1e-9, 1e-9, 1e-3, 2e-3),
        "",
    )
    .unwrap();
    c.resistor("P", "A", 1000.0).unwrap();
    let d = DiodeParams {
        is: 1e-14,
        tt: 1e-6,
        ..DiodeParams::default()
    };
    c.diode_model("A", "0", &d).unwrap();
    let r = c
        .run(&Settings {
            stop: 400e-9,
            max_step: 0.5e-9,
            operating_point: true,
            ..Settings::default()
        })
        .unwrap();
    let a = net_index(&r, "A");
    let vf = r.samples[0].volts[a];
    let i_f = (10.0 - vf) / 1000.0;
    let i_r = (50.0 + 0.5 * vf) / 1000.0;
    let mut cross = -1.0;
    for w in r.samples.windows(2) {
        let (p0, p1) = (&w[0], &w[1]);
        if p1.time > 100e-9 && p0.volts[a] > 0.0 && p1.volts[a] <= 0.0 {
            cross = p0.time + (p1.time - p0.time) * p0.volts[a] / (p0.volts[a] - p1.volts[a]);
            break;
        }
    }
    let ts = 1e-6 * (1.0 + i_f / i_r).ln();
    assert!(
        r.operating_point && near(cross - 100.5e-9, ts, 0.02, 0.0),
        "tt recovery {}",
        cross - 100.5e-9
    );
}

#[test]
fn bjt_charges_and_parameter_structs() {
    let inverter = |with_params: bool| {
        let mut c = Circuit::new();
        c.voltage(
            "IN",
            "0",
            pulse(0.0, 5.0, 1e-6, 10e-9, 10e-9, 2e-6, 5e-6),
            "",
        )
        .unwrap();
        c.voltage(
            "VCC",
            "0",
            Waveform {
                high: 5.0,
                ..Waveform::default()
            },
            "",
        )
        .unwrap();
        c.resistor("IN", "B", 10000.0).unwrap();
        c.resistor("VCC", "C", 1000.0).unwrap();
        c.capacitor("C", "0", 10e-12).unwrap();
        if with_params {
            c.npn_model(
                "C",
                "B",
                "0",
                &BjtParams {
                    is: 1e-14,
                    bf: 200.0,
                    br: 2.0,
                    ..BjtParams::default()
                },
            )
            .unwrap();
        } else {
            c.npn("C", "B", "0", 1e-14, 200.0, 2.0, 0.02585).unwrap();
        }
        c.run(&Settings {
            stop: 5e-6,
            max_step: 5e-9,
            adaptive: true,
            ..Settings::default()
        })
        .unwrap()
    };
    let r0 = inverter(false);
    let r1 = inverter(true);
    assert_eq!(r0.samples.len(), r1.samples.len());
    for (a, b) in r0.samples.iter().zip(&r1.samples) {
        assert!(
            a.time == b.time && a.volts == b.volts,
            "BjtParams without charges differs"
        );
    }
    for npn_type in [true, false] {
        let sgn = if npn_type { 1.0 } else { -1.0 };
        let mut c = Circuit::new();
        c.voltage(
            "B",
            "0",
            wave(&[
                (0.0, 0.0),
                (1e-6, 0.0),
                (2e-6, -3.0 * sgn),
                (3e-6, -3.0 * sgn),
            ]),
            "vb",
        )
        .unwrap();
        let m = BjtParams {
            is: 1e-30,
            cje: 4e-12,
            vje: 0.8,
            mje: 0.35,
            cjc: 2e-12,
            vjc: 0.6,
            mjc: 0.3,
            ..BjtParams::default()
        };
        if npn_type {
            c.npn_model("0", "B", "0", &m).unwrap();
        } else {
            c.pnp_model("0", "B", "0", &m).unwrap();
        }
        let r = c
            .run(&Settings {
                stop: 3e-6,
                max_step: 5e-9,
                ..Settings::default()
            })
            .unwrap();
        let q = -probe_charge(&r, 0, 0.0, 3e-6);
        let want = sgn
            * (depletion_charge(-3.0, 4e-12, 0.8, 0.35, 0.5)
                + depletion_charge(-3.0, 2e-12, 0.6, 0.3, 0.5));
        assert!(near(q, want, 2e-3, 0.0), "junction charge {q} want {want}");
    }
}

#[test]
fn invalid_charge_parameters_are_rejected() {
    let mut rejected = 0;
    for k in 0..4 {
        let mut d = DiodeParams {
            cjo: 1e-12,
            ..DiodeParams::default()
        };
        match k {
            0 => d.m = 1.0,
            1 => d.fc = 1.0,
            2 => d.vj = 0.0,
            _ => d.tt = -1.0,
        }
        let mut c = Circuit::new();
        match c.diode_model("A", "0", &d) {
            Err(Error::InvalidArgument(msg)) => {
                assert_eq!(msg, "invalid diode charge parameters (cjo, vj, m, fc, tt)");
                rejected += 1;
            }
            other => panic!("diode parameter set {k} not rejected: {other:?}"),
        }
    }
    let m = BjtParams {
        cjc: f64::NAN,
        ..BjtParams::default()
    };
    let mut c = Circuit::new();
    let err = c.npn_model("C", "B", "0", &m).unwrap_err();
    assert_eq!(err.message(), "invalid NPN charge parameters");
    rejected += 1;
    assert_eq!(rejected, 5);
}
