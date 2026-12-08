// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Golden comparison (R2 data): every circuit case of `engine-golden/gen/golden_gen.cpp` is
//! built with the Rust core and compared with `engine-golden/cases/<name>.csv` and
//! `<name>.stats.csv`.
//!
//! Tolerances: waveform values and times with relative error 1e-9 (absolute 1e-12 where the
//! reference is zero); step and iteration counts and the backend name must be equal exactly.
//! The circuits here are transcriptions of the generator; the reference data are never
//! regenerated to make this test pass.

#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::too_many_lines)]

use mspice_core::sim::circuit::{
    BjtParams, Circuit, DiodeParams, GateDriver, LedCurve, Method, Sample, Settings, SimResult,
    WavePoint, Waveform, TIME_CONTROL,
};
use mspice_core::sim::linear_solver::LinearBackend;

// TC-006-1 (MSpice#006, approved by Henry 2026-12-02): every case pins
// `linear_backend: LinearBackend::Dense`. The C++ reference used dense LU; `Auto` now picks
// the own sparse LU for large sparse matrices. `sparse_lu_matches_dense_on_golden_circuits`
// checks the default backend against dense LU.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

/// Formula of the fitted LED strand in mA (golden_gen.cpp `formula_ma`). It sets a source
/// voltage of the circuit, so it uses the same maths as the engine and the generator
/// (`mspice-math`, MSpice#009, TC-009-1).
fn formula_ma(u: f64, t: f64, u0: f64, s: f64, k: f64, p: f64) -> f64 {
    let x = (u - u0 + 0.012 * (t - 20.0)) / s;
    let soft = if x > 30.0 {
        x + mspice_math::ln_1p(mspice_math::exp(-x))
    } else {
        mspice_math::ln_1p(mspice_math::exp(x))
    };
    k * mspice_math::powf(s * soft, p)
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

fn trace(points: &[(f64, f64)]) -> Waveform {
    Waveform {
        trace: points
            .iter()
            .map(|&(time, volts)| WavePoint { time, volts })
            .collect(),
        ..Waveform::default()
    }
}

fn dc(v: f64) -> Waveform {
    Waveform {
        high: v,
        ..Waveform::default()
    }
}

thread_local! {
    /// Backend for all cases of this thread instead of the pinned one (R4b test only).
    static BACKEND: Cell<Option<LinearBackend>> = const { Cell::new(None) };
}

fn run(c: &Circuit, s: &Settings) -> SimResult {
    match BACKEND.with(Cell::get) {
        Some(backend) => c.run(&Settings {
            linear_backend: backend,
            ..s.clone()
        }),
        None => c.run(s),
    }
    .expect("golden case must run")
}

// ---- sim_test.cpp ----------------------------------------------------------------------------

fn sim_rc(adaptive: bool, reuse: bool, method: Method, stop: f64) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("VIN", "0", dc(5.0), "").unwrap();
    c.resistor("VIN", "OUT", 1000.0).unwrap();
    c.capacitor("OUT", "0", 1e-6).unwrap();
    let s = Settings {
        stop,
        max_step: 1e-5,
        method,
        adaptive,
        reuse_matrix: reuse,
        linear_backend: LinearBackend::Dense,
        ..Settings::default()
    };
    run(&c, &s)
}

