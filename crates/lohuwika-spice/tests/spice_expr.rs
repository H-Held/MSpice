// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of engine/tests/spice_expr_test.cpp: expression parser, folding, tape, Dual<N> and
//! extended-precision evaluation, breakpoints and common subexpressions.
//!
//! Checks, tolerances and random sequences are those of the C++ test (`mt19937(7)` and
//! libstdc++ uniform distributions, see `support`).

mod support;

use std::collections::HashMap;

use lohuwika_core::dual::{make_variables, Dual, Scalar};
use lohuwika_core::ext::DoubleDouble;
use lohuwika_spice::expr::{
    compile, evaluate, parse_expression, parse_spice_number, resolve, to_string, CompileOptions,
    ControlKind, ExprError, OpCode, Resolver, Tape,
};
use support::{uniform_real, Mt19937};

/// Collects failed checks; the test asserts that none failed.
#[derive(Default)]
struct Report {
    checks: usize,
    fails: Vec<String>,
}

impl Report {
    fn fail(&mut self, msg: String) {
        self.fails.push(msg);
    }
    /// `|a-b| <= tol*max(1,|b|)`, as the C++ `near`.
    fn near(&mut self, what: &str, a: f64, b: f64, tol: f64) {
        self.checks += 1;
        let d = (a - b).abs();
        if !matches!(
            d.partial_cmp(&(tol * b.abs().max(1.0))),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ) {
            self.fail(format!("{what}: {a} != {b}"));
        }
    }
    fn check(&mut self, ok: bool, msg: &str) {
        self.checks += 1;
        if !ok {
            self.fail(msg.to_owned());
        }
    }
    fn finish(self, mode: &str) {
        println!(
            "{mode}: {} checks, {} failures",
            self.checks,
            self.fails.len()
        );
        for f in &self.fails {
            println!("FAIL {f}");
        }
        assert!(
            self.fails.is_empty(),
            "{mode}: {} failures",
            self.fails.len()
        );
    }
}

fn compile_text(text: &str, opt: &CompileOptions) -> Tape {
    let e = parse_expression(text).expect("expression parses");
    let r = resolve(&e, &Resolver::default()).expect("expression resolves");
    compile(&r, opt).expect("expression compiles")
}

/// Compile `text` with constants only and return its value.
fn value_of(text: &str, opt: &CompileOptions) -> f64 {
    let t = compile_text(text, opt);
    evaluate::<f64>(&t, &[])
}

/// Evaluate `text` with v(a) = a, v(z) = 0, v(p) = 3 (as in the reference netlist).
fn value_at(text: &str, a: f64, opt: &CompileOptions) -> f64 {
    let t = compile_text(text, opt);
    let v: Vec<f64> = t
        .controls
        .iter()
        .map(|c| match c.name.as_str() {
            "a" => a,
            "p" => 3.0,
            _ => 0.0,
        })
        .collect();
    evaluate(&t, &v[..])
}

/// True when parsing and resolving `text` fails with a message containing `part`.
fn throws(text: &str, part: &str) -> bool {
    let r = Resolver {
        param: Some(Box::new(|n: &str| (n == "known").then_some(1.0))),
        ..Default::default()
    };
    match parse_expression(text).and_then(|e| resolve(&e, &r)) {
        Err(e) => e.message().contains(part),
        Ok(_) => false,
    }
}

