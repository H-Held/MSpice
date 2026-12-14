// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Additional tests for the public API of lohuwika-core (not in the C++ suite): every public
//! builder and error path has at least one negative test asserting the error variant and
//! message, and every public function at least one positive test. See the coverage table in
//! the report of this task.
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use lohuwika_core::dual::{chain, make_variable, make_variables, Dual, Scalar};
use lohuwika_core::firmware::{InputCharacteristics, OutputCharacteristics, PinBridge};
use lohuwika_core::sim::batched_plan::BatchedPlan;
use lohuwika_core::sim::circuit::{
    BjtParams, Circuit, DiodeParams, Expression, GateDriver, LedCurve, LteMethod, Method, Settings,
    WavePoint, Waveform, TIME_CONTROL,
};
use lohuwika_core::sim::linear_exact::{ExactStepper, LinearDae};
use lohuwika_core::sim::linear_solver::{LinearBackend, LinearSolver};
use lohuwika_core::sim::sparse_plan::{pattern_from_stamped, Pattern, SparsePlan};
use lohuwika_core::version::version;
use lohuwika_core::Error;

fn dc(v: f64) -> Waveform {
    Waveform {
        high: v,
        ..Waveform::default()
    }
}

fn invalid_msg(err: &Error) -> &str {
    match err {
        Error::InvalidArgument(m) => m,
        other => panic!("expected InvalidArgument, got {other:?}"),
    }
}

// ---- version and errors ----------------------------------------------------------------------

#[test]
fn version_is_the_cpp_version_string() {
    // The version is a constant: no inputs, so no negative case exists for it.
    assert_eq!(version(), "0.1.0-dev");
}

#[test]
fn error_display_and_variants() {
    let e = Error::Solver("singular".into());
    assert_eq!(e.to_string(), "singular");
    assert_eq!(e.message(), "singular");
    // The two variants are distinct: a solver failure is not an invalid argument.
    assert_ne!(e, Error::InvalidArgument("singular".into()));
    assert_eq!(Error::InvalidArgument("bad".into()).message(), "bad");
}

// ---- dual numbers ----------------------------------------------------------------------------

/// Chain rule through `chain` and the variable constructors (positive).
#[test]
fn chain_and_variables() {
    let vars = make_variables::<2>(&[3.0, 4.0]);
    assert_eq!(vars[0].v, 3.0);
    assert_eq!(vars[1].d, [0.0, 1.0]);
    let x = make_variable::<1>(2.0, 0);
    // f(x) = sin(x)-like chain with f = 2, df = 5: derivative 5 * dx/dx = 5.
    let y = chain(&x, 2.0, 5.0);
    assert_eq!((y.v, y.d[0]), (2.0, 5.0));
}

/// Division by zero is not an error in the dual arithmetic: it gives a non-finite value and
/// must not panic (negative: the solver then reports the non-finite matrix).
#[test]
fn dual_division_by_zero_is_non_finite_without_panic() {
    let one = Dual::<1>::constant(1.0);
    let q = one / Dual::<1>::constant(0.0);
    assert!(q.v.is_infinite());
    assert!(Scalar::sqrt(Dual::<1>::constant(-1.0)).v.is_nan());
}

// ---- firmware --------------------------------------------------------------------------------

#[test]
fn pin_bridge_positive_paths() {
    let mut p = PinBridge::new();
    p.configure_output(1, OutputCharacteristics::default())
        .unwrap();
    p.add_edge(1e-3, 1, true).unwrap();
    p.finalize();
    assert!(p.logic_at(1, 2e-3));
    assert!(!p.logic_at(1, 0.5e-3));
    assert_eq!(p.next_edge(0.0), 1e-3);
    assert!(p
        .sample_input(2, 3.0, InputCharacteristics::default(), 0.0)
        .unwrap());
    assert_eq!(p.input_events().len(), 1);
    p.jitter(0.0, 0).unwrap();
    assert_eq!(p.events().len(), 1);
}

