// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Positive and negative tests of the expression layer: parser, resolution, folding,
//! compilation, constant evaluation, parameter expressions, number parsing and formatting.
//!
//! Negative tests assert the exact message. Messages marked "C++" were checked against the
//! C++ reference (`engine/src/io/spice_expr.cpp`) with the same input; the others are new
//! limits or range checks where the C++ reference throws a standard exception or has no
//! limit at all (see the comments at each test).

#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for independent reference values, not for engine input
use lohuwika_spice::expr::{
    compile, evaluate, evaluate_constant, evaluate_parameter_expression, fmt_g17, fold,
    known_functions, parse_expression, parse_spice_number, resolve, to_string, CompileOptions,
    ExprError, ExprKind, Resolver, TAPE_MAX_REGISTERS,
};

/// Message of the parse error of `text`; panics when `text` parses.
fn parse_msg(text: &str) -> String {
    match parse_expression(text) {
        Ok(e) => panic!("'{text}' parsed as {}", to_string(&e)),
        Err(e) => e.message().to_owned(),
    }
}

/// Resolver where only the parameter `known` (value 1) is defined.
fn known_resolver() -> Resolver<'static> {
    Resolver {
        param: Some(Box::new(|n: &str| (n == "known").then_some(1.0))),
        ..Default::default()
    }
}

/// Message of the resolution error of `text` with `r`; panics when it resolves.
fn resolve_msg(text: &str, r: &Resolver<'_>) -> String {
    let e = parse_expression(text).expect("parses");
    match resolve(&e, r) {
        Ok(x) => panic!("'{text}' resolved as {}", to_string(&x)),
        Err(err) => err.message().to_owned(),
    }
}

/// Message of compiling `text` without resolution; panics when it compiles.
fn compile_msg(text: &str) -> String {
    let e = parse_expression(text).expect("parses");
    match compile(&e, &CompileOptions::default()) {
        Ok(_) => panic!("'{text}' compiled"),
        Err(err) => err.message().to_owned(),
    }
}

/// Right-nested `v(a)+(v(a)+(...))` with `depth` levels.
fn right_nested(depth: usize) -> String {
    let mut s = String::new();
    for _ in 0..depth {
        s.push_str("v(a)+(");
    }
    s.push_str("v(a)");
    for _ in 0..depth {
        s.push(')');
    }
    s
}

#[test]
fn parse_errors_match_reference() {
    // C++: spice_expr.cpp parser messages, including the position of the failing token.
    let cases: &[(&str, &str)] = &[
        ("", "empty expression"),
        ("   \t ", "empty expression"),
        ("1 2", "unexpected character '2' at position 2 in '1 2'"),
        ("1 # 2", "unknown character '#' at position 2 in '1 # 2'"),
        (
            "1+ )",
            "operand expected, found ')' at position 3 in '1+ )'",
        ),
        (
            "2 ** ",
            "operand expected, found '<end>' at position 4 in '2 **'",
        ),
        (
            "min(1,2",
            "expected ')', found '<end>' at position 7 in 'min(1,2'",
        ),
        (
            "{1+2",
            "expected ')', found '<end>' at position 4 in '{1+2'",
        ),
        (
            "'1+2",
            "expected ')', found '<end>' at position 4 in ''1+2'",
        ),
        (
            "3 ? 1",
            "expected ':', found '<end>' at position 5 in '3 ? 1'",
        ),
        ("v(a", "missing ')' after v( at position 0 in 'v(a'"),
        ("i(", "missing ')' after i( at position 0 in 'i('"),
        (
            "v(a,b,c)",
            "v() with more than two nodes at position 8 in 'v(a,b,c)'",
        ),
        (
            "i(a,b)",
            "i() with two names is not supported at position 6 in 'i(a,b)'",
        ),
        ("v()", "empty name in v() at position 3 in 'v()'"),
        ("v(a)(", "unexpected character '(' at position 4 in 'v(a)('"),
        (
            "1.5.5",
            "unexpected character '.5' at position 3 in '1.5.5'",
        ),
        ("1__x", "unexpected character '__x' at position 1 in '1__x'"),
        ("a.b", "unknown character '.' at position 1 in 'a.b'"),
    ];
    for (text, want) in cases {
        assert_eq!(parse_msg(text), *want, "message for '{text}'");
    }
}

