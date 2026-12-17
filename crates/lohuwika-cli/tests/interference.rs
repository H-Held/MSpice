// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#104: interference sources. Reference tests of every source against the
//! tolerances of its standard in the calibration load the standard names (R5, eval C1 to
//! C13, C16), errors and notices (C3, C9, C16), the example (C14, C15) and the docs page
//! (C17, C18).
//!
//! Waveform parameters (IEC 61000-4-x, facts with section reference in
//! `docs/parts/interference.md`): EFT 5/50 ns in 50 Ohm, surge 1.2/50 us open circuit and
//! 8/20 us short circuit, ESD contact current into 2 Ohm.

mod support;

use std::fs;
use std::path::Path;

use support::{broken_links, cli, repo_doc, Scratch, Table, ROOT};

/// The interference subcircuit library.
fn library_path() -> String {
    Path::new(ROOT)
        .join("library/spice/interference.lib")
        .to_string_lossy()
        .into_owned()
}

/// Netlist text with `.include` of `lib` before `body`.
fn netlist(lib: &str, body: &str) -> String {
    format!("interference test\n.include \"{lib}\"\n{body}\n.end\n")
}

/// Run `body` (with the library `lib`) and return exit code, CSV table and diagnostics.
fn run_with(lib: &str, body: &str) -> (i32, Table, String) {
    let mut s = Scratch::new();
    let cir = s.write("t.cir", &netlist(lib, body));
    let csv = s.path("t.csv").to_string_lossy().into_owned();
    let r = cli(&["run", &cir, "-o", &csv]);
    let text = fs::read_to_string(&csv).unwrap_or_default();
    let table = if text.is_empty() {
        Table::parse("time")
    } else {
        Table::parse(&text)
    };
    (r.code, table, r.err)
}

/// [`run_with`] on the library of the repository; the run must succeed.
fn run_ok(body: &str) -> Table {
    let (code, t, err) = run_with(&library_path(), body);
    assert_eq!(code, 0, "{err}");
    t
}

/// Time of the first crossing of `level` in `y` from index `from` on (rising or falling),
/// linearly interpolated.
fn crossing(t: &[f64], y: &[f64], level: f64, from: usize, rising: bool) -> Option<f64> {
    for k in from.max(1)..y.len() {
        let (a, b) = (y[k - 1], y[k]);
        let hit = if rising {
            a < level && b >= level
        } else {
            a >= level && b < level
        };
        if hit {
            return Some(t[k - 1] + (level - a) / (b - a) * (t[k] - t[k - 1]));
        }
    }
    None
}

/// Peak value and time parameters of one pulse.
#[derive(Debug)]
struct Pulse {
    peak: f64,
    /// 10-90 % rise time.
    rise: f64,
    /// Width at 50 % of the peak.
    width: f64,
    /// Front time T1 of IEC 61000-4-5 (`1.67 (t90 - t30)` for voltage, `1.25 (t90 - t10)`
    /// for current).
    front: f64,
    /// Duration T2: from the virtual origin O1 to 50 % on the tail.
    duration: f64,
}

/// Pulse parameters of `y` over `t`; `voltage` selects the front time definition.
fn pulse(t: &[f64], y: &[f64], voltage: bool) -> Pulse {
    let (ip, peak) = y
        .iter()
        .copied()
        .enumerate()
        .fold((0, f64::MIN), |m, (k, v)| if v > m.1 { (k, v) } else { m });
    let at = |f: f64| crossing(t, y, f * peak, 0, true).expect("front crossing");
    let t10 = at(0.1);
    let t30 = at(0.3);
    let t50 = at(0.5);
    let t90 = at(0.9);
    let tail = crossing(t, y, 0.5 * peak, ip, false).expect("tail crossing");
    let (lo, t_lo, factor) = if voltage {
        (0.3, t30, 1.67)
    } else {
        (0.1, t10, 1.25)
    };
    let origin = t_lo - lo * (t90 - t_lo) / (0.9 - lo);
    Pulse {
        peak,
        rise: t90 - t10,
        width: tail - t50,
        front: factor * (t90 - t_lo),
        duration: tail - origin,
    }
}