#[test]
fn pin_bridge_negative_paths() {
    let mut p = PinBridge::new();
    let bad = OutputCharacteristics {
        ohms: 0.0,
        ..OutputCharacteristics::default()
    };
    assert_eq!(
        invalid_msg(&p.configure_output(1, bad).unwrap_err()),
        "invalid output characteristics"
    );
    let neg_rise = OutputCharacteristics {
        rise_s: -1.0,
        ..OutputCharacteristics::default()
    };
    assert!(p.configure_output(1, neg_rise).is_err());
    assert_eq!(
        invalid_msg(&p.add_edge(f64::INFINITY, 1, true).unwrap_err()),
        "invalid pin edge"
    );
    assert_eq!(
        invalid_msg(&p.add_edge(0.0, -1, true).unwrap_err()),
        "invalid pin edge"
    );
    let th = InputCharacteristics {
        low_v: 3.0,
        high_v: 1.0,
    };
    assert_eq!(
        invalid_msg(&p.sample_input(1, 1.0, th, 0.0).unwrap_err()),
        "invalid Schmitt thresholds"
    );
    assert_eq!(
        invalid_msg(&p.jitter(f64::INFINITY, 1).unwrap_err()),
        "invalid jitter"
    );
    // An unknown pin is not an error: it is simply low.
    assert!(!p.logic_at(99, 1.0));
}

// ---- linear algebra --------------------------------------------------------------------------

#[test]
fn pattern_from_stamped_positive_and_negative() {
    let p = pattern_from_stamped(&[true, false, false, true], 2).unwrap();
    assert_eq!(
        p,
        Pattern {
            n: 2,
            row: vec![0, 1],
            col: vec![0, 1]
        }
    );
    let err = pattern_from_stamped(&[true; 3], 2).unwrap_err();
    assert_eq!(invalid_msg(&err), "pattern_from_stamped: size mismatch");
    let err = pattern_from_stamped(&[], 0).unwrap_err();
    assert_eq!(invalid_msg(&err), "pattern_from_stamped: size mismatch");
}

#[test]
fn sparse_plan_solve_and_counts_positive() {
    let p = Pattern {
        n: 2,
        row: vec![0, 0, 1, 1],
        col: vec![0, 1, 0, 1],
    };
    let plan = SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).unwrap();
    assert_eq!((plan.size(), plan.nnz()), (2, 4));
    assert!(plan.update_count() >= 1);
    assert_eq!(plan.slot(1, 1), Some(3));
    assert_eq!(
        plan.hash(),
        SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).unwrap().hash()
    );
}

#[test]
fn linear_solver_backends_and_prefer_flag() {
    let a = [2.0, 1.0, 1.0, 3.0];
    let stamped = [true; 4];
    for backend in [
        LinearBackend::Auto,
        LinearBackend::Dense,
        LinearBackend::Klu,
        LinearBackend::Plan,
    ] {
        let mut s = LinearSolver::new();
        s.factor(&a, 2, &stamped, backend).unwrap();
        let x = s.solve(vec![3.0, 4.0]).unwrap();
        assert!(
            (x[0] - 1.0).abs() < 1e-12 && (x[1] - 1.0).abs() < 1e-12,
            "{backend:?}"
        );
    }
    let mut s = LinearSolver::new();
    s.factor_prefer(&a, 2, &stamped, false).unwrap();
    assert!(!s.using_plan() && s.plan_builds() == 0);
}

#[test]
fn linear_solver_negative_paths() {
    let mut s = LinearSolver::new();
    let err = s.factor_prefer(&[1.0], 2, &[true], true).unwrap_err();
    assert_eq!(invalid_msg(&err), "invalid MNA matrix dimensions");
    // Solving before any factorization: the RHS size (0) does not match the unknowns.
    let err = s.solve(vec![1.0]).unwrap_err();
    assert_eq!(invalid_msg(&err), "incorrect RHS size");
    // A singular matrix with the plan backend falls back to dense LU, which reports it.
    let err = s
        .factor(&[1.0, 1.0, 1.0, 1.0], 2, &[true; 4], LinearBackend::Plan)
        .unwrap_err();
    assert!(matches!(err, Error::Solver(_)));
    assert_eq!(err.message(), "MNA singular or ill-conditioned matrix");
    assert!(!s.matches(&[1.0, 1.0, 1.0, 1.0], 2));
}

#[test]
fn batched_plan_positive_counts() {
    let p = Pattern {
        n: 2,
        row: vec![0, 0, 1, 1],
        col: vec![0, 1, 0, 1],
    };
    let plan = SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).unwrap();
    let bp = BatchedPlan::new(&plan).unwrap();
    assert_eq!((bp.size(), bp.nnz(), bp.slots()), (2, 4, plan.slots()));
    assert!(bp.division_count() >= 1 && bp.solve_mac_count() >= 1 && bp.update_count() >= 1);
}

