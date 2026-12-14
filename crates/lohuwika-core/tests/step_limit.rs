// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#118: step limit of a transient run (`Settings::max_steps`, `step_limit`).
#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{Circuit, Settings, Waveform, MIN_DEFAULT_STEPS};

fn rc() -> Circuit {
    let mut c = Circuit::new();
    let v = Waveform {
        high: 1.0,
        ..Waveform::default()
    };
    c.voltage("IN", "0", v, "").unwrap();
    c.resistor("IN", "OUT", 1000.0).unwrap();
    c.capacitor("OUT", "0", 1e-6).unwrap();
    c
}

#[test]
fn default_limit_is_the_larger_of_3e6_and_100_steps_per_max_step() {
    let s = Settings {
        stop: 1e-3,
        max_step: 1e-6,
        ..Settings::default()
    };
    assert_eq!(s.step_limit(), MIN_DEFAULT_STEPS);
    assert_eq!(MIN_DEFAULT_STEPS, 3_000_000);
    let long = Settings {
        stop: 8.0,
        max_step: 1e-7,
        ..Settings::default()
    };
    assert_eq!(long.step_limit(), 8_000_000_000);
    let given = Settings {
        max_steps: Some(7),
        ..long
    };
    assert_eq!(given.step_limit(), 7);
}

#[test]
fn huge_default_saturates_without_overflow() {
    let s = Settings {
        stop: 1e300,
        max_step: 1e-300,
        ..Settings::default()
    };
    assert_eq!(s.step_limit(), u64::MAX);
}

#[test]
fn limit_reached_names_limit_time_and_option() {
    for adaptive in [false, true] {
        let s = Settings {
            stop: 1e-3,
            max_step: 1e-5,
            adaptive,
            max_steps: Some(10),
            ..Settings::default()
        };
        let e = rc().run(&s).unwrap_err();
        let m = e.message();
        assert!(
            m.starts_with("maximum step count 10 exceeded at t = "),
            "adaptive {adaptive}: {m}"
        );
        assert!(m.ends_with(" s; raise it with --max-steps"), "{m}");
    }
    let s = Settings {
        stop: 1e-3,
        max_step: 1e-5,
        max_steps: Some(10),
        ..Settings::default()
    };
    assert_eq!(
        rc().run(&s).unwrap_err().message(),
        "maximum step count 10 exceeded at t = 1.000000e-4 s; raise it with --max-steps"
    );
}

#[test]
fn exact_limit_is_enough() {
    // 1 ms / 10 us = 100 fixed steps, no breakpoints.
    let s = Settings {
        stop: 1e-3,
        max_step: 1e-5,
        max_steps: Some(100),
        ..Settings::default()
    };
    let r = rc().run(&s).unwrap();
    assert_eq!(r.accepted, 100);
    let fewer = Settings {
        max_steps: Some(99),
        ..s
    };
    assert!(rc().run(&fewer).is_err());
}

mod speed_medium {
    use super::*;

    #[test]
    fn default_limit_lets_a_run_beyond_3e6_steps_finish() {
        // 3.1 s at a fixed 1 us step: 3.1e6 steps. Before LoHuWiKa#118 the fixed limit of
        // 3e6 stopped this run; the default is now 100 * 3.1 / 1e-6 = 3.1e8.
        let s = Settings {
            stop: 3.1,
            max_step: 1e-6,
            ..Settings::default()
        };
        let r = rc().run(&s).unwrap();
        assert!(r.accepted >= 3_100_000, "accepted {}", r.accepted);
        let fixed = Settings {
            max_steps: Some(MIN_DEFAULT_STEPS),
            ..s
        };
        let m = rc().run(&fixed).unwrap_err().message().to_owned();
        assert!(
            m.starts_with("maximum step count 3000000 exceeded at t = 3.0"),
            "{m}"
        );
    }
}