#[test]
fn parse_positive_forms() {
    // Positive counterparts of the error cases: the same tokens in valid order.
    let ok = |t: &str| to_string(&parse_expression(t).expect("parses"));
    assert_eq!(ok("1 + 2"), "(1 + 2)");
    assert_eq!(ok("v(a)"), "v(a)");
    assert_eq!(ok("v(a,b)"), "v(a,b)");
    assert_eq!(ok("i(v1)"), "i(v1)");
    assert_eq!(ok("min(1, 2)"), "min(1, 2)");
    assert_eq!(ok("3 ? 1 : 2"), "(3 ? 1 : 2)");
    assert_eq!(ok("{v(a)+1}"), "(v(a) + 1)");
    assert_eq!(ok("2**-3"), "(2 ** (-3))");
    assert_eq!(ok("known*2"), "(known * 2)");
}

#[test]
fn number_out_of_range_is_an_error() {
    // C++: scaled_value() calls std::stod, which throws std::out_of_range for overflow and
    // for results in the subnormal range or zero. Rust reports the same inputs as an
    // expression error instead of an infinite or zero value.
    let msg = parse_msg("1e400");
    assert_eq!(msg, "number out of range '1e400' at position 0 in '1e400'");
    assert_eq!(
        parse_msg("2*1e-400"),
        "number out of range '1e-400' at position 2 in '2*1e-400'"
    );
    assert_eq!(
        parse_msg("1e400k"),
        "number out of range '1e400k' at position 0 in '1e400k'"
    );
    // The error reaches resolution and folding as well (no tree is built).
    assert!(parse_expression("1e400").is_err());
}

#[test]
fn resolve_errors() {
    let r = known_resolver();
    assert_eq!(resolve_msg("foo(1)", &r), "unknown function 'foo'");
    assert_eq!(
        resolve_msg("min(1)", &r),
        "function 'min' expects 2 argument(s), got 1"
    );
    assert_eq!(
        resolve_msg("sqrt(1,2)", &r),
        "function 'sqrt' expects 1 argument(s), got 2"
    );
    assert_eq!(
        resolve_msg("unknownparam*2", &r),
        "unknown name 'unknownparam'"
    );
    // C++: resolve() messages for names and functions.
    assert_eq!(resolve_msg("1 + known + foo", &r), "unknown name 'foo'");
}

#[test]
fn resolve_positive() {
    // Parameters, pi and temper are replaced by numbers, time stays symbolic.
    let r = known_resolver();
    let e = resolve(
        &parse_expression("known + pi + temper").expect("valid test input"),
        &r,
    )
    .expect("valid test input");
    assert_eq!(
        to_string(&e),
        format!("((1 + {}) + 27)", fmt_g17(std::f64::consts::PI))
    );
    let t = resolve(
        &parse_expression("time").expect("valid test input"),
        &Resolver::default(),
    )
    .expect("valid test input");
    assert_eq!(t.kind, ExprKind::Time);
    let f = resolve(
        &parse_expression("min(2, 3)").expect("valid test input"),
        &r,
    )
    .expect("valid test input");
    assert_eq!(to_string(&f), "min(2, 3)");
}

#[test]
fn constant_only_rejects_circuit_references() {
    // C++: Resolver::constant_only makes v(), i() and time errors in parameter expressions.
    let r = Resolver {
        constant_only: true,
        ..Default::default()
    };
    assert_eq!(resolve_msg("v(a)+1", &r), "v(a) in a parameter expression");
    assert_eq!(resolve_msg("v(a,b)", &r), "v(a) in a parameter expression");
    assert_eq!(resolve_msg("i(v1)", &r), "i(v1) in a parameter expression");
    assert_eq!(resolve_msg("time", &r), "'time' in a parameter expression");
    assert_eq!(
        resolve_msg("2*time", &r),
        "'time' in a parameter expression"
    );
    // Positive: the same resolver accepts constants.
    let ok = resolve(&parse_expression("2*pi").expect("valid test input"), &r)
        .expect("valid test input");
    assert!(
        (evaluate_constant(&ok).expect("valid test input") - 2.0 * std::f64::consts::PI).abs()
            < 1e-15
    );
}

