// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/models_test.cpp (ctests `models_*`): PMOS mirror, voltage-controlled switch
//! (levels, hysteresis, timing), behavioural gate driver, fitted LED strand, time breakpoints,
//! DC operating point, and Ebers-Moll BJT operating points. Tolerances and reference values are
//! those of the C++ test; the German check labels of the BJT test are kept.
#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for independent reference values, not for engine input
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use lohuwika_core::sim::circuit::{
    BjtParams, Circuit, GateDriver, LedCurve, Method, Settings, SimResult, Waveform, TIME_CONTROL,
};
use lohuwika_core::Error;

/// Column index of a node in a result.
fn column(r: &SimResult, name: &str) -> usize {
    r.nodes
        .iter()
        .position(|n| n == name)
        .unwrap_or_else(|| panic!("missing node {name}"))
}

/// Linearly interpolated node voltage at time `t`.
fn at(r: &SimResult, name: &str, t: f64) -> f64 {
    let k = column(r, name);
    for i in 1..r.samples.len() {
        let (a, b) = (&r.samples[i - 1], &r.samples[i]);
        if b.time >= t {
            if b.time == a.time {
                return b.volts[k];
            }
            return a.volts[k] + (b.volts[k] - a.volts[k]) * (t - a.time) / (b.time - a.time);
        }
    }
    r.samples.last().unwrap().volts[k]
}

/// Independent re-statement of the fitted LED-strand formula (mA).
fn formula_ma(u: f64, t: f64, u0: f64, s: f64, k: f64, p: f64) -> f64 {
    let x = (u - u0 + 0.012 * (t - 20.0)) / s;
    let soft = if x > 30.0 {
        x + (-x).exp().ln_1p()
    } else {
        x.exp().ln_1p()
    };
    k * (s * soft).powf(p)
}

fn pulse(delay: f64, rise: f64, on: f64, period: f64, high: f64) -> Waveform {
    Waveform {
        pulse: true,
        delay,
        rise,
        fall: rise,
        on,
        period,
        high,
        ..Waveform::default()
    }
}

fn dc(v: f64) -> Waveform {
    Waveform {
        high: v,
        ..Waveform::default()
    }
}

fn trace(points: &[(f64, f64)]) -> Waveform {
    Waveform {
        trace: points
            .iter()
            .map(|&(time, volts)| lohuwika_core::sim::circuit::WavePoint { time, volts })
            .collect(),
        ..Waveform::default()
    }
}

#[test]
fn pmos_mirrors_nmos() {
    let gate = pulse(10e-6, 100e-9, 50e-6, 100e-6, 5.0);
    let neg_gate = Waveform {
        high: -5.0,
        ..gate.clone()
    };
    let mut n = Circuit::new();
    n.voltage("VDD", "0", dc(12.0), "").unwrap();
    n.voltage("G", "0", gate, "").unwrap();
    n.resistor("VDD", "D", 100.0).unwrap();
    n.nmos("D", "G", "0", 0.5, 2.0, 0.01).unwrap();
    let mut p = Circuit::new();
    p.voltage("VDD", "0", dc(-12.0), "").unwrap();
    p.voltage("G", "0", neg_gate, "").unwrap();
    p.resistor("VDD", "D", 100.0).unwrap();
    p.pmos("D", "G", "0", 0.5, -2.0, 0.01).unwrap();
    let s = Settings {
        stop: 200e-6,
        max_step: 1e-7,
        method: Method::BackwardEuler,
        ..Settings::default()
    };
    let rn = n.run(&s).unwrap();
    let rp = p.run(&s).unwrap();
    let mut worst = 0.0_f64;
    for t in [5e-6, 20e-6, 40e-6, 70e-6, 115e-6, 150e-6, 190e-6] {
        worst = worst.max((at(&rn, "D", t) + at(&rp, "D", t)).abs());
    }
    assert!(worst < 1e-6, "PMOS mirrors NMOS within 1 uV: {worst}");
    assert!(
        (at(&rp, "D", 5e-6) + 12.0).abs() < 1e-3,
        "PMOS off: drain at -12 V"
    );
    assert!(
        at(&rp, "D", 40e-6) > -1.0,
        "PMOS on: drain pulled towards source"
    );
    let mut bad = Circuit::new();
    let err = bad.pmos("D", "G", "S", -1.0, -2.0, 0.0).unwrap_err();
    assert!(
        matches!(err, Error::InvalidArgument(_)),
        "negative k rejected"
    );
}