#[test]
fn parse() {
    let mut r = Report::default();
    let num = |s: &str| parse_spice_number(s).expect("is a number");
    r.near("suffix n", num("2n"), 2e-9, 1e-12);
    r.near("suffix meg", num("1meg"), 1e6, 1e-12);
    r.near("suffix m", num("5m"), 5e-3, 1e-12);
    r.near("suffix mil", num("1mil"), 25.4e-6, 1e-12);
    r.near("unit F", num("10uF"), 10e-6, 1e-12);
    r.near("exp", num("1.5e-3"), 1.5e-3, 1e-12);
    r.near("dot", num(".5"), 0.5, 1e-12);
    r.near("neg", num("-2k"), -2000.0, 1e-12);
    r.check(
        parse_spice_number("abc").is_none()
            && parse_spice_number("1k2").is_none()
            && parse_spice_number("").is_none(),
        "parse_spice_number accepts non-numbers",
    );
    let v = |s: &str| value_of(s, &CompileOptions::default());
    r.near("prec mul", v("1+2*3"), 7.0, 1e-12);
    r.near("prec unary pow", v("-2**2"), -4.0, 1e-12);
    r.near("pow left assoc", v("2**3**2"), 64.0, 1e-12);
    r.near("caret", v("2^3"), 8.0, 1e-12);
    r.near("pow neg exp", v("2**-1"), 0.5, 1e-12);
    r.near("braces", v("{1/5m}"), 200.0, 1e-12);
    r.near("quotes", v("'2*(3+4)'"), 14.0, 1e-12);
    r.near("ternary nested", v("0 ? 1 : 0 ? 2 : 3"), 3.0, 1e-12);
    r.near("cmp chain", v("1 < 2 == 1"), 1.0, 1e-12);
    r.near("and or", v("0 || 1 && 0"), 0.0, 1e-12);
    r.near("not", v("!0 + !5"), 1.0, 1e-12);
    r.near("pi", v("2*pi"), 2.0 * std::f64::consts::PI, 1e-12);
    r.near("temper", v("temper"), 27.0, 1e-12);
    {
        let res = Resolver {
            param: Some(Box::new(|n: &str| (n == "fsw").then_some(400e3))),
            ..Default::default()
        };
        let e = resolve(&parse_expression("{1/fsw-2n}").expect("parses"), &res).expect("resolves");
        let val = lohuwika_spice::expr::evaluate_constant(&e).expect("constant");
        r.near("param suffix", val, 1.0 / 400e3 - 2e-9, 1e-12);
    }
    // v() takes raw node names: pi is a node here, 0 is ground.
    {
        let e = parse_expression("v(pi,n)*v(0)").expect("parses");
        r.check(
            to_string(&e) == "(v(pi,n) * v(0))",
            &format!("to_string probe: {}", to_string(&e)),
        );
    }
    r.check(
        throws("foo(1)", "unknown function 'foo'"),
        "unknown function not reported",
    );
    r.check(throws("min(1)", "expects 2"), "arity not checked");
    r.check(
        throws("unknownparam*2", "unknown name 'unknownparam'"),
        "unknown name not reported",
    );
    r.check(
        throws("1 +", "operand expected"),
        "syntax error not reported",
    );
    r.check(throws("(1+2", "expected ')'"), "missing paren not reported");
    r.check(
        throws("1 # 2", "unknown character"),
        "bad char not reported",
    );
    {
        let res = Resolver {
            constant_only: true,
            ..Default::default()
        };
        r.checks += 1;
        let e = parse_expression("v(a)+1").expect("parses");
        let res_r: Result<_, ExprError> = resolve(&e, &res);
        if res_r.is_ok() {
            r.fail("v() accepted in parameter expression".to_owned());
        }
    }
    r.finish("parse");
}