#[test]
fn compile_errors_without_resolution() {
    // compile() on an unresolved tree reports the same kinds of error as resolve().
    assert_eq!(compile_msg("foo(1)"), "unknown function 'foo'");
    assert_eq!(
        compile_msg("min(1)"),
        "function 'min' expects 2 argument(s), got 1"
    );
    assert_eq!(compile_msg("foo"), "unresolved name 'foo'");
    assert_eq!(
        compile_msg("v(a)+min(1)"),
        "function 'min' expects 2 argument(s), got 1"
    );
    // Positive: the resolved tree of the same text compiles and evaluates.
    let e = resolve(
        &parse_expression("min(v(a), 2)").expect("valid test input"),
        &Resolver::default(),
    )
    .expect("valid test input");
    let t = compile(&e, &CompileOptions::default()).expect("valid test input");
    assert_eq!(evaluate::<f64>(&t, &[5.0]), 2.0);
    assert_eq!(evaluate::<f64>(&t, &[1.0]), 1.0);
}

#[test]
fn compile_stack_limit() {
    // C++: Compiler::push throws "expression nested too deeply (stack > 64)".
    let opt = CompileOptions::default();
    let ok = resolve(
        &parse_expression(&right_nested(63)).expect("valid test input"),
        &Resolver::default(),
    )
    .expect("valid test input");
    let t = compile(&ok, &opt).expect("63 levels fit the tape stack");
    assert_eq!(t.max_stack, 64);
    let deep = resolve(
        &parse_expression(&right_nested(64)).expect("valid test input"),
        &Resolver::default(),
    )
    .expect("valid test input");
    match compile(&deep, &opt) {
        Ok(_) => panic!("64 levels compiled"),
        Err(e) => assert_eq!(e.message(), "expression nested too deeply (stack > 64)"),
    }
}

#[test]
fn fold_positive_and_errors() {
    // Positive: constant subtrees fold to numbers.
    let e = resolve(
        &parse_expression("min(2,3)*2").expect("valid test input"),
        &Resolver::default(),
    )
    .expect("valid test input");
    assert_eq!(
        fold(&e).expect("valid test input").kind,
        ExprKind::Number(4.0)
    );
    // Negative: folding an unresolved tree checks the same things as resolve().
    // (Before the check, fold evaluated a short argument list and panicked.)
    let short = parse_expression("min(1)").expect("valid test input");
    match fold(&short) {
        Ok(_) => panic!("min(1) folded"),
        Err(e) => assert_eq!(e.message(), "function 'min' expects 2 argument(s), got 1"),
    }
    let long = parse_expression("sqrt(1,2)").expect("valid test input");
    assert_eq!(
        fold(&long).err().map(|e| e.message().to_owned()),
        Some("function 'sqrt' expects 1 argument(s), got 2".to_owned())
    );
    let empty = parse_expression("min()").expect("valid test input");
    assert_eq!(
        fold(&empty).err().map(|e| e.message().to_owned()),
        Some("function 'min' expects 2 argument(s), got 0".to_owned())
    );
    let unknown = parse_expression("foo(1)").expect("valid test input");
    assert_eq!(
        fold(&unknown).err().map(|e| e.message().to_owned()),
        Some("unknown function 'foo'".to_owned())
    );
}

#[test]
fn evaluate_constant_positive_and_errors() {
    // C++: evaluate_constant() throws "expression is not constant: <text>".
    let r = Resolver::default();
    let c = resolve(&parse_expression("2*pi").expect("valid test input"), &r)
        .expect("valid test input");
    assert!(
        (evaluate_constant(&c).expect("valid test input") - 2.0 * std::f64::consts::PI).abs()
            < 1e-15
    );
    let v = resolve(&parse_expression("v(a)+1").expect("valid test input"), &r)
        .expect("valid test input");
    match evaluate_constant(&v) {
        Ok(x) => panic!("non-constant evaluated to {x}"),
        Err(e) => assert_eq!(e.message(), "expression is not constant: (v(a) + 1)"),
    }
}