#[test]
fn switch_levels_and_hysteresis() {
    let mut c = Circuit::new();
    c.voltage("VIN", "0", dc(10.0), "").unwrap();
    c.resistor("VIN", "OUT", 1000.0).unwrap();
    c.voltage(
        "CTRL",
        "0",
        trace(&[(0.0, 0.0), (100e-6, 5.0), (200e-6, 0.0)]),
        "",
    )
    .unwrap();
    c.voltage_switch("OUT", "0", "CTRL", "0", 1.0, 1e6, 2.5, 0.5, false)
        .unwrap();
    let r = c
        .run(&Settings {
            stop: 200e-6,
            max_step: 1e-7,
            ..Settings::default()
        })
        .unwrap();
    let on_level = 10.0 * 1.0 / 1001.0;
    let off_level = 10.0 * 1e6 / (1e6 + 1000.0);
    assert!(
        (at(&r, "OUT", 50e-6) - off_level).abs() < 1e-6,
        "open at 2.5 V (rising)"
    );
    assert!(
        (at(&r, "OUT", 58e-6) - off_level).abs() < 1e-6,
        "still open at 2.9 V"
    );
    assert!(
        (at(&r, "OUT", 62e-6) - on_level).abs() < 1e-6,
        "closed at 3.1 V"
    );
    assert!(
        (at(&r, "OUT", 150e-6) - on_level).abs() < 1e-6,
        "still closed at 2.5 V (falling)"
    );
    assert!(
        (at(&r, "OUT", 158e-6) - on_level).abs() < 1e-6,
        "still closed at 2.1 V (falling)"
    );
    assert!(
        (at(&r, "OUT", 162e-6) - off_level).abs() < 1e-6,
        "open at 1.9 V"
    );
    assert_eq!(r.switch_events, 2);
    let mut bad = Circuit::new();
    let err = bad
        .voltage_switch("A", "0", "C", "0", 0.0, 1e6, 1.0, 0.0, false)
        .unwrap_err();
    assert!(matches!(err, Error::InvalidArgument(_)), "Ron = 0 rejected");
}

fn switch_threshold_run(initially_on: bool, hysteresis: f64) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("VIN", "0", dc(10.0), "").unwrap();
    c.resistor("VIN", "OUT", 1000.0).unwrap();
    if hysteresis > 0.0 {
        let mut pts = vec![(0.0, if initially_on { 5.0 } else { 0.0 }), (10e-6, 2.5)];
        for i in 0..80 {
            pts.push((
                11e-6 + f64::from(i) * 1e-6,
                2.5 + if i % 2 == 1 { 0.05 } else { -0.05 },
            ));
        }
        c.voltage("CTRL", "0", trace(&pts), "").unwrap();
        c.voltage_switch(
            "OUT",
            "0",
            "CTRL",
            "0",
            1.0,
            1e6,
            2.5,
            hysteresis,
            initially_on,
        )
        .unwrap();
    } else {
        c.voltage("CTRL", "0", dc(2.5), "").unwrap();
        c.voltage_switch("OUT", "0", "CTRL", "0", 1.0, 1e6, 2.5, 0.0, false)
            .unwrap();
    }
    c.run(&Settings {
        stop: 100e-6,
        max_step: 1e-7,
        ..Settings::default()
    })
    .unwrap()
}