#[test]
#[allow(clippy::approx_constant)] // ngspice prints 7 digits; the reference values are kept as printed
fn semantics() {
    // Values measured with ngspice-46 (v(a)=-2, v(z)=0, v(p)=3). NaN: default ngspice
    // aborted the operating point (NaN derivative), so there is no reference value.
    let psa = CompileOptions { psa: true };
    let none = CompileOptions::default();
    let nan = f64::NAN;
    let refs: &[(&str, f64, f64)] = &[
        ("pow(v(a),2)", 4.0, 4.0),
        ("pow(v(a),0.5)", nan, 1.414214),
        ("pwr(v(a),0.5)", nan, 1.414214),
        ("v(a)**3", 8.0, 8.0),
        ("v(a)**0.5", nan, 1.414214),
        ("v(a)^3", 8.0, 8.0),
        ("pwr(v(a),3)", -8.0, 8.0),
        ("pwr(v(a),2)", -4.0, 4.0),
        ("u(v(a))", 0.0, 0.0),
        ("u(v(z))", 0.5, 0.5),
        ("u(v(p))", 1.0, 1.0),
        ("v(a)>-3 ? 7 : 9", 7.0, 7.0),
        ("v(z) ? 7 : 9", 9.0, 9.0),
        ("v(a) ? 7 : 9", 7.0, 7.0),
        ("-v(p)**2", -9.0, -9.0),
        ("pow(v(p),v(a))", 0.1111111, 0.1111111),
        ("v(p)**v(a)", 0.1111111, 0.1111111),
        ("2**3**2", 64.0, 64.0),
        ("uramp(v(a))", 0.0, 0.0),
        ("sgn(v(a))", -1.0, -1.0),
        ("v(a)<0 && v(p)>2 || 0", 1.0, 1.0),
        ("!v(z)", 1.0, 1.0),
        ("pow(v(z),0.5)", nan, 0.0),
    ];
    let mut r = Report::default();
    for &(expr, ngspice, ngspice_psa) in refs {
        let ours = value_at(expr, -2.0, &none);
        let ours_psa = value_at(expr, -2.0, &psa);
        if !ngspice.is_nan() {
            r.near(&format!("ngspice {expr}"), ours, ngspice, 1e-6);
        }
        r.near(&format!("ngspice psa {expr}"), ours_psa, ngspice_psa, 1e-6);
    }
    // pwr with a negative constant base is not folded, so psa still applies.
    r.near(
        "pwr const default",
        value_of("pwr(-2,3)", &none),
        -8.0,
        1e-12,
    );
    r.near("pwr const psa", value_of("pwr(-2,3)", &psa), 8.0, 1e-12);
    r.near("limit clamp", value_of("limit(3,0,2)", &none), 2.0, 1e-12);
    r.finish("semantics");
}

/// Deterministic parameter value for a name (0.5 .. 2.0), as in the C++ test.
fn param_value(name: &str) -> f64 {
    let mut h: u32 = 2_166_136_261;
    for b in name.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    0.5 + f64::from(h % 1000) / 666.0
}

/// Value and gradient of the tape at `x` with exact Dual<N> gradients. `None` when N is
/// outside 1..=8.
fn dual_eval(t: &Tape, x: &[f64]) -> Option<(f64, Vec<f64>)> {
    fn run<const N: usize>(t: &Tape, x: &[f64]) -> (f64, Vec<f64>) {
        let v: [Dual<N>; N] = make_variables::<N>(x);
        let r: Dual<N> = evaluate(t, &v[..]);
        (r.v, r.d.to_vec())
    }
    Some(match x.len() {
        1 => run::<1>(t, x),
        2 => run::<2>(t, x),
        3 => run::<3>(t, x),
        4 => run::<4>(t, x),
        5 => run::<5>(t, x),
        6 => run::<6>(t, x),
        7 => run::<7>(t, x),
        8 => run::<8>(t, x),
        _ => return None,
    })
}

/// Extended-precision evaluation at `x` with component `k` shifted by `h`.
fn eval_dd(t: &Tape, x: &[DoubleDouble], k: Option<usize>, h: DoubleDouble) -> DoubleDouble {
    let mut v = x.to_vec();
    if let Some(k) = k {
        v[k] = v[k] + h;
    }
    evaluate(t, &v[..])
}