#[test]
fn batched_plan_singular_variant_is_reported_not_fatal() {
    let p = Pattern {
        n: 2,
        row: vec![0, 0, 1, 1],
        col: vec![0, 1, 0, 1],
    };
    let plan = SparsePlan::build(&p, &[2.0, 1.0, 1.0, 3.0]).unwrap();
    let bp = BatchedPlan::new(&plan).unwrap();
    // Two variants: the first is regular, the second is all zero (every pivot vanishes).
    let mut v = vec![0.0; plan.slots() * 2];
    for (s, row) in [[2.0, 0.0], [1.0, 0.0], [1.0, 0.0], [3.0, 0.0]]
        .iter()
        .enumerate()
    {
        v[s * 2..s * 2 + 2].copy_from_slice(row);
    }
    let mut ok = [false; 2];
    assert_eq!(bp.factor(&mut v, 2, &mut ok).unwrap(), 1);
    assert_eq!(ok, [true, false]);
}

#[test]
fn exact_stepper_positive_and_accessors() {
    let dae = LinearDae {
        n: 1,
        g: vec![1.0],
        c: vec![1.0],
        b: vec![1.0],
    };
    let st = ExactStepper::new(&dae, 0.5, 4).unwrap();
    assert_eq!((st.size(), st.inputs(), st.step_size()), (1, 1, 0.5));
    assert_eq!(st.transition().len(), 1);
    let mut x = [0.0];
    st.step(&mut x, &[1.0], &[1.0]);
    // Steady state of x' = -x + 1 is 1; one step moves towards it.
    assert!(x[0] > 0.0 && x[0] < 1.0);
}

#[test]
fn exact_stepper_negative_paths() {
    let dae = LinearDae {
        n: 1,
        g: vec![1.0],
        c: vec![1.0],
        b: vec![0.0],
    };
    assert_eq!(
        invalid_msg(&ExactStepper::new(&dae, -1.0, 4).unwrap_err()),
        "ExactStepper: h must be positive"
    );
    // A singular sub-step matrix (G = C = 0 gives A = 0) is reported by the solver.
    let singular = LinearDae {
        n: 1,
        g: vec![0.0],
        c: vec![0.0],
        b: vec![0.0],
    };
    let err = ExactStepper::new(&singular, 1e-3, 0).unwrap_err();
    assert!(matches!(err, Error::Solver(_)), "{err:?}");
}

// ---- circuit builders: negative paths --------------------------------------------------------

#[test]
fn passive_element_negative_paths() {
    let mut c = Circuit::new();
    assert_eq!(
        invalid_msg(&c.resistor("a", "0", 0.0).unwrap_err()),
        "resistor must be positive finite"
    );
    assert_eq!(
        invalid_msg(&c.resistor("a", "0", f64::NAN).unwrap_err()),
        "resistor must be positive finite"
    );
    assert_eq!(
        invalid_msg(&c.capacitor("a", "0", -1e-9).unwrap_err()),
        "capacitor must be positive finite"
    );
    assert_eq!(
        invalid_msg(&c.inductor("a", "0", f64::INFINITY, "").unwrap_err()),
        "inductor must be positive finite"
    );
    assert_eq!(
        invalid_msg(&c.current("a", "0", f64::NAN).unwrap_err()),
        "current must be finite"
    );
    // Nothing was added by the failed calls.
    assert!(c.describe_json().contains("\"parts\":[]"));
}

#[test]
fn passive_element_positive_paths() {
    let mut c = Circuit::new();
    c.resistor("a", "0", 1.0).unwrap();
    c.capacitor("a", "0", 1e-9).unwrap();
    c.inductor("a", "b", 1e-3, "").unwrap();
    c.current("0", "a", 1e-3).unwrap();
    c.current_wave(
        "0",
        "b",
        Waveform {
            trace: vec![WavePoint {
                time: 0.0,
                volts: 0.0,
            }],
            ..Waveform::default()
        },
    )
    .unwrap();
    let json = c.describe_json();
    assert!(
        json.contains("\"type\":\"R\"")
            && json.contains("\"type\":\"C\"")
            && json.contains("\"type\":\"L\"")
    );
    assert!(json.contains("\"type\":\"I\""));
}