#[test]
fn switch_threshold_jitter_keeps_state() {
    for initially_on in [false, true] {
        let r = switch_threshold_run(initially_on, 0.1);
        assert!(
            r.switch_events <= 1,
            "jitter +-50 mV on threshold, hysteresis 100 mV"
        );
        assert_eq!(r.switch_events, 0, "state kept (no change at all)");
    }
    let r = switch_threshold_run(false, 0.0);
    assert!(
        r.switch_events <= 1,
        "control exactly on threshold, no hysteresis"
    );
}

#[test]
fn gate_driver_levels_and_delays() {
    let drv = GateDriver::default();
    assert!(
        drv.r_high == 7.0 && drv.r_low == 7.0,
        "default output resistance 7 ohm"
    );
    assert!(
        drv.delay_on == 20e-9 && drv.delay_off == 40e-9,
        "default delays"
    );
    assert!(drv.threshold == 1.6, "default input threshold 1.6 V");
    let input = pulse(1e-6, 1e-9, 5e-6, 10e-6, 3.3);
    let s = Settings {
        stop: 10e-6,
        max_step: 1e-9,
        method: Method::BackwardEuler,
        ..Settings::default()
    };
    let rise_cross = 1e-6 + 1e-9 * 1.6 / 3.3;
    let fall_cross = 1e-6 + 1e-9 + 5e-6 + 1e-9 * (3.3 - 1.6) / 3.3;
    {
        let mut c = Circuit::new();
        c.voltage("VDD", "0", dc(12.0), "").unwrap();
        c.voltage("IN", "0", input.clone(), "").unwrap();
        c.gate_driver("IN", "OUT", "VDD", "0", &drv).unwrap();
        c.resistor("OUT", "0", 7.0).unwrap();
        let r = c.run(&s).unwrap();
        assert!(at(&r, "OUT", 0.5e-6).abs() < 1e-6, "low before input edge");
        assert!(
            at(&r, "OUT", rise_cross + 19e-9).abs() < 1e-6,
            "still low 19 ns after crossing"
        );
        assert!(
            (at(&r, "OUT", rise_cross + 21e-9) - 6.0).abs() < 1e-3,
            "high 21 ns after crossing"
        );
        assert!(
            (at(&r, "OUT", 3e-6) - 6.0).abs() < 1e-6,
            "7 ohm into 7 ohm: 6 V"
        );
        assert!(
            (at(&r, "OUT", fall_cross + 39e-9) - 6.0).abs() < 1e-3,
            "still high 39 ns after falling"
        );
        assert!(
            at(&r, "OUT", fall_cross + 41e-9).abs() < 1e-3,
            "low 41 ns after falling"
        );
        assert_eq!(r.switch_events, 2, "two output transitions");
    }
    {
        let mut c = Circuit::new();
        c.voltage("VDD", "0", dc(12.0), "").unwrap();
        c.voltage("IN", "0", dc(0.0), "").unwrap();
        c.gate_driver("IN", "OUT", "VDD", "0", &drv).unwrap();
        c.resistor("VDD", "OUT", 7.0).unwrap();
        let r = c.run(&s).unwrap();
        assert!(
            (at(&r, "OUT", 5e-6) - 6.0).abs() < 1e-6,
            "sink 7 ohm against 7 ohm pull-up: 6 V"
        );
    }
    {
        let mut c = Circuit::new();
        c.voltage("VDD", "0", dc(12.0), "").unwrap();
        c.voltage("IN", "0", input, "").unwrap();
        c.gate_driver("IN", "OUT", "VDD", "0", &drv).unwrap();
        c.resistor("OUT", "G", 15.0).unwrap();
        c.capacitor("G", "0", 2e-9).unwrap();
        let r = c.run(&s).unwrap();
        let t_on = rise_cross + 20e-9;
        let tau: f64 = 22.0 * 2e-9;
        let expected = 12.0 * (1.0 - (-1.0_f64).exp());
        assert!(
            (at(&r, "G", t_on + tau) - expected).abs() < 0.1,
            "RC charge with Rout+15 ohm"
        );
        assert!(
            (at(&r, "G", 5e-6) - 12.0).abs() < 1e-3,
            "gate settles at VDD"
        );
    }
    let mut bad = Circuit::new();
    let m = GateDriver {
        r_high: 0.0,
        ..GateDriver::default()
    };
    let err = bad.gate_driver("I", "O", "V", "0", &m).unwrap_err();
    assert!(
        matches!(err, Error::InvalidArgument(_)),
        "Rout = 0 rejected"
    );
}

