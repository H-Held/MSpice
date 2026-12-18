// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Timing of the benchmark golden circuits (`bench_rc_ladder_*`, `bench_diode_chain_20`,
//! `bench_mos_bank_*`), the same circuits as `engine-golden/gen/bench_time.cpp`.
//!
//! Usage: `cargo run --release -p lohuwika-core --example bench_circuits -- <case> [runs=7]
//! [threads=0]`. Prints one line: `<case> <runs> <median_ms> <min_ms> <max_ms> <samples>
//! <threads used> <checksum>`. The first run is a warm-up and is not counted.
//!
//! `threads` is [`Settings::threads`] (LoHuWiKa#008): 0 automatic, else the upper limit. Only
//! the compiled solver shares a run among cores; the old cases run on the general solver
//! (fixed step) and always take one core. The cases of 008 (`bench_rc_ladder_2000`,
//! `bench_mos_bank_512`) use the settings of `lohuwika run`.

use std::time::Instant;

use lohuwika_core::sim::circuit::{Circuit, LteMethod, Method, Settings, SimResult, Waveform};

fn dc(v: f64) -> Waveform {
    Waveform {
        high: v,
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

fn run(c: &Circuit, s: &Settings) -> SimResult {
    c.run(s).unwrap_or_default()
}

/// The settings of `lohuwika run` (compiled solver), with at most `threads` cores.
fn run_settings(stop: f64, max_step: f64, threads: usize) -> Settings {
    Settings {
        stop,
        max_step,
        adaptive: true,
        lte_method: LteMethod::Predictor,
        newton_max: 10,
        newton_cut: 8.0,
        predict_guess: true,
        compiled: true,
        threads,
        ..Settings::default()
    }
}

/// RC line of `n` sections from a pulse source (LoHuWiKa#008), settings of `lohuwika run`.
fn bench_rc_line(n: usize, threads: usize) -> SimResult {
    let mut c = Circuit::new();
    let _ = c.voltage("IN", "0", pulse(0.0, 1.0, 1e-5, 1e-6, 1e-6, 4e-4, 1e-3), "");
    let mut prev = "IN".to_string();
    for i in 1..=n {
        let node = format!("n{i}");
        let _ = c.resistor(&prev, &node, 10.0);
        let _ = c.capacitor(&node, "0", 1e-9);
        prev = node;
    }
    run(&c, &run_settings(1e-3, 2e-6, threads))
}

/// `n` MOSFET switches with a drain resistor each, driven by one gate pulse (LoHuWiKa#008),
/// settings of `lohuwika run`.
fn bench_mos_switches(n: usize, threads: usize) -> SimResult {
    let mut c = Circuit::new();
    let _ = c.voltage("VDD", "0", dc(12.0), "");
    let _ = c.voltage(
        "G",
        "0",
        pulse(0.0, 5.0, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6),
        "",
    );
    for i in 0..n {
        let d = format!("D{i}");
        let _ = c.resistor("VDD", &d, 100.0 + i as f64 * 0.1);
        let _ = c.nmos(&d, "G", "0", 0.5, 2.0, 0.01);
        let _ = c.capacitor(&d, "0", 1e-10);
    }
    run(&c, &run_settings(200e-6, 1e-7, threads))
}

fn bench_rc_ladder(n: usize) -> SimResult {
    let mut c = Circuit::new();
    let _ = c.voltage("IN", "0", dc(1.0), "");
    let mut prev = "IN".to_string();
    for i in 1..=n {
        let node = format!("n{i}");
        let _ = c.resistor(&prev, &node, 1000.0);
        let _ = c.capacitor(&node, "0", 1e-6);
        prev = node;
    }
    run(
        &c,
        &Settings {
            stop: 1e-3,
            max_step: 2e-6,
            ..Settings::default()
        },
    )
}

fn bench_diode_chain(n: usize) -> SimResult {
    let mut c = Circuit::new();
    let _ = c.voltage("P", "0", dc(5.0), "");
    let _ = c.resistor("P", "d0", 1000.0);
    for i in 0..n {
        let _ = c.diode(&format!("d{i}"), &format!("d{}", i + 1), 1e-14, 0.02585);
    }
    let _ = c.resistor(&format!("d{n}"), "0", 100.0);
    run(
        &c,
        &Settings {
            stop: 1e-4,
            max_step: 1e-6,
            adaptive: true,
            ..Settings::default()
        },
    )
}

fn bench_mos_bank(n: usize) -> SimResult {
    let mut c = Circuit::new();
    let _ = c.voltage("VDD", "0", dc(12.0), "");
    let _ = c.voltage(
        "G",
        "0",
        pulse(0.0, 5.0, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6),
        "",
    );
    for i in 0..n {
        let d = format!("D{i}");
        let _ = c.resistor("VDD", &d, 100.0);
        let _ = c.nmos(&d, "G", "0", 0.5, 2.0, 0.01);
    }
    run(
        &c,
        &Settings {
            stop: 70e-6,
            max_step: 1e-7,
            method: Method::BackwardEuler,
            ..Settings::default()
        },
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let case = args.get(1).map_or("", String::as_str);
    let runs: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(7);
    let threads: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let build: Box<dyn Fn() -> SimResult> = match case {
        "bench_rc_ladder_10" => Box::new(|| bench_rc_ladder(10)),
        "bench_rc_ladder_100" => Box::new(|| bench_rc_ladder(100)),
        "bench_diode_chain_20" => Box::new(|| bench_diode_chain(20)),
        "bench_mos_bank_4" => Box::new(|| bench_mos_bank(4)),
        "bench_mos_bank_32" => Box::new(|| bench_mos_bank(32)),
        "bench_rc_ladder_2000" => Box::new(move || bench_rc_line(2000, threads)),
        "bench_mos_bank_512" => Box::new(move || bench_mos_switches(512, threads)),
        _ => {
            eprintln!("unknown case '{case}'");
            std::process::exit(2);
        }
    };
    let _warm = build();
    let mut times: Vec<f64> = (0..runs)
        .map(|_| {
            let t0 = Instant::now();
            let r = build();
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            std::hint::black_box(r.samples.len());
            ms
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let median = times[times.len() / 2];
    // Bit-level checksum of every sample (time, volts, amps): equal checksums mean identical
    // results, which the optimisations of the solver must keep.
    let mut checksum: u64 = 0xcbf2_9ce4_8422_2325;
    for s in &_warm.samples {
        for v in std::iter::once(&s.time)
            .chain(s.volts.iter())
            .chain(s.amps.iter())
        {
            checksum = (checksum ^ v.to_bits()).wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!(
        "{case} {runs} {median:.3} {:.3} {:.3} {} {} {checksum:016x}",
        times[0],
        times[times.len() - 1],
        _warm.samples.len(),
        _warm.threads
    );
}