#[test]
fn waveform_validation_negative_paths() {
    let cases: Vec<(Waveform, &str)> = vec![
        (
            Waveform {
                trace: vec![
                    WavePoint {
                        time: 1.0,
                        volts: 0.0,
                    },
                    WavePoint {
                        time: 0.5,
                        volts: 0.0,
                    },
                ],
                ..Waveform::default()
            },
            "trace points must be finite with non-decreasing nonnegative times",
        ),
        (
            Waveform {
                trace: vec![WavePoint {
                    time: f64::NAN,
                    volts: 0.0,
                }],
                ..Waveform::default()
            },
            "trace points must be finite with non-decreasing nonnegative times",
        ),
        (
            Waveform {
                pulse: true,
                trace: vec![WavePoint {
                    time: 0.0,
                    volts: 0.0,
                }],
                period: 1.0,
                ..Waveform::default()
            },
            "pulse and trace are mutually exclusive",
        ),
        (
            Waveform {
                pulse: true,
                period: 0.0,
                ..Waveform::default()
            },
            "invalid pulse timing",
        ),
        (
            Waveform {
                pulse: true,
                period: 1.0,
                rise: 0.6,
                on: 0.6,
                ..Waveform::default()
            },
            "invalid pulse timing",
        ),
        (
            Waveform {
                cycles: -1,
                pulse: true,
                period: 1.0,
                ..Waveform::default()
            },
            "pulse count needs a pulse and must not be negative",
        ),
        (
            Waveform {
                sine: true,
                freq: -1.0,
                ..Waveform::default()
            },
            "invalid sine parameters",
        ),
        (
            Waveform {
                sine: true,
                trace: vec![WavePoint {
                    time: 0.0,
                    volts: 0.0,
                }],
                ..Waveform::default()
            },
            "sine excludes pulse and trace",
        ),
    ];
    for (w, message) in cases {
        assert_eq!(invalid_msg(&w.validate().unwrap_err()), message);
        let mut c = Circuit::new();
        assert_eq!(
            invalid_msg(&c.voltage("a", "0", w, "").unwrap_err()),
            message
        );
    }
}

#[test]
fn waveform_positive_paths() {
    let w = Waveform {
        pulse: true,
        period: 2.0,
        rise: 0.1,
        on: 0.5,
        fall: 0.1,
        high: 1.0,
        ..Waveform::default()
    };
    assert!(w.validate().is_ok());
    assert_eq!(w.at(0.05), 0.5); // mid rise
    assert_eq!(w.at(0.3), 1.0); // on
    assert_eq!(w.at(1.5), 0.0); // off
    assert!(dc(2.0).validate().is_ok());
    assert_eq!(dc(2.0).at(5.0), 2.0);
    let sine = Waveform {
        sine: true,
        high: 1.0,
        freq: 1.0,
        ..Waveform::default()
    };
    assert!(sine.validate().is_ok());
    assert!((sine.at(0.25) - 1.0).abs() < 1e-12);
}

#[test]
fn diode_and_transistor_negative_paths() {
    let mut c = Circuit::new();
    assert_eq!(
        invalid_msg(&c.diode("a", "0", 0.0, 0.02585).unwrap_err()),
        "invalid diode parameters"
    );
    let m = DiodeParams {
        nbv: 0.0,
        bv: 5.0,
        ..DiodeParams::default()
    };
    assert_eq!(
        invalid_msg(&c.diode_model("a", "0", &m).unwrap_err()),
        "invalid diode breakdown parameters"
    );
    assert_eq!(
        invalid_msg(&c.nmos("d", "g", "s", 0.0, 1.0, 0.0).unwrap_err()),
        "invalid NMOS parameters"
    );
    assert_eq!(
        invalid_msg(&c.nmos("d", "g", "s", 1.0, 1.0, -0.1).unwrap_err()),
        "invalid NMOS parameters"
    );
    assert_eq!(
        invalid_msg(&c.npn("c", "b", "e", 1e-15, 0.0, 1.0, 0.02585).unwrap_err()),
        "invalid NPN parameters"
    );
    assert_eq!(
        invalid_msg(&c.pnp("c", "b", "e", 1e-15, 100.0, 1.0, 0.0).unwrap_err()),
        "invalid PNP parameters"
    );
    let bad_cje = BjtParams {
        cje: -1.0,
        ..BjtParams::default()
    };
    assert_eq!(
        invalid_msg(&c.pnp_model("c", "b", "e", &bad_cje).unwrap_err()),
        "invalid PNP charge parameters"
    );
}