#[test]
fn led_curve_matches_formula_and_temperature() {
    let curves = [
        ("curve A", 15.0, 0.25, 200.0, 1.1),
        ("curve B", 9.0, 0.15, 120.0, 1.2),
    ];
    let mut worst = 0.0_f64;
    for (name, u0, sc, k, p) in curves {
        let curve = LedCurve {
            k,
            u0,
            s: sc,
            p,
            ..LedCurve::default()
        };
        for du in [1.0, 5.0, 9.0] {
            let u = u0 + du;
            let expected = formula_ma(u, 20.0, u0, sc, k, p) * 1e-3;
            let rs = 0.1;
            let mut c = Circuit::new();
            c.voltage("VS", "0", dc(u + rs * expected), "").unwrap();
            c.resistor("VS", "A", rs).unwrap();
            c.led_strand("A", "0", &curve, "LED").unwrap();
            let r = c
                .run(&Settings {
                    stop: 1e-6,
                    max_step: 1e-7,
                    ..Settings::default()
                })
                .unwrap();
            let last = r.samples.last().unwrap();
            let ua = last.volts[column(&r, "A")];
            let kcl = (u + rs * expected - ua) / rs;
            let model = last.amps[0];
            let reference = formula_ma(ua, 20.0, u0, sc, k, p) * 1e-3;
            let dev_formula = (model / reference - 1.0).abs();
            let dev_kcl = (kcl / reference - 1.0).abs();
            let dev_direct = (curve.amps(u) / expected - 1.0).abs();
            worst = worst.max(dev_formula).max(dev_kcl).max(dev_direct);
            println!(
                "{name} U={u} V: formula {} mA, circuit U_A={ua} V I_probe={} mA",
                expected * 1e3,
                model * 1e3
            );
        }
    }
    println!("worst relative deviation {} %", worst * 100.0);
    assert!(
        worst <= 1e-3,
        "model vs formula <= 0.1 % at three voltages, 20 degC, two curves"
    );
    let warm = LedCurve {
        k: 200.0,
        u0: 15.0,
        s: 0.25,
        p: 1.1,
        temp_c: 50.0,
        ..LedCurve::default()
    };
    let warm_ma = warm.amps(16.0) * 1e3;
    let warm_ref = formula_ma(16.0, 50.0, 15.0, 0.25, 200.0, 1.1);
    assert!(
        (warm_ma / warm_ref - 1.0).abs() < 1e-12,
        "temperature shift -12 mV/K"
    );
    let mut bad = Circuit::new();
    let invalid = LedCurve {
        k: 0.0,
        ..LedCurve::default()
    };
    let err = bad.led_strand("A", "0", &invalid, "").unwrap_err();
    assert!(
        matches!(err, Error::InvalidArgument(_)),
        "invalid curve parameters rejected"
    );
}