/// Failure text when `value` is not within `rel` of `nominal`; names the parameter.
fn within(name: &str, value: f64, nominal: f64, rel: f64) -> Option<String> {
    if (value - nominal).abs() <= rel * nominal.abs() {
        None
    } else {
        Some(format!(
            "{name} {value:.4e} outside {nominal:.4e} +-{:.0} %",
            rel * 100.0
        ))
    }
}

/// Collect the failures of a list of checks.
fn failures(checks: Vec<Option<String>>) -> Vec<String> {
    checks.into_iter().flatten().collect()
}

/// Root mean square of `y` over `t` in `[from, to]` (trapezoid on the samples).
fn rms(t: &[f64], y: &[f64], from: f64, to: f64) -> f64 {
    let mut sum = 0.0;
    for k in 1..t.len() {
        let (a, b) = (t[k - 1].max(from), t[k].min(to));
        if b > a {
            let ya = y[k - 1] + (y[k] - y[k - 1]) * (a - t[k - 1]) / (t[k] - t[k - 1]);
            let yb = y[k - 1] + (y[k] - y[k - 1]) * (b - t[k - 1]) / (t[k] - t[k - 1]);
            sum += (ya * ya + ya * yb + yb * yb) / 3.0 * (b - a);
        }
    }
    (sum / (to - from)).sqrt()
}

/// Total harmonic distortion of `y` with fundamental `f` over whole periods in
/// `[from, from + periods / f]`: harmonics 2 to 40 against the fundamental (DFT after
/// linear resampling).
// Test-side analysis only: std maths is fine here (no simulation result depends on it).
#[allow(clippy::disallowed_methods)]
fn thd(t: &[f64], y: &[f64], f: f64, from: f64, periods: usize) -> f64 {
    let n = 4096 * periods;
    let span = periods as f64 / f;
    let mut samples = Vec::with_capacity(n);
    let mut k = 1;
    for i in 0..n {
        let ti = from + span * i as f64 / n as f64;
        while k < t.len() - 1 && t[k] < ti {
            k += 1;
        }
        let w = (ti - t[k - 1]) / (t[k] - t[k - 1]);
        samples.push(y[k - 1] + w * (y[k] - y[k - 1]));
    }
    let amplitude = |h: usize| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, s) in samples.iter().enumerate() {
            let ph = std::f64::consts::TAU * (h * periods) as f64 * i as f64 / n as f64;
            re += s * ph.cos();
            im += s * ph.sin();
        }
        (re * re + im * im).sqrt()
    };
    let fundamental = amplitude(1);
    let harmonics: f64 = (2..=40).map(|h| amplitude(h).powi(2)).sum();
    harmonics.sqrt() / fundamental
}

// ---------------------------------------------------------------------------------------
// R1: mains source
// ---------------------------------------------------------------------------------------

/// C1: 230 V RMS and 50 Hz into 1 kOhm.
#[test]
fn mains_rms_and_frequency_into_1k() {
    let t = run_ok("X1 l 0 generic_mains_source\nR1 l 0 1k\n.tran 10u 100m 0 20u");
    let (time, v) = (t.col("time"), t.col("v(l)"));
    let vrms = rms(time, v, 20e-3, 100e-3);
    assert!((vrms - 230.0).abs() <= 0.005 * 230.0, "rms {vrms}");
    let mut rises = Vec::new();
    let mut k = time.partition_point(|&x| x < 20e-3);
    while let Some(x) = crossing(time, v, 0.0, k, true) {
        rises.push(x);
        k = time.partition_point(|&s| s <= x + 1e-3);
    }
    assert_eq!(rises.len(), 4, "{rises:?}");
    let f = 3.0 / (rises[3] - rises[0]);
    assert!((f - 50.0).abs() <= 0.001 * 50.0, "f {f}");
}