#[test]
fn diode_and_transistor_positive_paths() {
    let mut c = Circuit::new();
    c.diode("a", "0", 1e-14, 0.02585).unwrap();
    c.nmos("d", "g", "s", 0.1, 1.0, 0.01).unwrap();
    c.pmos("d", "g", "s", 0.1, -1.0, 0.0).unwrap();
    c.npn("c", "b", "e", 1e-15, 100.0, 1.0, 0.02585).unwrap();
    c.pnp("c", "b", "e", 1e-15, 100.0, 1.0, 0.02585).unwrap();
    c.npn_model("c", "b", "e", &BjtParams::default()).unwrap();
    c.pnp_model(
        "c",
        "b",
        "e",
        &BjtParams {
            cje: 1e-12,
            ..BjtParams::default()
        },
    )
    .unwrap();
    c.diode_model(
        "a",
        "0",
        &DiodeParams {
            cjo: 1e-12,
            ..DiodeParams::default()
        },
    )
    .unwrap();
    assert!(c.describe_json().contains("\"type\":\"NPN\""));
    assert!(c.describe_json().contains("\"type\":\"PMOS\""));
}

#[test]
fn switch_gate_driver_and_led_negative_paths() {
    let mut c = Circuit::new();
    let out_is_vdd = GateDriver::default();
    assert_eq!(
        invalid_msg(
            &c.gate_driver("in", "vdd", "vdd", "0", &out_is_vdd)
                .unwrap_err()
        ),
        "gate driver output must be a separate net"
    );
    assert_eq!(
        invalid_msg(
            &c.gate_driver("in", "in", "vdd", "0", &out_is_vdd)
                .unwrap_err()
        ),
        "gate driver output must be a separate net"
    );
    let bad_delay = GateDriver {
        delay_on: -1.0,
        ..GateDriver::default()
    };
    assert_eq!(
        invalid_msg(
            &c.gate_driver("in", "out", "vdd", "0", &bad_delay)
                .unwrap_err()
        ),
        "invalid gate driver parameters"
    );
    let bad_curve = LedCurve {
        s: 0.0,
        ..LedCurve::default()
    };
    assert_eq!(
        invalid_msg(&c.led_strand("a", "0", &bad_curve, "").unwrap_err()),
        "invalid LED curve parameters"
    );
    assert_eq!(
        invalid_msg(
            &c.voltage_switch("a", "0", "c", "0", 1.0, 1.0, 1.0, -0.1, false)
                .unwrap_err()
        ),
        "invalid switch parameters"
    );
}

#[test]
fn current_and_probe_positive_paths() {
    let mut c = Circuit::new();
    c.resistor("a", "0", 1.0).unwrap();
    let meter = c.ammeter("a", "b").unwrap();
    assert!(meter.starts_with("#I"));
    c.probe_current(&meter, "im").unwrap();
    assert!(c.describe_json().contains("\"probe\":\"im\""));
}

#[test]
fn breakpoint_positive_paths() {
    let mut c = Circuit::new();
    c.breakpoint(0.0).unwrap(); // ignored, not an error
    c.breakpoint(2e-3).unwrap();
    c.breakpoint(1e-3).unwrap();
    c.breakpoint(1e-3).unwrap(); // duplicate kept once
                                 // Breakpoints are only used by the solver, so a purely resistive run succeeds.

    let mut d = Circuit::new();
    d.voltage("a", "0", dc(1.0), "").unwrap();
    d.resistor("a", "0", 1.0).unwrap();
    d.breakpoint(1e-3).unwrap();
    let res = d
        .run(&Settings {
            stop: 2e-3,
            max_step: 1e-3,
            ..Settings::default()
        })
        .unwrap();
    assert!(res.samples.iter().any(|s| (s.time - 1e-3).abs() < 1e-12));
}

// ---- behavioural sources ---------------------------------------------------------------------

#[derive(Clone)]
struct Square;
impl Expression for Square {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        v[0] * v[0] * 1e-3
    }
}

#[derive(Clone)]
struct Times2;
impl Expression for Times2 {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        v[0] * 2.0
    }
}

#[derive(Clone)]
struct Sum9;
impl Expression for Sum9 {
    fn eval<S: Scalar>(&self, v: &[S]) -> S {
        v.iter().fold(S::from(0.0), |acc, &x| acc + x)
    }
}

