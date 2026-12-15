// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Behavioural source functions from compiled expression tapes, with exact gradients.

use lohuwika_core::dual::{make_variables, Dual};
use lohuwika_core::sim::circuit::{Behaviour, BehaviourGrad, MAX_DUAL_CONTROLS};

use crate::expr::{evaluate, Tape};

/// `f(v)` of a tape on plain values.
pub(crate) fn value(tape: Tape) -> Behaviour {
    Box::new(move |v: &[f64]| evaluate(&tape, v))
}

/// Exact gradient of a tape with `controls` control values (dual numbers); `None` when there
/// are no controls or more than [`MAX_DUAL_CONTROLS`] (the circuit then uses differences).
pub(crate) fn gradient(tape: Tape, controls: usize) -> Option<BehaviourGrad> {
    match controls {
        1 => Some(dual::<1>(tape)),
        2 => Some(dual::<2>(tape)),
        3 => Some(dual::<3>(tape)),
        4 => Some(dual::<4>(tape)),
        5 => Some(dual::<5>(tape)),
        6 => Some(dual::<6>(tape)),
        7 => Some(dual::<7>(tape)),
        8 => Some(dual::<8>(tape)),
        _ => None,
    }
}

/// Gradient function for `K` controls: seeds `K` dual variables and copies the partials.
fn dual<const K: usize>(tape: Tape) -> BehaviourGrad {
    debug_assert!(K <= MAX_DUAL_CONTROLS);
    Box::new(move |x: &[f64], g: &mut [f64]| -> f64 {
        let vars: [Dual<K>; K] = make_variables::<K>(x);
        let r = evaluate(&tape, vars.as_slice());
        g[..K].copy_from_slice(&r.d);
        r.v
    })
}

/// Gradient of the linear controlled source `gain * (v[0] - v[1])`.
pub(super) fn linear_difference(gain: f64) -> BehaviourGrad {
    Box::new(move |x: &[f64], g: &mut [f64]| -> f64 {
        let vars = make_variables::<2>(x);
        let r = Dual::<2>::from(gain) * (vars[0] - vars[1]);
        g[0] = r.d[0];
        g[1] = r.d[1];
        r.v
    })
}