/// R1: 120 V / 60 Hz configuration.
#[test]
fn mains_us_configuration() {
    let t = run_ok("X1 l 0 generic_mains_source rms=120 f=60\nR1 l 0 1k\n.tran 10u 100m 0 20u");
    let vrms = rms(t.col("time"), t.col("v(l)"), 50e-3, 100e-3);
    assert!((vrms - 120.0).abs() <= 0.005 * 120.0, "rms {vrms}");
}

/// C2: a dip to 50 % for 100 ms gives 115 V RMS over the dip; 230 V before it.
#[test]
fn mains_dip_to_50_percent() {
    let t = run_ok(
        "X1 l 0 generic_mains_source dip_start=100m dip_dur=100m dip_res=50\nR1 l 0 1k\n\
         .tran 10u 250m 0 20u",
    );
    let (time, v) = (t.col("time"), t.col("v(l)"));
    let dip = rms(time, v, 100e-3, 200e-3);
    assert!((dip - 115.0).abs() <= 0.02 * 115.0, "dip rms {dip}");
    let before = rms(time, v, 20e-3, 100e-3);
    assert!((before - 230.0).abs() <= 0.005 * 230.0, "rms {before}");
}

/// R1: harmonics add to the fundamental (THD of 5 % 3rd + 3 % 5th = 5.83 %).
#[test]
fn mains_harmonics_give_expected_thd() {
    let t = run_ok("V1 l 0 mains(rms=230 f=50 harm=(3 5 0 5 3 0))\nR1 l 0 1k\n.tran 10u 40m 0 10u");
    let d = thd(t.col("time"), t.col("v(l)"), 50.0, 0.0, 2);
    assert!((d - 0.0583).abs() < 0.001, "thd {d}");
}

/// C3: harmonics sum above 100 % is E1340.
#[test]
fn mains_harmonics_above_100_percent_is_e1340() {
    let (code, _, err) = run_with(
        &library_path(),
        "V1 l 0 mains(rms=230 f=50 harm=(3 60 0 5 50 0))\nR1 l 0 1k\n.tran 10u 20m",
    );
    assert_eq!(code, 1);
    assert!(
        err.ends_with(":3: error E1340: v1: harmonics sum 110 % exceeds 100 %\n"),
        "{err}"
    );
}

/// E1341: invalid arguments of the interference functions.
#[test]
fn invalid_interference_arguments_are_e1341() {
    let cases = [
        (
            "V1 l 0 mains(rms=230 volts=3)",
            "error E1341: v1: mains: unknown parameter 'volts'; known: rms, f, phase, harm, dips",
        ),
        (
            "V1 l 0 mains(harm=(3 5))",
            "error E1341: v1: mains: harm needs groups of 3 numbers (order, % of fundamental, \
             phase in degrees)",
        ),
        (
            "V1 l 0 mains(harm=(1.5 5 0))",
            "error E1341: v1: mains: harmonic order 1.5 must be an integer of at least 2",
        ),
        (
            "V1 l 0 mains(dips=(0.1 0.1 50 0.15 0.1 0))",
            "error E1341: v1: mains: dips must not overlap",
        ),
        ("V1 l 0 eft(rep=5k)", "error E1341: v1: eft: level missing"),
        (
            "V1 l 0 eft level=1k",
            "error E1341: v1: eft: arguments must be key=value pairs in parentheses",
        ),
        (
            "V1 l 0 wifi(duty=120)",
            "error E1341: v1: wifi: duty must lie between 0 and 100 %",
        ),
        (
            "V1 l 0 rfam(level=3 f=-1)",
            "error E1341: v1: rfam: f must be positive",
        ),
        (
            "V1 l 0 esd(level=4k level=2k)",
            "error E1341: v1: esd: level given twice",
        ),
    ];
    for (line, expected) in cases {
        let (code, _, err) = run_with(&library_path(), &format!("{line}\nR1 l 0 1k\n.tran 1u 1m"));
        assert_eq!(code, 1, "{line}");
        assert!(err.ends_with(&format!(":3: {expected}\n")), "{line}: {err}");
    }
}