#[test]
fn expressions() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/spice/expressions.txt"
    );
    let text = std::fs::read_to_string(path).expect("expressions.txt is readable");
    let mut r = Report::default();
    let mut rng = Mt19937::new(7);
    let (mut exprs, mut points, mut grads, mut nonsmooth, mut maxctl) = (0, 0, 0, 0, 0);
    for raw in text.lines() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        exprs += 1;
        let res = Resolver {
            param: Some(Box::new(|n: &str| match n {
                "time" | "pi" | "temper" => None,
                _ => Some(param_value(n)),
            })),
            ..Default::default()
        };
        let t = match parse_expression(line)
            .and_then(|e| resolve(&e, &res))
            .and_then(|e| compile(&e, &CompileOptions::default()))
        {
            Ok(t) => t,
            Err(e) => {
                r.fail(format!("parse/compile '{line}': {e}"));
                continue;
            }
        };
        let n = t.controls.len();
        maxctl = maxctl.max(n);
        let mut valid = 0;
        for _trial in 0..60 {
            if valid >= 12 {
                break;
            }
            let x: Vec<f64> = t
                .controls
                .iter()
                .map(|c| match c.kind {
                    ControlKind::Time => uniform_real(&mut rng, 0.0, 10e-3),
                    ControlKind::Current => uniform_real(&mut rng, -2.0, 2.0),
                    ControlKind::Node => uniform_real(&mut rng, -1.0, 26.0),
                })
                .collect();
            let vd = evaluate(&t, &x[..]);
            let xl: Vec<DoubleDouble> = x.iter().map(|&v| DoubleDouble::from(v)).collect();
            let vl = eval_dd(&t, &xl, None, DoubleDouble::from(0.0));
            if !vd.is_finite() || !vl.to_f64().is_finite() {
                continue;
            }
            valid += 1;
            points += 1;
            r.near(&format!("value '{line}'"), vd, vl.to_f64(), 1e-12);
            if n == 0 {
                continue;
            }
            let Some((dv, g)) = dual_eval(&t, &x) else {
                continue;
            };
            r.near(&format!("dual value '{line}'"), dv, vd, 1e-14);
            for k in 0..n {
                let h = DoubleDouble::from(1e-7) * DoubleDouble::from(1.0).max(xl[k].abs());
                let fd = (eval_dd(&t, &xl, Some(k), h) - eval_dd(&t, &xl, Some(k), -h))
                    / (DoubleDouble::from(2.0) * h);
                let h8 = h / 8.0;
                let fd2 = (eval_dd(&t, &xl, Some(k), h8) - eval_dd(&t, &xl, Some(k), -h8))
                    / (DoubleDouble::from(2.0) * h8);
                // Branch switch or kink inside +-h: finite differences are meaningless.
                let scale = DoubleDouble::from(1.0).max(fd.abs()).to_f64();
                let diff = (fd - fd2).abs().to_f64();
                if diff > 1e-6 * scale || !fd.to_f64().is_finite() {
                    nonsmooth += 1;
                    continue;
                }
                grads += 1;
                let name = t.control_names()[k].clone();
                r.near(&format!("grad '{line}' d/{name}"), g[k], fd.to_f64(), 1e-6);
            }
        }
        if valid == 0 && n > 0 {
            r.fail(format!("no finite sample for '{line}'"));
        }
    }
    println!(
        "expressions: {exprs} expressions, {points} points, {grads} gradients checked, \
         {nonsmooth} skipped at kinks, at most {maxctl} controls"
    );
    r.check(
        exprs >= 60,
        &format!("expected at least 60 expressions in {path}"),
    );
    r.finish("expressions");
}

