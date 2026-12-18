// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Cleanup 203 (A8): one run on several cores gives the same bits as on one core also with
//! junctions, BJTs and charges (moves of `Job::Solved`, `Job::Charges`, the junction split of
//! the parts). The CLI test `threads.rs` uses MOSFETs only.
#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{
    BjtParams, Circuit, DiodeParams, LteMethod, Settings, SimResult, Waveform,
};

/// `n` independent stages from one supply and one input: a BJT with junction capacitance, a
/// diode with capacitance, resistors.
fn bank(n: usize) -> Circuit {
    let mut c = Circuit::new();
    let dc = Waveform {
        high: 5.0,
        ..Waveform::default()
    };
    let input = Waveform {
        low: 0.0,
        high: 1.0,
        rise: 1e-6,
        fall: 1e-6,
        on: 5e-6,
        period: 1e-5,
        ..Waveform::default()
    };
    c.voltage("vcc", "0", dc, "i(v1)").unwrap();
    c.voltage("in", "0", input, "").unwrap();
    let q = BjtParams {
        cje: 1e-12,
        cjc: 1e-12,
        ..BjtParams::default()
    };
    let d = DiodeParams {
        cjo: 1e-12,
        ..DiodeParams::default()
    };
    for i in 0..n {
        let (b, col, a) = (format!("b{i}"), format!("c{i}"), format!("a{i}"));
        c.resistor("in", &b, 1e4 + i as f64).unwrap();
        c.resistor("vcc", &col, 1e3).unwrap();
        c.npn_model(&col, &b, "0", &q).unwrap();
        c.resistor(&col, &a, 1e3).unwrap();
        c.diode_model(&a, "0", &d).unwrap();
    }
    c
}

fn settings(threads: usize) -> Settings {
    Settings {
        stop: 2e-5,
        max_step: 2e-8,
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

fn bits(r: &SimResult) -> Vec<u64> {
    r.samples
        .iter()
        .flat_map(|x| {
            std::iter::once(x.time)
                .chain(x.volts.iter().copied())
                .chain(x.amps.iter().copied())
        })
        .map(f64::to_bits)
        .collect()
}

#[test]
fn junctions_and_charges_give_the_same_bits_on_every_core_count() {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let c = bank(120);
    let one = c.run(&settings(1)).unwrap();
    assert_eq!(one.threads, 1);
    let want = bits(&one);
    for k in [2, 3, 4] {
        let r = c.run(&settings(k)).unwrap();
        if cores >= 2 {
            assert!(r.threads >= 2, "{k} cores asked, {} used", r.threads);
        }
        assert!(bits(&r) == want, "{k} cores: other bits");
    }
}