/// LoHuWiKa#129: a telegraph with about 1000 toggles imports and runs; same seed, same
/// waveform.
#[test]
fn telegraph_with_1000_toggles_runs() {
    let body = "V1 l 0 telegraph(ton=10u toff=10u)\nR1 l 0 1k\n.tran 1u 10m";
    let a = run_ok(body);
    let v = a.col("v(l)");
    let toggles = v
        .windows(2)
        .filter(|w| (w[0] < 0.5) != (w[1] < 0.5))
        .count();
    // Mean 10 us per toggle over 10 ms: about 990.
    assert!((900..=1100).contains(&toggles), "{toggles} toggles");
    assert_eq!(run_ok(body).col("v(l)"), v);
}

/// LoHuWiKa#129: more than 1e6 toggles up to the stop time is E1341, before any large
/// allocation (`ton=1n toff=1n` over 1 s would be about 2e9 trace points).
#[test]
fn telegraph_above_the_toggle_limit_is_e1341() {
    let start = std::time::Instant::now();
    let (code, _, err) = run_with(
        &library_path(),
        "V1 l 0 telegraph(ton=1n toff=1n)\nR1 l 0 1k\n.tran 1n 1",
    );
    let took = start.elapsed();
    assert_eq!(code, 1);
    assert!(
        err.ends_with(
            ":3: error E1341: v1: telegraph: more than 1000000 toggles up to the .tran stop \
             time (expected about 990099010); use longer ton and toff or a shorter .tran\n"
        ),
        "{err}"
    );
    assert!(took.as_secs_f64() < 1.0, "{took:?}");
}

// ---------------------------------------------------------------------------------------
// R2: odd mains loads
// ---------------------------------------------------------------------------------------

/// C4: a switch-mode supply draws peaky current: crest factor above 2.5.
#[test]
fn smps_load_draws_peaky_current() {
    let t = run_ok(
        "X1 l 0 generic_mains_source\nVa l a 0\nX2 a 0 generic_smps_load p=100\n\
         .tran 10u 200m 0 50u",
    );
    let (time, i) = (t.col("time"), t.col("i(va)"));
    let from = time.partition_point(|&x| x < 100e-3);
    let peak = i[from..].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    let irms = rms(time, i, 100e-3, 200e-3);
    assert!(peak / irms > 2.5, "crest factor {}", peak / irms);
    // About 100 W from the mains (rectifier and snubber losses on top).
    let p = 230.0 * irms;
    assert!(p > 100.0, "apparent power {p}");
}

/// C5: dimmer with firing angle 0 is a resistive load (THD below 1 %); 90 degrees is not.
#[test]
fn dimmer_angle_0_is_resistive_and_90_is_not() {
    let body = |alpha: u32| {
        format!(
            "X1 l 0 generic_mains_source\nVa l a 0\nX2 a 0 generic_dimmer_lamp p=100 \
             alpha={alpha}\n.tran 10u 60m 0 10u"
        )
    };
    let t = run_ok(&body(0));
    let d0 = thd(t.col("time"), t.col("i(va)"), 50.0, 20e-3, 2);
    assert!(d0 < 0.01, "thd at 0 degrees {d0}");
    let irms = rms(t.col("time"), t.col("i(va)"), 20e-3, 60e-3);
    assert!(
        (irms - 100.0 / 230.0).abs() < 0.01 * 100.0 / 230.0,
        "irms {irms}"
    );
    let t = run_ok(&body(90));
    let d90 = thd(t.col("time"), t.col("i(va)"), 50.0, 20e-3, 2);
    assert!(d90 > 0.3, "thd at 90 degrees {d90}");
}