#[test]
fn breakpoints() {
    let bps = |text: &str| {
        let e = parse_expression(text).expect("parses");
        compile(
            &resolve(&e, &Resolver::default()).expect("resolves"),
            &CompileOptions::default(),
        )
        .expect("compiles")
        .breakpoints
    };
    let mut r = Report::default();
    let b1 =
        bps("(0.5 + 1.0*u(time-4m) + 1.5*u(time-6m) - 1.5*u(time-7m))*min(1, max(0, v(vo)/5))");
    r.check(
        b1.len() == 3
            && (b1[0] - 4e-3).abs() <= 1e-15
            && (b1[1] - 6e-3).abs() <= 1e-15
            && (b1[2] - 7e-3).abs() <= 1e-15,
        "u(time-c) breakpoints",
    );
    let b2 = bps("time > 2m ? 1 : 0");
    let b3 = bps("5u < time ? v(a) : 0");
    let b4 = bps("u(2*time - 1m) + uramp(time/2 - 1u)");
    let b5 = bps("v(a) > 1 ? 1 : 0"); // voltage threshold: none
    let b6 = bps("min(0.8, 0.8*time*1000*v(fswk))"); // time, but no step: none
    r.check(
        b2 == vec![2e-3]
            && b3 == vec![5e-6]
            && b4.len() == 2
            && (b4[0] - 2e-6).abs() <= 1e-18
            && (b4[1] - 0.5e-3).abs() <= 1e-18
            && b5.is_empty()
            && b6.is_empty(),
        "breakpoint detection",
    );
    let t = compile_text("u(time-4m)*v(a)", &CompileOptions::default());
    r.check(
        t.control_names() == vec!["#T".to_owned(), "a".to_owned()],
        "control names with time",
    );
    r.finish("breakpoints");
}

#[test]
fn cse() {
    let text = "0.5*(v(a)+sqrt((v(a)-v(b))**2+1e-4)) + 0.5*(v(a)+sqrt((v(a)-v(b))**2+1e-4))";
    let t = compile_text(text, &CompileOptions::default());
    let mut r = Report::default();
    r.check(t.registers >= 1, "no register for repeated subexpression");
    let loads = t.code.iter().filter(|i| i.op == OpCode::Load).count();
    r.check(loads >= 1, "no Load emitted");
    let x = [1.3, 0.4];
    let expect = 2.0 * 0.5 * (1.3 + (0.81f64 + 1e-4).sqrt());
    r.near("cse value", evaluate(&t, &x[..]), expect, 1e-12);
    println!(
        "cse: {} instructions, {} registers, stack depth {}",
        t.code.len(),
        t.registers,
        t.max_stack
    );
    r.finish("cse");
}

/// Value and gradient of the tape through Dual<2>, as the engine's behavioural sources
/// use it. The C++ `circuit` mode additionally wraps the lambda in `sim::differentiate`,
/// which is not in lohuwika-core yet.
#[test]
fn circuit_gradient() {
    let t = compile_text("min(max(v(a)*2, 0), v(b))", &CompileOptions::default());
    let x = [1.0, 5.0];
    let (val, grad) = dual_eval(&t, &x).expect("two controls");
    let mut r = Report::default();
    r.near("differentiate value", val, 2.0, 1e-12);
    r.near("differentiate grad0", grad[0], 2.0, 1e-12);
    r.near("differentiate grad1", grad[1], 0.0, 1e-12);
    r.finish("circuit");
}

/// Values of the three expressions of the C++ `bench` mode (timing is not checked here).
#[test]
fn bench_values() {
    let tape_of = |text: &str| {
        let res = Resolver {
            param: Some(Box::new(|n: &str| {
                let p: HashMap<&str, f64> = HashMap::from([
                    ("rdo", 0.5),
                    ("wz", 1e-6),
                    ("rl0", 150.0),
                    ("rln", -1.8),
                    ("rh0", 170.0),
                    ("rhn", -1.6),
                    ("vref", 0.8),
                    ("gmea", 300e-6),
                    ("gmeass", 80e-6),
                ]);
                p.get(n).copied()
            })),
            ..Default::default()
        };
        compile(
            &resolve(&parse_expression(text).expect("parses"), &res).expect("resolves"),
            &CompileOptions::default(),
        )
        .expect("compiles")
    };
    let t1 =
        tape_of("0.5*((v(in,gnd)-v(p,gnd))/{rdo}+sqrt(((v(in,gnd)-v(p,gnd))/{rdo})**2+{wz}*{wz}))");
    let x3 = [12.0, 0.0, 3.3];
    let mut r = Report::default();
    r.near(
        "bench t1 value",
        evaluate(&t1, &x3[..]),
        {
            let d = (12.0 - 3.3) / 0.5;
            0.5 * (d + (d * d + 1e-12).sqrt())
        },
        1e-12,
    );
    r.finish("bench");
}