#[test]
fn behavioural_expression_positive_paths() {
    // Voltage source: v(out) = 2 * v(in) = 3 V.
    let mut c = Circuit::new();
    c.voltage("in", "0", dc(1.5), "").unwrap();
    c.behavioural_voltage_expr("out", "0", &["in"], Times2)
        .unwrap();
    c.resistor("out", "0", 1000.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 1e-6,
            max_step: 1e-7,
            ..Settings::default()
        })
        .unwrap();
    let out = r.nodes.iter().position(|n| n == "out").unwrap();
    assert!((r.samples.last().unwrap().volts[out] - 3.0).abs() < 1e-9);

    // Current source: i = in^2 * 1e-3 into x across 1 kOhm, so v(x) = 1 V.
    let mut d = Circuit::new();
    d.voltage("in", "0", dc(1.0), "").unwrap();
    d.behavioural_current_expr("0", "x", &["in"], Square, "")
        .unwrap();
    d.resistor("x", "0", 1000.0).unwrap();
    let rd = d
        .run(&Settings {
            stop: 1e-6,
            max_step: 1e-7,
            ..Settings::default()
        })
        .unwrap();
    let x = rd.nodes.iter().position(|n| n == "x").unwrap();
    assert!((rd.samples.last().unwrap().volts[x] - 1.0).abs() < 1e-9);
    assert_eq!(d.behavioural_sources().len(), 1);
    assert!(
        d.behavioural_sources()[0].has_gradient,
        "one control gets the exact gradient"
    );
}