/// R2: motor start draws k times the rated current, decaying with tau.
#[test]
fn motor_inrush_decays() {
    let t = run_ok(
        "X1 l 0 generic_mains_source\nVa l a 0\nX2 a 0 generic_motor_inrush p=1k k=6 tau=50m \
         ton=20m\n.tran 10u 400m 0 20u",
    );
    let (time, i) = (t.col("time"), t.col("i(va)"));
    let window = |a: f64, b: f64| rms(time, i, a, b);
    let rated = 1000.0 / 230.0;
    assert!(window(0.0, 20e-3) < 0.01, "off before ton");
    let start = window(20e-3, 40e-3) / rated;
    assert!(start > 4.0 && start < 6.0, "start ratio {start}");
    let end = window(360e-3, 400e-3) / rated;
    assert!((end - 1.0).abs() < 0.05, "end ratio {end}");
}

/// R2: compressor cycles on and off with an inrush at every start.
#[test]
fn compressor_cycles() {
    let t = run_ok(
        "X1 l 0 generic_mains_source\nVa l a 0\nX2 a 0 generic_compressor p=150 k=5 tau=20m \
         ton=100m toff=100m\n.tran 20u 400m 0 50u",
    );
    let (time, i) = (t.col("time"), t.col("i(va)"));
    let rated = 150.0 / 230.0;
    for (a, b, lo, hi) in [
        (0.0, 20e-3, 2.5, 5.0),
        (80e-3, 100e-3, 0.9, 1.2),
        (120e-3, 200e-3, 0.0, 0.01),
        (200e-3, 220e-3, 2.5, 5.0),
    ] {
        let r = rms(time, i, a, b) / rated;
        assert!(r >= lo && r <= hi, "{a}..{b}: {r}");
    }
}

/// R2: random load: same seed, same waveform; other seed, other waveform.
#[test]
fn random_load_is_seeded() {
    let body = |seed: u32| {
        format!(
            "X1 l 0 generic_mains_source\nVa l a 0\nX2 a 0 generic_random_load p=500 ton=20m \
             toff=20m seed={seed}\n.tran 20u 300m 0 50u"
        )
    };
    let a = run_ok(&body(1));
    let b = run_ok(&body(1));
    let c = run_ok(&body(2));
    assert_eq!(a.col("i(va)"), b.col("i(va)"));
    let on = |t: &Table| {
        let i = t.col("i(va)");
        i.iter().filter(|v| v.abs() > 0.5).count()
    };
    assert!(on(&a) > 0, "the load switches on");
    assert_ne!(on(&a), on(&c));
}

// ---------------------------------------------------------------------------------------
// R3: EMC pulses
// ---------------------------------------------------------------------------------------

/// EFT pulse checks in 50 Ohm (IEC 61000-4-4: rise 5 ns +-30 %, duration 50 ns +-30 %,
/// peak half the open-circuit level +-10 %).
fn eft_failures(t: &Table, level: f64) -> Vec<String> {
    let p = pulse(t.col("time"), t.col("v(o)"), false);
    failures(vec![
        within("EFT rise time", p.rise, 5e-9, 0.3),
        within("EFT duration", p.width, 50e-9, 0.3),
        within("EFT peak in 50 Ohm", p.peak, level / 2.0, 0.1),
    ])
}

/// C6: EFT pulse into 50 Ohm.
#[test]
fn eft_into_50_ohm_meets_iec_61000_4_4() {
    let t = run_ok("X1 o 0 generic_eft_generator level=2k delay=100n\nRl o 0 50\n.tran 1n 1u");
    assert_eq!(eft_failures(&t, 2000.0), Vec::<String>::new());
}

/// R3: EFT burst at 100 kHz: 75 pulses in 0.75 ms, 10 us apart; the next burst 300 ms later.
#[test]
fn eft_burst_structure_at_100_khz() {
    let t = run_ok("X1 o 0 generic_eft_generator level=1k rep=100k\nRl o 0 50\n.tran 1u 301m");
    let (time, v) = (t.col("time"), t.col("v(o)"));
    let mut starts = Vec::new();
    let mut k = 0;
    while let Some(x) = crossing(time, v, 250.0, k, true) {
        starts.push(x);
        k = time.partition_point(|&s| s <= x + 1e-6);
    }
    assert_eq!(starts.len(), 150, "two bursts of 75 pulses");
    assert!((starts[1] - starts[0] - 10e-6).abs() < 0.1e-6);
    assert!((starts[74] - 0.74e-3).abs() < 0.1e-6, "{}", starts[74]);
    assert!((starts[75] - 0.3).abs() < 0.1e-6, "{}", starts[75]);
}