#[test]
fn parameter_expressions() {
    // C++: evaluate_parameter_expression(): plain numbers, expressions with parameters.
    let fsw = |n: &str| (n == "fsw").then_some(400e3);
    assert_eq!(
        evaluate_parameter_expression("2n", fsw).expect("valid test input"),
        2e-9
    );
    let v = evaluate_parameter_expression("{1/fsw-2n}", fsw).expect("valid test input");
    assert!((v - (1.0 / 400e3 - 2e-9)).abs() < 1e-18);
    let msg = |text: &str| {
        evaluate_parameter_expression(text, fsw)
            .expect_err("must fail")
            .message()
            .to_owned()
    };
    assert_eq!(msg("v(a)"), "v(a) in a parameter expression");
    assert_eq!(msg("i(v1)"), "i(v1) in a parameter expression");
    assert_eq!(msg("time*2"), "'time' in a parameter expression");
    assert_eq!(msg("nope+1"), "unknown name 'nope'");
    assert_eq!(
        msg("1+"),
        "operand expected, found '<end>' at position 2 in '1+'"
    );
    assert_eq!(
        msg("1e400"),
        "number out of range '1e400' at position 0 in '1e400'"
    );
    let _: ExprError = evaluate_parameter_expression("nope", fsw).expect_err("unknown name");
}

#[test]
fn spice_number_range_and_syntax() {
    // Positive: values inside the double range, with suffixes and units.
    assert_eq!(parse_spice_number("1e300"), Some(1e300));
    assert_eq!(
        parse_spice_number("2.2250738585072014e-308"),
        Some(2.225_073_858_507_201_4e-308)
    );
    assert_eq!(parse_spice_number("1.7976931348623157e308"), Some(f64::MAX));
    assert!(parse_spice_number("1e-300k").is_some());
    assert_eq!(
        parse_spice_number("1mil").map(|v| (v * 1e6).round()),
        Some(25.0)
    );
    // Negative: out of the double range (C++ throws std::out_of_range).
    for text in [
        "1e400",
        "-1e400",
        "1e400k",
        "1.7976931348623159e308",
        "1e-400",
        "1e-308",
        "4.9e-324",
        "1e-400m",
    ] {
        assert_eq!(parse_spice_number(text), None, "'{text}' is out of range");
    }
    // Negative: text that is not a number at all.
    for text in [
        "", "+", "-", ".", "e5", ".e5", "0x10", "inf", "nan", "1e+", "1k2", "5u-",
    ] {
        assert_eq!(parse_spice_number(text), None, "'{text}' is not a number");
    }
}

#[test]
fn nesting_limit_is_an_error_not_a_crash() {
    // Not in the C++ reference, which overflows its stack on these inputs (about 5000
    // terms, 3000 parentheses). Rust answers with an error at a fixed depth, far above
    // what the C++ reference accepts.
    let msg = "expression nested too deeply (depth > 100000)";
    // Positive: 200 levels parse and evaluate.
    let ok = parse_expression(&right_nested(200)).expect("200 levels parse");
    assert!(!to_string(&ok).is_empty());
    let parens = format!("{}1{}", "(".repeat(200), ")".repeat(200));
    assert_eq!(
        evaluate_constant(
            &resolve(
                &parse_expression(&parens).expect("valid test input"),
                &Resolver::default()
            )
            .expect("valid test input")
        )
        .expect("valid test input"),
        1.0
    );
    // Negative: 100001 levels of parentheses, unary signs and right-nested sums.
    assert!(
        parse_msg(&format!("{}1{}", "(".repeat(100_001), ")".repeat(100_001))).starts_with(msg)
    );
    assert!(parse_msg(&format!("{}1", "-".repeat(100_001))).starts_with(msg));
    assert!(parse_msg(&right_nested(100_001)).starts_with(msg));
    // Negative: a left-associative chain of 100001 terms is a deep tree.
    let chain = |n: usize| {
        let mut s = String::from("1");
        for _ in 1..n {
            s.push_str("+1");
        }
        s
    };
    assert_eq!(parse_msg(&chain(100_001)), msg);
    // Negative: the deep tree of the rejected chain is discarded without overflowing the
    // stack (the walk that drops it is iterative).
    // Positive: 200 terms of a chain are fine.
    let ok = parse_expression(&chain(200)).expect("200 terms parse");
    assert_eq!(
        evaluate_constant(&resolve(&ok, &Resolver::default()).expect("valid test input"))
            .expect("valid test input"),
        200.0
    );
}

