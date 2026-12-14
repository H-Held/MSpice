// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Checks the test-support random generators against libstdc++ output. The expected values
//! come from a g++ 16.2 (-std=c++20) program that draws, in this order, from one engine:
//! three raw outputs, three `uniform_real_distribution<double>`, five `uniform_int` and, for
//! mt19937_64, a `std::shuffle` of 0..11.

#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for test inputs and references of this helper, not for engine maths
mod support;

use support::{shuffle, uniform_int, uniform_real, Engine, Mt19937, Mt19937_64};

#[test]
#[allow(clippy::excessive_precision)] // 17 digits: the exact C++ output, round-trip
fn mt19937_matches_libstdcxx() {
    let mut a = Mt19937::new(1);
    let raw: Vec<u64> = (0..3).map(|_| a.next_raw()).collect();
    assert_eq!(raw, vec![1_791_095_845, 4_282_876_139, 3_093_770_124]);
    let real: Vec<f64> = (0..3).map(|_| uniform_real(&mut a, -1.0, 1.0)).collect();
    assert_eq!(real[0], -0.999_771_237_404_757_48);
    assert_eq!(real[1], -0.395_334_864_441_247_44);
    assert_eq!(real[2], -0.706_488_214_433_639_96);
    let ints: Vec<i64> = (0..5).map(|_| uniform_int(&mut a, 0, 9)).collect();
    assert_eq!(ints, vec![2, 0, 3, 1, 3]);
}

#[test]
fn mt19937_64_matches_libstdcxx() {
    let mut b = Mt19937_64::new(42);
    let raw: Vec<u64> = (0..3).map(|_| b.next_raw()).collect();
    assert_eq!(
        raw,
        vec![
            13_930_160_852_258_120_406,
            11_788_048_577_503_494_824,
            13_874_630_024_467_741_450
        ]
    );
    // The C++ program printed the log of the value (distribution over [log 1e-2, log 10]).
    let log_real: Vec<f64> = (0..3)
        .map(|_| uniform_real(&mut b, (1e-2_f64).ln(), (1e1_f64).ln()))
        .collect();
    let expected = [
        -3.663_831_836_245_045,
        1.634_390_785_198_198,
        -3.955_369_308_823_415_4,
    ];
    for (got, want) in log_real.iter().zip(expected) {
        assert!((got - want).abs() < 1e-12, "{got} vs {want}");
    }
    let ints: Vec<i64> = (0..5).map(|_| uniform_int(&mut b, 0, 6)).collect();
    assert_eq!(ints, vec![4, 2, 1, 2, 0]);
    let mut p: Vec<usize> = (0..12).collect();
    shuffle(&mut p, &mut b);
    assert_eq!(p, vec![3, 5, 2, 11, 0, 9, 7, 1, 10, 6, 8, 4]);
}