/// C16: a `.tran` maximum step of 1 us is reduced near the pulses, with a notice; the
/// waveform still meets C6.
#[test]
fn eft_with_coarse_max_step_is_reduced_with_notice() {
    let (code, t, err) = run_with(
        &library_path(),
        "X1 o 0 generic_eft_generator level=2k delay=1u\nRl o 0 50\n.tran 1u 3u 0 1u",
    );
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains(": notice: v.x1.v1: max step 1e-06 too large for rise time 5e-09; reduced\n"),
        "{err}"
    );
    assert_eq!(eft_failures(&t, 2000.0), Vec::<String>::new());
}

/// C9: EFT level 10 kV runs, with a notice.
#[test]
fn eft_level_outside_standard_gives_notice() {
    let (code, _, err) = run_with(
        &library_path(),
        "V1 o 0 eft(level=10k)\nRl o 0 50\n.tran 1n 200n",
    );
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains(":3: notice: v1: level 10000 V outside IEC 61000-4-4 levels\n"),
        "{err}"
    );
    // A level of the standard gives no level notice.
    let (_, _, err) = run_with(
        &library_path(),
        "V1 o 0 eft(level=4k)\nRl o 0 50\n.tran 1n 200n",
    );
    assert!(!err.contains("outside IEC"), "{err}");
}

/// Surge checks (IEC 61000-4-5): open circuit 1.2 us +-30 % / 50 us +-20 %, short circuit
/// 8 us +-20 % / 20 us +-20 %, peaks level and level / 2 Ohm (+-10 %).
fn surge_failures(lib: &str) -> Vec<String> {
    let (code, t, err) = run_with(
        lib,
        "X1 o 0 generic_surge_generator level=1k delay=10u\nRl o 0 1meg\n\
         X2 s 0 generic_surge_generator level=1k delay=10u\nVsh s 0 0\n.tran 10n 200u",
    );
    if code != 0 {
        return vec![err];
    }
    let v = pulse(t.col("time"), t.col("v(o)"), true);
    let i = pulse(t.col("time"), t.col("i(vsh)"), false);
    failures(vec![
        within("surge open-circuit front time", v.front, 1.2e-6, 0.3),
        within("surge open-circuit duration", v.duration, 50e-6, 0.2),
        within("surge open-circuit peak", v.peak, 1000.0, 0.1),
        within("surge short-circuit front time", i.front, 8e-6, 0.2),
        within("surge short-circuit duration", i.duration, 20e-6, 0.2),
        within("surge short-circuit peak", i.peak, 500.0, 0.1),
    ])
}

/// C7: surge open-circuit voltage and short-circuit current.
#[test]
fn surge_open_and_short_circuit_meet_iec_61000_4_5() {
    assert_eq!(surge_failures(&library_path()), Vec::<String>::new());
}

/// C13: a copy of the library whose generator front is too slow fails and names it.
#[test]
fn surge_reference_test_detects_wrong_front() {
    let text = fs::read_to_string(library_path()).expect("library");
    assert!(text.contains("Lr b c 10.87u"));
    let mut s = Scratch::new();
    let lib = s.write("slow.lib", &text.replace("Lr b c 10.87u", "Lr b c 22u"));
    let f = surge_failures(&lib);
    assert!(
        f.iter()
            .any(|m| m.starts_with("surge open-circuit front time ")),
        "{f:?}"
    );
}

/// R3: line-earth coupling (10 Ohm + 9 uF): short-circuit peak about level / 12 Ohm.
#[test]
fn surge_line_earth_coupling_is_12_ohm() {
    let t = run_ok("X1 s 0 generic_surge_cdn_le level=2k delay=10u\nVsh s 0 0\n.tran 10n 200u");
    let peak = t.col("i(vsh)").iter().fold(0.0_f64, |m, v| m.max(*v));
    assert!(
        (peak - 2000.0 / 12.0).abs() < 0.15 * 2000.0 / 12.0,
        "{peak}"
    );
}