#[test]
fn to_string_does_not_validate() {
    // Positive: rendering is total and fully parenthesised.
    assert_eq!(
        to_string(&parse_expression("2**3**2").expect("valid test input")),
        "((2 ** 3) ** 2)"
    );
    // Negative: rendering an unresolved name succeeds, but it is rejected when compiled.
    assert_eq!(
        to_string(&parse_expression("foo").expect("valid test input")),
        "foo"
    );
    assert_eq!(compile_msg("foo"), "unresolved name 'foo'");
}

#[test]
fn known_functions_and_formatting() {
    // Positive: the table contains the functions used by the netlists.
    let names = known_functions();
    for f in [
        "min", "max", "limit", "pwr", "pow", "u", "uramp", "sqrt", "sgn",
    ] {
        assert!(names.contains(&f), "{f} is a known function");
    }
    // Negative: unknown names are not functions.
    assert!(!names.contains(&"foo"));
    assert_eq!(
        resolve_msg("foo(1)", &known_resolver()),
        "unknown function 'foo'"
    );

    // Positive: fmt_g17 is printf("%.17g") (checked against the C library).
    assert_eq!(fmt_g17(0.5), "0.5");
    assert_eq!(fmt_g17(1e20), "1e+20");
    assert_eq!(fmt_g17(100.0), "100");
    assert_eq!(fmt_g17(0.1), "0.10000000000000001");
    assert_eq!(fmt_g17(1e-5), "1.0000000000000001e-05");
    assert_eq!(fmt_g17(1e16), "10000000000000000");
    assert_eq!(fmt_g17(-0.0), "-0");
    // Negative: non-finite values are printed as they are; the netlist import then
    // rejects them as invalid numbers.
    assert_eq!(fmt_g17(f64::INFINITY), "inf");
    assert_eq!(fmt_g17(f64::NEG_INFINITY), "-inf");
}

#[test]
fn register_limit_falls_back_to_recomputation() {
    // The tape keeps at most TAPE_MAX_REGISTERS (64) shared subexpressions in registers.
    // Shared subtrees beyond that are computed again: the value is still right.
    let mut text = String::new();
    for i in 1..=70 {
        if i > 1 {
            text.push('+');
        }
        text.push_str(&format!("(v(a)+{i})*(v(a)+{i})"));
    }
    let e = resolve(
        &parse_expression(&text).expect("parses"),
        &Resolver::default(),
    )
    .expect("resolves");
    let t = compile(&e, &CompileOptions::default()).expect("compiles");
    assert_eq!(t.registers, TAPE_MAX_REGISTERS);
    let a = 0.5f64;
    let want: f64 = (1..=70).map(|i| (a + f64::from(i)).powi(2)).sum();
    assert!((evaluate::<f64>(&t, &[a]) - want).abs() < 1e-9 * want);
}

#[test]
fn evaluation_outside_the_domain_is_ieee() {
    // Negative: evaluation never fails; division by zero and invalid operations give
    // infinity or NaN (as the C++ evaluator does with the same operations).
    let f = |text: &str, a: f64| {
        let e = resolve(
            &parse_expression(text).expect("parses"),
            &Resolver::default(),
        )
        .expect("resolves");
        let t = compile(&e, &CompileOptions::default()).expect("compiles");
        evaluate::<f64>(&t, &[a])
    };
    assert_eq!(f("1/v(a)", 0.0), f64::INFINITY);
    assert_eq!(f("-1/v(a)", 0.0), f64::NEG_INFINITY);
    assert!(f("v(a)/v(a)", 0.0).is_nan());
    assert!(f("sqrt(v(a))", -1.0).is_nan());
    // Positive counterpart in the same domain.
    assert_eq!(f("sqrt(v(a))", 4.0), 2.0);
}