#[test]
fn behavioural_expression_with_too_many_controls_has_no_gradient() {
    let mut c = Circuit::new();
    let names: Vec<String> = (0..9).map(|i| format!("n{i}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    c.behavioural_current_expr("0", "x", &refs, Sum9, "")
        .unwrap();
    let info = c.behavioural_sources();
    assert_eq!(info.len(), 1);
    assert_eq!(info[0].controls, 9);
    assert!(
        !info[0].has_gradient,
        "more than 8 controls use finite differences"
    );
}

#[test]
fn behavioural_negative_paths() {
    let mut c = Circuit::new();
    let f = || -> lohuwika_core::sim::circuit::Behaviour { Box::new(|v: &[f64]| v[0]) };
    assert_eq!(
        invalid_msg(&c.behavioural_current("a", "0", &[], f(), "").unwrap_err()),
        "behavioural current needs a function and control nets"
    );
    assert_eq!(
        invalid_msg(&c.behavioural_voltage("a", "0", &[], f(), None).unwrap_err()),
        "behavioural voltage needs a function and control nets"
    );
    assert_eq!(
        invalid_msg(
            &c.behavioural_voltage("0", "GND", &["a"], f(), None)
                .unwrap_err()
        ),
        "behavioural voltage needs two different nets"
    );
    assert_eq!(
        invalid_msg(
            &c.behavioural_voltage("a", "a", &["a"], f(), None)
                .unwrap_err()
        ),
        "behavioural voltage needs two different nets"
    );
    assert!(c.behavioural_current("a", "0", &["#I5"], f(), "").is_err());
    assert!(c.behavioural_current("a", "0", &["#Iz"], f(), "").is_err());
    assert!(
        c.behavioural_sources().is_empty(),
        "failed builders add nothing"
    );
    // The time control is a valid control name.
    c.behavioural_current("a", "0", &[TIME_CONTROL], f(), "")
        .unwrap();
}

#[test]
fn behavioural_voltage_with_exact_gradient_positive() {
    // v(out) = 2 * v(in) with an analytic gradient of 2.
    let mut c = Circuit::new();
    c.voltage("in", "0", dc(0.5), "").unwrap();
    c.behavioural_voltage(
        "out",
        "0",
        &["in"],
        Box::new(|v: &[f64]| 2.0 * v[0]),
        Some(Box::new(|v: &[f64], g: &mut [f64]| {
            g[0] = 2.0;
            2.0 * v[0]
        })),
    )
    .unwrap();
    c.resistor("out", "0", 1000.0).unwrap();
    let r = c
        .run(&Settings {
            stop: 1e-6,
            max_step: 1e-7,
            ..Settings::default()
        })
        .unwrap();
    let out = r.nodes.iter().position(|n| n == "out").unwrap();
    assert!((r.samples.last().unwrap().volts[out] - 1.0).abs() < 1e-9);
}

// ---- transient run: negative paths -----------------------------------------------------------

#[test]
fn two_voltage_sources_on_one_pair_are_singular() {
    let mut c = Circuit::new();
    c.voltage("a", "0", dc(5.0), "").unwrap();
    c.voltage("a", "0", dc(3.0), "").unwrap();
    let err = c
        .run(&Settings {
            stop: 1e-6,
            max_step: 1e-7,
            ..Settings::default()
        })
        .unwrap_err();
    assert!(matches!(err, Error::Solver(_)), "{err:?}");
    assert_eq!(err.message(), "MNA singular or ill-conditioned matrix");
}

#[test]
fn nan_source_is_rejected_by_the_solver() {
    // A NaN source value passes the builder (no range check on DC values) and is rejected
    // when the solution is computed.
    let mut c = Circuit::new();
    c.voltage("a", "0", dc(f64::NAN), "").unwrap();
    c.resistor("a", "0", 1.0).unwrap();
    let err = c
        .run(&Settings {
            stop: 1e-6,
            max_step: 1e-7,
            ..Settings::default()
        })
        .unwrap_err();
    assert!(matches!(err, Error::Solver(_)), "{err:?}");
    assert_eq!(err.message(), "non-finite MNA result");
}

#[test]
fn newton_failure_is_reported_at_the_minimum_step() {
    // A diode from 5 V with a Newton budget of 2 iterations cannot converge in one step.
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(5.0), "").unwrap();
    c.resistor("P", "Q", 1000.0).unwrap();
    c.diode("Q", "0", 1e-12, 0.02585).unwrap();
    let s = Settings {
        stop: 1e-6,
        max_step: 1e-6,
        newton_max: 2,
        ..Settings::default()
    };
    let err = c.run(&s).unwrap_err();
    assert!(matches!(err, Error::Solver(_)));
    assert!(
        err.message().starts_with("Newton iteration failed"),
        "{}",
        err.message()
    );
}

#[test]
fn default_settings_and_enums_are_usable() {
    let s = Settings::default();
    assert_eq!(
        (s.method, s.lte_method),
        (Method::Trapezoid, LteMethod::StepDoubling)
    );
    assert!(s.prefer_sparse && !s.adaptive);
    assert!(DiodeParams::default().is > 0.0);
    assert_eq!(BjtParams::default().bf, 100.0);
    assert_eq!(GateDriver::default().r_high, 7.0);
    assert_eq!(LedCurve::default().p, 1.0);
    let _ = Circuit::default();
    let _ = InputCharacteristics::default();
    let _ = LinearBackend::default();
}

#[test]
fn led_curve_below_threshold_is_negligible() {
    let curve = LedCurve {
        k: 200.0,
        u0: 15.0,
        s: 0.25,
        p: 1.1,
        ..LedCurve::default()
    };
    assert!(curve.amps(0.0) < 1e-12, "off below the threshold");
    assert!(curve.amps(20.0) > 1e-3, "on well above the threshold");
    assert!(curve.siemens(20.0) > 0.0);
}

#[test]
fn describe_export_without_scope_has_no_instance() {
    let mut c = Circuit::new();
    c.resistor("a", "0", 1.0).unwrap();
    let json = c.describe_json();
    assert!(json.contains("\"instance\":null,\"model\":null"));
    assert!(json.starts_with("{\"nets\":[\"0\",\"a\"]"));
}

#[test]
fn node_names_register_on_first_use() {
    let mut c = Circuit::new();
    assert_eq!(c.node("GND"), 0);
    let a = c.node("a");
    assert_eq!(c.node("a"), a, "same name, same node");
    assert_ne!(c.node("b"), a);
}

#[test]
fn waveform_queries_past_the_end_are_defined() {
    // Negative queries: beyond the last trace vertex there is no further event, and the
    // value holds the last level; a sine has no event after its delay.
    let w = Waveform {
        trace: vec![
            WavePoint {
                time: 0.0,
                volts: 0.0,
            },
            WavePoint {
                time: 1.0,
                volts: 2.0,
            },
        ],
        ..Waveform::default()
    };
    assert!(w.next_event(1.0).is_infinite());
    assert_eq!(w.at(5.0), 2.0);
    assert_eq!(w.at(-1.0), 0.0);
    let sine = Waveform {
        sine: true,
        high: 1.0,
        freq: 1.0,
        delay: 0.5,
        ..Waveform::default()
    };
    assert!(sine.next_event(1.0).is_infinite());
    assert_eq!(sine.next_event(0.0), 0.5);
}