/// C8: ESD level 2 (4 kV) into 2 Ohm: first peak 15 A +-15 %, rise 0.8 ns +-25 %,
/// 8 A at 30 ns and 4 A at 60 ns (+-30 %).
#[test]
fn esd_level_2_into_2_ohm_meets_iec_61000_4_2() {
    let t = run_ok("X1 o 0 generic_esd_generator level=4k delay=10n\nRt o 0 2\n.tran 1n 200n");
    let time = t.col("time");
    let i: Vec<f64> = t.col("v(o)").iter().map(|v| v / 2.0).collect();
    let p = pulse(time, &i, false);
    let t10 = crossing(time, &i, 0.1 * p.peak, 0, true).expect("value");
    let at = |x: f64| t.at("v(o)", t10 + x) / 2.0;
    let f = failures(vec![
        within("ESD first peak", p.peak, 15.0, 0.15),
        within("ESD rise time", p.rise, 0.8e-9, 0.25),
        within("ESD current at 30 ns", at(30e-9), 8.0, 0.3),
        within("ESD current at 60 ns", at(60e-9), 4.0, 0.3),
    ]);
    assert_eq!(f, Vec::<String>::new());
}

/// R3: ESD level 4 (8 kV) scales the current (30 A first peak); 9 kV gives a notice.
#[test]
fn esd_scales_with_level() {
    let t = run_ok("X1 o 0 generic_esd_generator level=8k\nRt o 0 2\n.tran 1n 100n");
    let peak = t.col("v(o)").iter().fold(0.0_f64, |m, v| m.max(*v)) / 2.0;
    assert!((peak - 30.0).abs() < 0.15 * 30.0, "{peak}");
    let (code, _, err) = run_with(
        &library_path(),
        "I1 0 o esd(level=9k)\nRt o 0 2\n.tran 1n 100n",
    );
    assert_eq!(code, 0);
    assert!(
        err.contains(":3: notice: i1: level 9000 V outside IEC 61000-4-2 levels\n"),
        "{err}"
    );
}

// ---------------------------------------------------------------------------------------
// R4: RF
// ---------------------------------------------------------------------------------------

/// C10: conducted RF, 10 MHz, 10 V EMF behind 150 Ohm into 150 Ohm: 5 V carrier, 80 % AM
/// at 1 kHz.
#[test]
fn conducted_rf_into_150_ohm() {
    let t = run_ok("X1 o 0 generic_rf_cdn level=10 f=10meg\nRl o 0 150\n.tran 5n 1.1m");
    let (time, v) = (t.col("time"), t.col("v(o)"));
    // Envelope: largest value per carrier period.
    let mut env: Vec<(f64, f64)> = Vec::new();
    let mut k = 0;
    while k < time.len() {
        let start = time[k];
        let mut best = (start, f64::MIN);
        while k < time.len() && time[k] < start + 100e-9 {
            if v[k] > best.1 {
                best = (time[k], v[k]);
            }
            k += 1;
        }
        env.push(best);
    }
    let max = env.iter().fold(f64::MIN, |m, e| m.max(e.1));
    let min = env.iter().fold(f64::MAX, |m, e| m.min(e.1));
    let carrier = (max + min) / 2.0 / std::f64::consts::SQRT_2;
    let depth = (max - min) / (max + min);
    let f = failures(vec![
        within("RF carrier RMS", carrier, 5.0, 0.05),
        within("RF AM depth", depth, 0.8, 0.05),
    ]);
    assert_eq!(f, Vec::<String>::new());
    // Envelope maximum at a quarter of the 1 kHz modulation period.
    let t_max = env
        .iter()
        .fold((0.0, f64::MIN), |m, e| if e.1 > m.1 { *e } else { m })
        .0;
    assert!((t_max - 0.25e-3).abs() < 5e-6, "{t_max}");
}