#[test]
fn switch_closes_at_the_crossing() {
    for adaptive in [false, true] {
        let mut c = Circuit::new();
        c.voltage("ctl", "0", trace(&[(0.0, 0.0), (1e-3, 1.0)]), "")
            .unwrap();
        c.voltage("vs", "0", trace(&[(0.0, 1.0), (1e-3, 1.0)]), "")
            .unwrap();
        c.voltage_switch("vs", "o", "ctl", "0", 1e-3, 1e9, 0.5137, 0.0, false)
            .unwrap();
        c.resistor("o", "0", 1e3).unwrap();
        let r = c
            .run(&Settings {
                stop: 1e-3,
                max_step: 10e-6,
                adaptive,
                ..Settings::default()
            })
            .unwrap();
        let t_on = r
            .samples
            .iter()
            .find(|s| s.volts[3] > 0.5)
            .map_or(-1.0, |s| s.time);
        let late = t_on - 0.5137e-3;
        assert!(
            (0.0..0.01e-6).contains(&late),
            "closes at the crossing: delay {late}"
        );
        assert_eq!(r.switch_events, 1, "exactly one switching event");
    }
}

#[test]
fn time_breakpoint_lands_and_avoids_rejections() {
    let t0 = 0.4567e-3;
    let tau = 1e-3;
    let run = |with_bp: bool| {
        let mut c = Circuit::new();
        c.behavioural_current(
            "0",
            "a",
            &[TIME_CONTROL],
            Box::new(move |v: &[f64]| if v[0] > t0 { 1e-3 } else { 0.0 }),
            "",
        )
        .unwrap();
        c.resistor("a", "0", 1e3).unwrap();
        c.capacitor("a", "0", 1e-6).unwrap();
        if with_bp {
            c.breakpoint(t0).unwrap();
        }
        let s = Settings {
            stop: 3e-3,
            max_step: 10e-6,
            adaptive: true,
            rel_tol: 1e-4,
            abs_tol: 1e-9,
            ..Settings::default()
        };
        let r = c.run(&s).unwrap();
        let mut worst = 0.0_f64;
        let mut landed = false;
        for smp in &r.samples {
            landed |= (smp.time - t0).abs() < 1e-15;
            let expect = if smp.time > t0 {
                1.0 - (-(smp.time - t0) / tau).exp()
            } else {
                0.0
            };
            worst = worst.max((at(&r, "a", smp.time) - expect).abs());
        }
        (worst, landed, r.rejected)
    };
    let (with_err, landed_bp, rej_bp) = run(true);
    let (without, _landed_free, rej_free) = run(false);
    println!("rejected steps: {rej_bp} with, {rej_free} without breakpoint");
    assert!(landed_bp, "a sample lands exactly on the breakpoint");
    assert!(
        with_err < 1e-4,
        "with breakpoint: worst error {with_err} (without: {without})"
    );
    assert!(
        rej_bp < rej_free,
        "breakpoint avoids the rejected steps at the jump"
    );
    let mut bad = Circuit::new();
    let err = bad.breakpoint(f64::NAN).unwrap_err();
    assert!(
        matches!(err, Error::InvalidArgument(_)),
        "NaN breakpoint rejected"
    );
}

fn operating_point_circuit(c: &mut Circuit) {
    c.voltage("vs", "0", trace(&[(0.0, 5.0), (1e-3, 5.0)]), "")
        .unwrap();
    c.resistor("vs", "a", 1e3).unwrap();
    c.diode("a", "0", 1e-14, 0.02585).unwrap();
    c.capacitor("a", "0", 1e-6).unwrap();
    c.resistor("vs", "l", 10.0).unwrap();
    c.inductor("l", "m", 1e-3, "").unwrap();
    c.resistor("m", "0", 10.0).unwrap();
    c.capacitor("vs", "f", 1e-9).unwrap();
    c.resistor("f", "g", 1e3).unwrap();
    c.capacitor("g", "0", 1e-9).unwrap();
}