fn sim_rlc() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(1.0), "").unwrap();
    c.resistor("P", "Q", 100.0).unwrap();
    c.inductor("Q", "OUT", 0.01, "").unwrap();
    c.capacitor("OUT", "0", 1e-6).unwrap();
    run(
        &c,
        &Settings {
            stop: 0.005,
            max_step: 1e-5,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sim_diode() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(5.0), "").unwrap();
    c.resistor("P", "Q", 1000.0).unwrap();
    c.diode("Q", "0", 1e-12, 0.02585).unwrap();
    run(
        &c,
        &Settings {
            stop: 0.001,
            max_step: 1e-5,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sim_mos() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("SUP", "0", dc(5.0), "").unwrap();
    c.voltage("GATE", "0", dc(5.0), "").unwrap();
    c.resistor("SUP", "DRAIN", 100.0).unwrap();
    c.nmos("DRAIN", "GATE", "0", 0.02, 2.0, 0.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 0.001,
            max_step: 1e-5,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

// ---- correctness_test.cpp --------------------------------------------------------------------

fn corr_gnd() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("IN", "gnd", dc(5.0), "").unwrap();
    c.resistor("IN", "OuT", 1000.0).unwrap();
    c.resistor("OuT", "GnD", 1000.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-5,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn corr_bdf2() -> SimResult {
    let mut c = Circuit::new();
    let w = pulse(0.0, 1.0, 10.5e-6, 0.0, 0.0, 1.0, 2.0);
    c.voltage("IN", "0", w, "").unwrap();
    c.resistor("IN", "OUT", 1000.0).unwrap();
    c.capacitor("OUT", "0", 1e-6).unwrap();
    run(
        &c,
        &Settings {
            stop: 100e-6,
            max_step: 10e-6,
            method: Method::BDF2,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn corr_nmos() -> SimResult {
    let mut c = Circuit::new();
    let w = pulse(0.0, 5.0, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6);
    c.voltage("VDD", "0", dc(12.0), "").unwrap();
    c.voltage("G", "0", w, "").unwrap();
    c.resistor("VDD", "D", 100.0).unwrap();
    c.nmos("D", "G", "0", 0.5, 2.0, 0.01).unwrap();
    run(
        &c,
        &Settings {
            stop: 70e-6,
            max_step: 10e-9,
            method: Method::BackwardEuler,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn corr_led_dc() -> SimResult {
    let mut c = Circuit::new();
    c.current("0", "LED", 1e-3).unwrap();
    c.diode("LED", "0", 1e-25, 0.0517).unwrap();
    run(
        &c,
        &Settings {
            stop: 2e-8,
            max_step: 2e-8,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn corr_led_ladder(channels: usize) -> SimResult {
    let mut c = Circuit::new();
    let w = pulse(0.0, 5.0, 1e-6, 100e-9, 100e-9, 1e-6, 4e-6);
    c.voltage("VIN", "0", dc(24.0), "").unwrap();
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
    run(
        &c,
        &Settings {
            stop: 7e-6,
            max_step: 20e-9,
            method: Method::BackwardEuler,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

// ---- models_test.cpp -------------------------------------------------------------------------

fn models_pmos(p_type: bool) -> SimResult {
    let gate = pulse(0.0, 5.0, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6);
    let mut c = Circuit::new();
    if p_type {
        let neg = pulse(0.0, -5.0, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6);
        c.voltage("VDD", "0", dc(-12.0), "").unwrap();
        c.voltage("G", "0", neg, "").unwrap();
        c.resistor("VDD", "D", 100.0).unwrap();
        c.pmos("D", "G", "0", 0.5, -2.0, 0.01).unwrap();
    } else {
        c.voltage("VDD", "0", dc(12.0), "").unwrap();
        c.voltage("G", "0", gate, "").unwrap();
        c.resistor("VDD", "D", 100.0).unwrap();
        c.nmos("D", "G", "0", 0.5, 2.0, 0.01).unwrap();
    }
    run(
        &c,
        &Settings {
            stop: 200e-6,
            max_step: 1e-7,
            method: Method::BackwardEuler,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn models_switch() -> SimResult {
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
    run(
        &c,
        &Settings {
            stop: 200e-6,
            max_step: 1e-7,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn models_switch_threshold(initially_on: bool, hysteresis: f64) -> SimResult {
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
    run(
        &c,
        &Settings {
            stop: 100e-6,
            max_step: 1e-7,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn models_gate_driver(variant: usize) -> SimResult {
    let input = pulse(0.0, 3.3, 1e-6, 1e-9, 1e-9, 5e-6, 10e-6);
    let s = Settings {
        stop: 10e-6,
        max_step: 1e-9,
        method: Method::BackwardEuler,
        linear_backend: LinearBackend::Dense,
        ..Settings::default()
    };
    let mut c = Circuit::new();
    c.voltage("VDD", "0", dc(12.0), "").unwrap();
    match variant {
        0 => {
            c.voltage("IN", "0", input, "").unwrap();
            c.gate_driver("IN", "OUT", "VDD", "0", &GateDriver::default())
                .unwrap();
            c.resistor("OUT", "0", 7.0).unwrap();
        }
        1 => {
            c.voltage("IN", "0", dc(0.0), "").unwrap();
            c.gate_driver("IN", "OUT", "VDD", "0", &GateDriver::default())
                .unwrap();
            c.resistor("VDD", "OUT", 7.0).unwrap();
        }
        _ => {
            c.voltage("IN", "0", input, "").unwrap();
            c.gate_driver("IN", "OUT", "VDD", "0", &GateDriver::default())
                .unwrap();
            c.resistor("OUT", "G", 15.0).unwrap();
            c.capacitor("G", "0", 2e-9).unwrap();
        }
    }
    run(&c, &s)
}

fn models_led_curve(u0: f64, s_fit: f64, k: f64, p: f64, du: f64) -> SimResult {
    let curve = LedCurve {
        k,
        u0,
        s: s_fit,
        p,
        ..LedCurve::default()
    };
    let u = u0 + du;
    let expected = formula_ma(u, 20.0, u0, s_fit, k, p) * 1e-3;
    let rs = 0.1;
    let mut c = Circuit::new();
    c.voltage("VS", "0", dc(u + rs * expected), "").unwrap();
    c.resistor("VS", "A", rs).unwrap();
    c.led_strand("A", "0", &curve, "LED").unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-6,
            max_step: 1e-7,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn models_switch_timing(adaptive: bool) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("ctl", "0", trace(&[(0.0, 0.0), (1e-3, 1.0)]), "")
        .unwrap();
    c.voltage("vs", "0", trace(&[(0.0, 1.0), (1e-3, 1.0)]), "")
        .unwrap();
    c.voltage_switch("vs", "o", "ctl", "0", 1e-3, 1e9, 0.5137, 0.0, false)
        .unwrap();
    c.resistor("o", "0", 1e3).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 10e-6,
            adaptive,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn models_time_breakpoint(with_bp: bool) -> SimResult {
    let t0 = 0.4567e-3;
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
        linear_backend: LinearBackend::Dense,
        ..Settings::default()
    };
    run(&c, &s)
}

fn models_operating_point(op: bool) -> SimResult {
    let mut c = Circuit::new();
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
    run(
        &c,
        &Settings {
            stop: 1e-4,
            max_step: 1e-6,
            adaptive: true,
            operating_point: op,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn models_bjt(npn: bool, vin: f64) -> SimResult {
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
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 1e-5,
            adaptive: true,
            abs_tol: 1e-9,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

// ---- solver_fix_test.cpp ---------------------------------------------------------------------

fn sf_npn() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("VCC", "0", dc(5.0), "").unwrap();
    c.resistor("VCC", "B", 1000.0).unwrap();
    c.resistor("VCC", "C", 1000.0).unwrap();
    c.npn("C", "B", "0", 1e-15, 100.0, 1.0, 0.02585).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-5,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_gmin() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("VDD", "0", dc(12.0), "").unwrap();
    c.voltage("G", "0", dc(0.0), "").unwrap();
    c.nmos("VDD", "G", "S", 0.1, 2.0, 0.0).unwrap();
    c.capacitor("S", "X", 1e-9).unwrap();
    c.resistor("X", "0", 1000.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-6,
            max_step: 1e-7,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_trap_restart() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("IN", "0", pulse(0.0, 1.0, 1e-6, 0.0, 0.0, 1.0, 2.0), "")
        .unwrap();
    c.resistor("IN", "OUT", 1e-3).unwrap();
    c.capacitor("OUT", "0", 1e-9).unwrap();
    run(
        &c,
        &Settings {
            stop: 3e-6,
            max_step: 1e-7,
            method: Method::Trapezoid,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_current_pwl() -> SimResult {
    let mut c = Circuit::new();
    c.current_wave("0", "N", trace(&[(0.0, 0.0), (1e-3, 1e-3), (2e-3, 0.5e-3)]))
        .unwrap();
    c.resistor("N", "0", 1000.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 2e-3,
            max_step: 1e-4,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_pulse_count(cycles: i64) -> SimResult {
    let mut w = pulse(0.0, 1e-3, 0.0, 0.0, 0.0, 0.5e-3, 1e-3);
    w.cycles = cycles;
    let mut c = Circuit::new();
    c.current_wave("0", "N", w).unwrap();
    c.resistor("N", "0", 1000.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 4e-3,
            max_step: 1e-4,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_sine() -> SimResult {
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
        ..w
    };
    c.current_wave("0", "T", iw).unwrap();
    c.resistor("T", "0", 1000.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 2e-3,
            max_step: 1e-5,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_zener(m: &DiodeParams, supply: f64, r: f64) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(-supply), "").unwrap();
    c.resistor("P", "A", r).unwrap();
    c.diode_model("A", "0", m).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-5,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_breakdown(breakdown: bool, supply: f64) -> SimResult {
    let m = DiodeParams {
        is: 1e-14,
        bv: 5.1,
        ibv: 5e-3,
        ..DiodeParams::default()
    };
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(supply), "").unwrap();
    c.resistor("P", "A", 1000.0).unwrap();
    if breakdown {
        c.diode_model("A", "0", &m).unwrap();
    } else {
        c.diode("A", "0", 1e-14, 0.02585).unwrap();
    }
    run(
        &c,
        &Settings {
            stop: 1e-5,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_bjt_vt(vt: f64) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("B", "0", dc(0.65), "").unwrap();
    c.voltage("C", "0", dc(5.0), "vc").unwrap();
    c.npn("C", "B", "0", 1e-12, 100.0, 2.0, vt).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-5,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_rl_probe() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("V", "0", dc(5.0), "v1").unwrap();
    c.resistor("V", "X", 10.0).unwrap();
    c.inductor("X", "0", 1e-3, "l1").unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_ammeter_probe() -> SimResult {
    let mut c = Circuit::new();
    c.voltage("V", "0", dc(5.0), "").unwrap();
    let meter = c.ammeter("V", "Y").unwrap();
    c.resistor("Y", "0", 100.0).unwrap();
    c.probe_current(&meter, "im").unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 1e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_initial_voltage() -> SimResult {
    let mut c = Circuit::new();
    c.capacitor("N", "0", 1e-6).unwrap();
    c.resistor("N", "0", 1000.0).unwrap();
    c.initial_voltage("N", 2.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 1e-5,
            adaptive: false,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_cjo(method: Method, peak: f64) -> SimResult {
    let mut c = Circuit::new();
    let w = trace(&[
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
    run(
        &c,
        &Settings {
            stop: 5e-6,
            max_step: 5e-9,
            method,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_tt_recovery() -> SimResult {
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
    run(
        &c,
        &Settings {
            stop: 400e-9,
            max_step: 0.5e-9,
            operating_point: true,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_bjt_inverter(with_params: bool) -> SimResult {
    let mut c = Circuit::new();
    c.voltage(
        "IN",
        "0",
        pulse(0.0, 5.0, 1e-6, 10e-9, 10e-9, 2e-6, 5e-6),
        "",
    )
    .unwrap();
    c.voltage("VCC", "0", dc(5.0), "").unwrap();
    c.resistor("IN", "B", 10000.0).unwrap();
    c.resistor("VCC", "C", 1000.0).unwrap();
    c.capacitor("C", "0", 10e-12).unwrap();
    if with_params {
        let m = BjtParams {
            is: 1e-14,
            bf: 200.0,
            br: 2.0,
            ..BjtParams::default()
        };
        c.npn_model("C", "B", "0", &m).unwrap();
    } else {
        c.npn("C", "B", "0", 1e-14, 200.0, 2.0, 0.02585).unwrap();
    }
    run(
        &c,
        &Settings {
            stop: 5e-6,
            max_step: 5e-9,
            adaptive: true,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn sf_bjt_junction_charge(npn: bool) -> SimResult {
    let sgn = if npn { 1.0 } else { -1.0 };
    let mut c = Circuit::new();
    c.voltage(
        "B",
        "0",
        trace(&[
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
    if npn {
        c.npn_model("0", "B", "0", &m).unwrap();
    } else {
        c.pnp_model("0", "B", "0", &m).unwrap();
    }
    run(
        &c,
        &Settings {
            stop: 3e-6,
            max_step: 5e-9,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

// ---- trace_test.cpp --------------------------------------------------------------------------

fn trace_driver() -> SimResult {
    let points = [
        (0.0, 0.0),
        (0.0002, 0.0),
        (0.0002001, 3.3),
        (0.0006, 3.3),
        (0.0006001, 0.0),
    ];
    let mut c = Circuit::new();
    let wp: Vec<WavePoint> = points
        .iter()
        .map(|&(time, volts)| WavePoint { time, volts })
        .collect();
    c.trace_driver("OUT", "DRIVE", &wp, 40.0).unwrap();
    c.resistor("OUT", "0", 1000.0).unwrap();
    c.capacitor("OUT", "0", 1e-8).unwrap();
    run(
        &c,
        &Settings {
            stop: 0.001,
            max_step: 1e-5,
            adaptive: false,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

// ---- benchmark set ---------------------------------------------------------------------------

fn bench_rc_ladder(n: usize) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("IN", "0", dc(1.0), "").unwrap();
    let mut prev = "IN".to_string();
    for i in 1..=n {
        let node = format!("n{i}");
        c.resistor(&prev, &node, 1000.0).unwrap();
        c.capacitor(&node, "0", 1e-6).unwrap();
        prev = node;
    }
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 2e-6,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn bench_diode_chain(n: usize) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(5.0), "").unwrap();
    c.resistor("P", "d0", 1000.0).unwrap();
    for i in 0..n {
        c.diode(&format!("d{i}"), &format!("d{}", i + 1), 1e-14, 0.02585)
            .unwrap();
    }
    c.resistor(&format!("d{n}"), "0", 100.0).unwrap();
    run(
        &c,
        &Settings {
            stop: 1e-4,
            max_step: 1e-6,
            adaptive: true,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

fn bench_mos_bank(n: usize) -> SimResult {
    let mut c = Circuit::new();
    c.voltage("VDD", "0", dc(12.0), "").unwrap();
    c.voltage(
        "G",
        "0",
        pulse(0.0, 5.0, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6),
        "",
    )
    .unwrap();
    for i in 0..n {
        let d = format!("D{i}");
        c.resistor("VDD", &d, 100.0).unwrap();
        c.nmos(&d, "G", "0", 0.5, 2.0, 0.01).unwrap();
    }
    run(
        &c,
        &Settings {
            stop: 70e-6,
            max_step: 1e-7,
            method: Method::BackwardEuler,
            linear_backend: LinearBackend::Dense,
            ..Settings::default()
        },
    )
}

/// Build the circuit and settings of one golden case (same order as golden_gen.cpp).
fn case(name: &str) -> Option<SimResult> {
    let r = match name {
        "sim_rc_fixed" => sim_rc(false, false, Method::Trapezoid, 0.005),
        "sim_rc_adaptive" => sim_rc(true, false, Method::Trapezoid, 0.005),
        "sim_rc_reuse" => sim_rc(false, true, Method::Trapezoid, 0.005),
        "sim_rc_bdf2" => sim_rc(false, false, Method::BDF2, 0.005),
        "sim_rlc" => sim_rlc(),
        "sim_diode" => sim_diode(),
        "sim_mos" => sim_mos(),
        "correctness_gnd" => corr_gnd(),
        "correctness_bdf2" => corr_bdf2(),
        "correctness_nmos" => corr_nmos(),
        "correctness_led_dc" => corr_led_dc(),
        "correctness_led_ladder1" => corr_led_ladder(1),
        "correctness_led_ladder6" => corr_led_ladder(6),
        "models_pmos_nmos_mirror" => models_pmos(false),
        "models_pmos_pmos_mirror" => models_pmos(true),
        "models_switch" => models_switch(),
        "models_switch_threshold_off" => models_switch_threshold(false, 0.1),
        "models_switch_threshold_on" => models_switch_threshold(true, 0.1),
        "models_switch_threshold_zero_hyst" => models_switch_threshold(false, 0.0),
        "models_gate_driver_load" => models_gate_driver(0),
        "models_gate_driver_pullup" => models_gate_driver(1),
        "models_gate_driver_gate" => models_gate_driver(2),
        "models_led_curveA_1" => models_led_curve(15.0, 0.25, 200.0, 1.1, 1.0),
        "models_led_curveA_5" => models_led_curve(15.0, 0.25, 200.0, 1.1, 5.0),
        "models_led_curveA_9" => models_led_curve(15.0, 0.25, 200.0, 1.1, 9.0),
        "models_led_curveB_1" => models_led_curve(9.0, 0.15, 120.0, 1.2, 1.0),
        "models_led_curveB_5" => models_led_curve(9.0, 0.15, 120.0, 1.2, 5.0),
        "models_led_curveB_9" => models_led_curve(9.0, 0.15, 120.0, 1.2, 9.0),
        "models_switch_timing_fixed" => models_switch_timing(false),
        "models_switch_timing_adaptive" => models_switch_timing(true),
        "models_time_breakpoint_with" => models_time_breakpoint(true),
        "models_time_breakpoint_without" => models_time_breakpoint(false),
        "models_operating_point_on" => models_operating_point(true),
        "models_operating_point_off" => models_operating_point(false),
        "models_bjt_npn_active" => models_bjt(true, 1.0),
        "models_bjt_npn_sat" => models_bjt(true, 4.0),
        "models_bjt_pnp_active" => models_bjt(false, 4.0),
        "models_bjt_pnp_sat" => models_bjt(false, 0.0),
        "solver_npn_vbe" => sf_npn(),
        "solver_gmin_offnmos" => sf_gmin(),
        "solver_trap_restart" => sf_trap_restart(),
        "solver_current_pwl" => sf_current_pwl(),
        "solver_pulse_count2" => sf_pulse_count(2),
        "solver_pulse_forever" => sf_pulse_count(0),
        "solver_sine" => sf_sine(),
        "solver_zener_ibv" => {
            let m = DiodeParams {
                is: 1e-14,
                bv: 5.1,
                ibv: 5e-3,
                ..DiodeParams::default()
            };
            sf_zener(&m, 10.0, (10.0 - 5.1) / 5e-3)
        }
        "solver_zener_nbv" => {
            let m = DiodeParams {
                is: 1e-14,
                bv: 12.0,
                ibv: 1e-3,
                nbv: 2.0,
                ..DiodeParams::default()
            };
            sf_zener(&m, 20.0, 600.0)
        }
        "solver_breakdown_fwd" => sf_breakdown(true, 5.0),
        "solver_plain_fwd" => sf_breakdown(false, 5.0),
        "solver_breakdown_rev" => sf_breakdown(true, -3.0),
        "solver_plain_rev" => sf_breakdown(false, -3.0),
        "solver_bjt_vt_0p02585" => sf_bjt_vt(0.02585),
        "solver_bjt_vt_0p0517" => sf_bjt_vt(0.0517),
        "solver_rl_probe" => sf_rl_probe(),
        "solver_ammeter_probe" => sf_ammeter_probe(),
        "solver_initial_voltage" => sf_initial_voltage(),
        "solver_cjo_m0_neg" => sf_cjo(Method::BackwardEuler, -5.0),
        "solver_cjo_m0_pos" => sf_cjo(Method::BackwardEuler, 0.6),
        "solver_cjo_m1_neg" => sf_cjo(Method::Trapezoid, -5.0),
        "solver_cjo_m1_pos" => sf_cjo(Method::Trapezoid, 0.6),
        "solver_cjo_m2_neg" => sf_cjo(Method::BDF2, -5.0),
        "solver_cjo_m2_pos" => sf_cjo(Method::BDF2, 0.6),
        "solver_tt_recovery" => sf_tt_recovery(),
        "solver_bjt_no_charge_params" => sf_bjt_inverter(false),
        "solver_bjt_params_inverter" => sf_bjt_inverter(true),
        "solver_bjt_charge_npn" => sf_bjt_junction_charge(true),
        "solver_bjt_charge_pnp" => sf_bjt_junction_charge(false),
        "trace_driver" => trace_driver(),
        "bench_rc_ladder_10" => bench_rc_ladder(10),
        "bench_rc_ladder_100" => bench_rc_ladder(100),
        "bench_diode_chain_20" => bench_diode_chain(20),
        "bench_mos_bank_4" => bench_mos_bank(4),
        "bench_mos_bank_32" => bench_mos_bank(32),
        _ => return None,
    };
    Some(r)
}

/// Every golden case name, in the order of golden_gen.cpp.
const CASES: &[&str] = &[
    "sim_rc_fixed",
    "sim_rc_adaptive",
    "sim_rc_reuse",
    "sim_rc_bdf2",
    "sim_rlc",
    "sim_diode",
    "sim_mos",
    "correctness_gnd",
    "correctness_bdf2",
    "correctness_nmos",
    "correctness_led_dc",
    "correctness_led_ladder1",
    "correctness_led_ladder6",
    "models_pmos_nmos_mirror",
    "models_pmos_pmos_mirror",
    "models_switch",
    "models_switch_threshold_off",
    "models_switch_threshold_on",
    "models_switch_threshold_zero_hyst",
    "models_gate_driver_load",
    "models_gate_driver_pullup",
    "models_gate_driver_gate",
    "models_led_curveA_1",
    "models_led_curveA_5",
    "models_led_curveA_9",
    "models_led_curveB_1",
    "models_led_curveB_5",
    "models_led_curveB_9",
    "models_switch_timing_fixed",
    "models_switch_timing_adaptive",
    "models_time_breakpoint_with",
    "models_time_breakpoint_without",
    "models_operating_point_on",
    "models_operating_point_off",
    "models_bjt_npn_active",
    "models_bjt_npn_sat",
    "models_bjt_pnp_active",
    "models_bjt_pnp_sat",
    "solver_npn_vbe",
    "solver_gmin_offnmos",
    "solver_trap_restart",
    "solver_current_pwl",
    "solver_pulse_count2",
    "solver_pulse_forever",
    "solver_sine",
    "solver_zener_ibv",
    "solver_zener_nbv",
    "solver_breakdown_fwd",
    "solver_plain_fwd",
    "solver_breakdown_rev",
    "solver_plain_rev",
    "solver_bjt_vt_0p02585",
    "solver_bjt_vt_0p0517",
    "solver_rl_probe",
    "solver_ammeter_probe",
    "solver_initial_voltage",
    "solver_cjo_m0_neg",
    "solver_cjo_m0_pos",
    "solver_cjo_m1_neg",
    "solver_cjo_m1_pos",
    "solver_cjo_m2_neg",
    "solver_cjo_m2_pos",
    "solver_tt_recovery",
    "solver_bjt_no_charge_params",
    "solver_bjt_params_inverter",
    "solver_bjt_charge_npn",
    "solver_bjt_charge_pnp",
    "trace_driver",
    "bench_rc_ladder_10",
    "bench_rc_ladder_100",
    "bench_diode_chain_20",
    "bench_mos_bank_4",
    "bench_mos_bank_32",
];

/// Directory of the golden files.
fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine-golden/cases")
}

/// Relative error with the absolute floor used by the comparison (1e-12).
fn rel_err(got: f64, want: f64) -> f64 {
    let diff = (got - want).abs();
    if want == 0.0 {
        if diff <= 1e-12 {
            0.0
        } else {
            f64::INFINITY
        }
    } else {
        diff / want.abs()
    }
}

/// Parse one `key,value` stats file into a map.
fn read_stats(name: &str) -> Vec<(String, String)> {
    let text =
        fs::read_to_string(golden_dir().join(format!("{name}.stats.csv"))).expect("stats file");
    text.lines()
        .skip(1)
        .filter_map(|l| l.split_once(','))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Compare the stats of a run with the reference; returns the first mismatch, if any.
fn compare_stats(name: &str, r: &SimResult) -> Option<String> {
    let want = read_stats(name);
    if want.iter().any(|(k, _)| k == "error") {
        return Some(format!("{name}: reference is an error case"));
    }
    let got: Vec<(&str, String)> = vec![
        ("samples", r.samples.len().to_string()),
        ("accepted", r.accepted.to_string()),
        ("rejected", r.rejected.to_string()),
        ("newton_iterations", r.newton_iterations.to_string()),
        ("matrix_reuses", r.matrix_reuses.to_string()),
        ("switch_events", r.switch_events.to_string()),
        ("post_switch_skipped", r.post_switch_skipped.to_string()),
        (
            "sparse_symbolic_analyses",
            r.sparse_symbolic_analyses.to_string(),
        ),
        ("sparse_fallbacks", r.sparse_fallbacks.to_string()),
        ("plan_builds", r.plan_builds.to_string()),
        ("plan_fallbacks", r.plan_fallbacks.to_string()),
        ("backend", r.backend.clone()),
        ("operating_point", u8::from(r.operating_point).to_string()),
    ];
    for (key, value) in got {
        let expected = want.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());

        if expected != Some(value.as_str()) {
            return Some(format!("{name}: {key} = {value}, reference {expected:?}"));
        }
    }
    None
}

/// Compare the waveform CSV of a run; returns the worst relative error or a message.
/// Compares the waveform of `name` with its reference file. Fails at the first value whose
/// relative error is above `limit`; otherwise returns the largest relative error.
fn compare_csv(name: &str, r: &SimResult, limit: f64) -> Result<f64, String> {
    let text =
        fs::read_to_string(golden_dir().join(format!("{name}.csv"))).map_err(|e| e.to_string())?;
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().ok_or("empty csv")?.split(',').collect();
    let mut expected_header = vec!["time".to_string()];
    expected_header.extend(r.nodes.iter().map(|n| format!("v({n})")));
    expected_header.extend(r.currents.iter().map(|n| format!("i({n})")));
    if header.len() != expected_header.len()
        || header.iter().zip(&expected_header).any(|(a, b)| a != b)
    {
        return Err(format!("{name}: header {header:?} vs {expected_header:?}"));
    }
    let rows: Vec<&str> = lines.collect();
    if rows.len() != r.samples.len() {
        return Err(format!(
            "{name}: {} rows, reference {}",
            r.samples.len(),
            rows.len()
        ));
    }
    let mut worst = 0.0_f64;
    for (sample, line) in r.samples.iter().zip(rows) {
        let cells: Vec<f64> = line
            .split(',')
            .map(|c| {
                c.parse::<f64>()
                    .map_err(|e| format!("{name}: bad number {c}: {e}"))
            })
            .collect::<Result<_, _>>()?;
        let got = flatten(sample);
        if cells.len() != got.len() {
            return Err(format!(
                "{name}: {} cells, reference {}",
                got.len(),
                cells.len()
            ));
        }
        for (g, w) in got.iter().zip(&cells) {
            let e = rel_err(*g, *w);
            if e.is_nan() || e > limit {
                return Err(format!(
                    "{name}: sample t={} got {g:e}, reference {w:e} (rel {e:e})",
                    sample.time
                ));
            }
            if e.is_finite() {
                worst = worst.max(e);
            }
        }
    }
    Ok(worst)
}

fn flatten(s: &Sample) -> Vec<f64> {
    let mut v = vec![s.time];
    v.extend_from_slice(&s.volts);
    v.extend_from_slice(&s.amps);
    v
}

/// TC-044-1 (MSpice#044, Henry 2026-12-08, decision 2026-12-01-001): the 4 known Linux
/// deviations since the Rust takeover, with the ceiling of their relative error. Linux only;
/// all other cases and Windows keep 1e-9. A listed case must stay above 1e-9 and at most its
/// ceiling. MSpice#009 (R10) removes this list. BJT ceilings 4e-6: largest error 3.392e-6
/// (decision 2026-12-08-044, option A).
#[cfg(target_os = "linux")]
const LINUX_EXPECTED: &[(&str, f64)] = &[
    ("correctness_led_ladder1", 5e-7),
    ("correctness_led_ladder6", 5e-7),
    ("solver_bjt_no_charge_params", 4e-6),
    ("solver_bjt_params_inverter", 4e-6),
];
#[cfg(not(target_os = "linux"))]
const LINUX_EXPECTED: &[(&str, f64)] = &[];

/// Checks a listed Linux case: error above 1e-9 and at most `ceiling`.
fn compare_listed(name: &str, r: &SimResult, ceiling: f64) -> Result<f64, String> {
    let worst = compare_csv(name, r, ceiling)?;
    if worst <= 1e-9 {
        return Err(format!(
            "golden case {name} now matches; remove it from the Linux list (MSpice#044)"
        ));
    }
    Ok(worst)
}

#[test]
fn all_golden_cases_match_cpp_engine() {
    for (name, _) in LINUX_EXPECTED {
        assert!(CASES.contains(name), "unknown case {name} in Linux list");
    }
    let mut failures = Vec::new();
    let mut worst_overall = 0.0_f64;
    let mut checked = 0;
    let mut listed = 0;
    for name in CASES {
        let r = case(name).unwrap_or_else(|| panic!("unknown case {name}"));
        if let Some(msg) = compare_stats(name, &r) {
            failures.push(msg);
            continue;
        }
        if let Some((_, ceiling)) = LINUX_EXPECTED.iter().find(|(n, _)| n == name) {
            match compare_listed(name, &r, *ceiling) {
                Ok(worst) => {
                    println!("  listed (Linux): {name} max relative error {worst:e}, ceiling {ceiling:e}");
                    listed += 1;
                }
                Err(msg) => failures.push(msg),
            }
            continue;
        }
        match compare_csv(name, &r, 1e-9) {
            Ok(worst) => {
                worst_overall = worst_overall.max(worst);
                checked += 1;
            }
            Err(msg) => failures.push(msg),
        }
    }
    println!(
        "golden: {checked}/{} cases match, max relative error {worst_overall:e}; {listed} listed (Linux)",
        CASES.len()
    );
    for f in failures.iter().take(20) {
        println!("  {f}");
    }
    assert!(
        failures.is_empty(),
        "{} golden cases differ",
        failures.len()
    );
}

#[test]
fn golden_case_list_matches_generator_files() {
    // Every case of the generator has a waveform file and a stats file; no stray files.
    let mut files: Vec<String> = fs::read_dir(golden_dir())
        .expect("golden directory")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    let mut expected: Vec<String> = CASES
        .iter()
        .flat_map(|c| [format!("{c}.csv"), format!("{c}.stats.csv")])
        .collect();
    expected.sort();
    assert_eq!(files, expected);
}

/// MSpice#006 R4b: every golden circuit with the default backend (own sparse LU where `Auto`
/// picks it) against dense LU. Counts equal; every value within relative 1e-6 or absolute
/// 1e-12.
#[test]
fn sparse_lu_matches_dense_on_golden_circuits() {
    let mut failures = Vec::new();
    let mut sparse_cases = 0;
    for name in CASES {
        let dense = case(name).unwrap_or_else(|| panic!("unknown case {name}"));
        BACKEND.with(|b| b.set(Some(LinearBackend::default())));
        let auto = case(name);
        BACKEND.with(|b| b.set(None));
        let auto = auto.unwrap_or_else(|| panic!("unknown case {name}"));
        if auto.backend == "sparse-LU" {
            sparse_cases += 1;
        }
        let counts = [
            ("samples", dense.samples.len(), auto.samples.len()),
            ("accepted", dense.accepted as usize, auto.accepted as usize),
            ("rejected", dense.rejected as usize, auto.rejected as usize),
            (
                "newton_iterations",
                dense.newton_iterations as usize,
                auto.newton_iterations as usize,
            ),
            (
                "matrix_reuses",
                dense.matrix_reuses as usize,
                auto.matrix_reuses as usize,
            ),
        ];
        if let Some((key, d, a)) = counts.iter().find(|(_, d, a)| d != a) {
            failures.push(format!("{name}: {key} sparse {a}, dense {d}"));
            continue;
        }
        'samples: for (i, (sd, sa)) in dense.samples.iter().zip(&auto.samples).enumerate() {
            for (k, (&d, &a)) in flatten(sd).iter().zip(&flatten(sa)).enumerate() {
                let abs = (a - d).abs();
                if !(abs <= 1e-12 || abs <= 1e-6 * d.abs()) {
                    failures.push(format!(
                        "{name}: sample {i} value {k} sparse {a:e}, dense {d:e} (abs {abs:e})"
                    ));
                    break 'samples;
                }
            }
        }
    }
    println!(
        "sparse vs dense: {} circuits, {sparse_cases} with sparse-LU",
        CASES.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(sparse_cases > 0, "no golden circuit uses sparse-LU");
}