/// C11 and R4: Wi-Fi coupling into a trace: amplitude 2 pi f M I during bursts; duty 0 %
/// couples nothing.
#[test]
fn wifi_coupling_follows_duty() {
    let body = |duty: u32| {
        format!(
            "Vs a 0 0\nX1 a b 0 generic_wifi_coupling i_ant=50m m=1n cm=0 duty={duty} burst=1m\n\
             Rl b 0 50\n.tran 1u 10m"
        )
    };
    let t = run_ok(&body(30));
    let v = t.col("v(b)");
    let amp = 2.0 * std::f64::consts::PI * 2.4e9 * 1e-9 * 50e-3;
    let max = v.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    assert!((max - amp).abs() < 1e-6 * amp, "{max} {amp}");
    let on = rms(t.col("time"), v, 0.0, 10e-3) / amp;
    assert!((on * on - 0.3).abs() < 0.01, "duty {}", on * on);
    let t = run_ok(&body(0));
    assert!(t.col("v(b)").iter().all(|x| *x == 0.0));
}

/// R4: capacitive coupling injects 2 pi f Cm V into the victim node.
#[test]
fn wifi_capacitive_coupling() {
    let t = run_ok(
        "X1 a b 0 generic_wifi_coupling v_ant=10 m=0 cm=0.1p duty=100 rise=0\nRa a 0 50\n\
         Rl b 0 50\n.tran 1u 1m",
    );
    // The injected current sees both ends of the trace: 50 Ohm || 50 Ohm.
    let amp = 2.0 * std::f64::consts::PI * 2.4e9 * 0.1e-12 * 10.0 * 25.0;
    let last = *t.col("v(b)").last().expect("value");
    assert!((last - amp).abs() < 1e-3 * amp, "{last} {amp}");
}

// ---------------------------------------------------------------------------------------
// R6: example; R7: docs
// ---------------------------------------------------------------------------------------

/// C14 and C15: the EMC immunity example passes; without the TVS diode it fails.
#[test]
fn emc_immunity_example_passes_and_fails_without_tvs() {
    let dir = Path::new(ROOT).join("examples/emc-immunity");
    let cir = dir.join("circuit.cir");
    let mut s = Scratch::new();
    let out = s.write("out.csv", "");
    let r = cli(&["run", &cir.to_string_lossy(), "-o", &out]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.err.contains("| PASS"), "{}", r.err);
    let text = fs::read_to_string(&cir).expect("example netlist");
    assert!(text.contains("\nDtvs "), "TVS line");
    let without: String = text
        .lines()
        .filter(|l| !l.starts_with("Dtvs ") && !l.starts_with("Rtvs "))
        .map(|l| format!("{l}\n"))
        .collect();
    let copy = s.write(
        "no_tvs.cir",
        &without.replace(
            "../../library/spice/interference.lib",
            &format!("\"{}\"", library_path()),
        ),
    );
    let r = cli(&["run", &copy, "-o", &out]);
    assert_eq!(r.code, 3, "{}", r.err);
    assert!(r.err.contains("| FAIL"), "{}", r.err);
}

/// C17: the links of the docs page are valid.
#[test]
fn interference_docs_links_are_valid() {
    let (text, base) = repo_doc("docs/parts/interference.md");
    assert_eq!(broken_links(&text, &base), Vec::<String>::new());
    for name in [
        "generic_mains_source",
        "generic_smps_load",
        "generic_eft_generator",
        "generic_surge_generator",
        "generic_esd_generator",
        "generic_rf_cdn",
        "generic_wifi_coupling",
        "E1340",
    ] {
        assert!(text.contains(name), "{name} not documented");
    }
}

/// C18: a copy of the docs page with one broken link fails the check and names it.
#[test]
fn interference_docs_broken_link_is_named() {
    let (text, base) = repo_doc("docs/parts/interference.md");
    let broken = format!("{text}\n[missing](../nope/missing.md)\n");
    assert_eq!(broken_links(&broken, &base), ["../nope/missing.md"]);
}