#[test]
fn dc_operating_point_at_t_zero() {
    let s = Settings {
        stop: 1e-4,
        max_step: 1e-6,
        adaptive: true,
        operating_point: true,
        ..Settings::default()
    };
    let mut c = Circuit::new();
    operating_point_circuit(&mut c);
    let r = c.run(&s).unwrap();
    assert!(r.operating_point, "operating point found");
    // Diode: solve Is*(exp(v/Vt)-1) = (5 - v)/1k by bisection as the reference.
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if 1e-14 * ((mid / 0.02585).exp() - 1.0) > (5.0 - mid) / 1e3 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let s0 = &r.samples[0];
    let v0 = |name: &str| s0.volts[column(&r, name)];
    assert!((v0("a") - lo).abs() < 1e-6, "diode bias at t = 0");
    assert!(
        (v0("m") - 2.5).abs() < 1e-6,
        "inductor short: V(m) = 2.5 V at t = 0"
    );
    assert!(
        (v0("a") - at(&r, "a", 9e-5)).abs() < 1e-6,
        "no start-up transient"
    );
    assert!(
        v0("f").is_finite() && v0("f").abs() < 5.001,
        "capacitor-only node finite"
    );
    let mut c2 = Circuit::new();
    operating_point_circuit(&mut c2);
    let cold = Settings {
        operating_point: false,
        ..s
    };
    let r2 = c2.run(&cold).unwrap();
    assert!(
        !r2.operating_point && r2.samples[0].volts[1] == 0.0,
        "without option the transient starts from 0 V"
    );
}

/// Ebers-Moll NPN/PNP: saturation and active points against an independent solution.
#[test]
fn ebers_moll_bjt_operating_points() {
    let run_ce = |npn: bool, vin: f64| {
        let mut c = Circuit::new();
        c.voltage("vcc", "0", trace(&[(0.0, 5.0), (1e-3, 5.0)]), "")
            .unwrap();
        c.voltage("in", "0", trace(&[(0.0, vin), (1e-3, vin)]), "")
            .unwrap();
        c.resistor("in", "b", 10e3).unwrap();
        if npn {
            c.resistor("vcc", "c", 1e3).unwrap();
            c.npn("c", "b", "0", 1e-15, 100.0, 1.0, 0.02585).unwrap();
        } else {
            c.pnp("c", "b", "vcc", 1e-15, 100.0, 1.0, 0.02585).unwrap();
            c.resistor("c", "0", 1e3).unwrap();
        }
        let st = Settings {
            stop: 1e-3,
            max_step: 1e-5,
            adaptive: true,
            abs_tol: 1e-9,
            ..Settings::default()
        };
        let r = c.run(&st).unwrap();
        (at(&r, "c", 0.9e-3), at(&r, "b", 0.9e-3))
    };
    let check = |what: &str, v: f64, soll: f64, tol: f64| {
        let pass = (v - soll).abs() <= tol;
        println!(
            "{} {what} = {v} (soll {soll} +- {tol})",
            if pass { "PASS" } else { "FAIL" }
        );
        assert!(pass, "{what}: {v} vs {soll}");
    };
    let (c1, b1) = run_ce(true, 1.0);
    check("NPN aktiv V(c)", c1, 2.39056, 2e-3);
    check("NPN aktiv V(b)", b1, 0.739056, 1e-3);
    let (c2, b2) = run_ce(true, 4.0);
    check("NPN Saettigung V(c)", c2, 0.0777729, 1e-3);
    check("NPN Saettigung V(b)", b2, 0.758147, 1e-3);
    let (c3, b3) = run_ce(false, 4.0);
    check("PNP aktiv V(c)", c3, 2.60944, 2e-3);
    check("PNP aktiv V(b)", b3, 4.26094, 1e-3);
    let (c4, b4) = run_ce(false, 0.0);
    check("PNP Saettigung V(c)", c4, 4.92929, 1e-3);
    check("PNP Saettigung V(b)", b4, 4.24091, 1e-3);
    // The BJT parameter struct gives the same defaults as the scalar overload.
    let m = BjtParams::default();
    assert_eq!(m.bf, 100.0);
}
