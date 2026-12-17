// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! A circuit the compiled solver does not know runs on the general solver: same bits,
//! reason in `Table::fallback` (LoHuWiKa#162 R6, check C9).
#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{BjtParams, Circuit, LteMethod, Settings, Waveform};

/// Common-emitter stage; `vaf` > 0 adds the Early effect.
fn stage(vaf: f64) -> Circuit {
    let mut c = Circuit::new();
    let dc = Waveform {
        high: 5.0,
        ..Waveform::default()
    };
    let input = Waveform {
        low: 0.6,
        high: 0.8,
        rise: 1e-4,
        fall: 1e-4,
        on: 5e-4,
        period: 1e-3,
        ..Waveform::default()
    };
    c.voltage("vcc", "0", dc, "i(v1)").unwrap();
    c.voltage("in", "0", input, "").unwrap();
    c.resistor("in", "b", 1e3).unwrap();
    c.resistor("vcc", "c", 1e3).unwrap();
    let m = BjtParams {
        vaf,
        cje: 1e-12,
        ..BjtParams::default()
    };
    c.npn_model("c", "b", "0", &m).unwrap();
    c
}

/// The settings of `lohuwika run`.
fn settings(compiled: bool) -> Settings {
    Settings {
        stop: 3e-3,
        max_step: 1e-5,
        adaptive: true,
        lte_method: LteMethod::Predictor,
        newton_max: 10,
        newton_cut: 8.0,
        predict_guess: true,
        compiled,
        ..Settings::default()
    }
}

fn bits(c: &Circuit, s: &Settings) -> Vec<u64> {
    let r = c.run(s).unwrap();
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
fn early_effect_runs_on_the_general_solver_with_the_same_bits() {
    let c = stage(50.0);
    let table = c.run_table(&settings(true)).unwrap();
    assert_eq!(table.fallback, Some("Early effect"));
    assert_eq!(bits(&c, &settings(true)), bits(&c, &settings(false)));
}

#[test]
fn the_same_stage_without_early_effect_is_compiled() {
    let c = stage(0.0);
    let table = c.run_table(&settings(true)).unwrap();
    assert_eq!(table.fallback, None);
}
