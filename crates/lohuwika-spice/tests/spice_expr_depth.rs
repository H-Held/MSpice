// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Deep expressions: parsing, resolution, folding, compilation and evaluation of inputs
//! at the sizes the C++ reference accepts (about 1000 nested parentheses and 2000-term
//! chains, far below its overflow point) and beyond them up to the nesting limit.
//!
//! The positive cases run on a thread with the default 1 MiB stack of the Windows main
//! thread, so a recursive stage would fail there.

use lohuwika_spice::expr::{
    compile, evaluate, evaluate_constant, fold, parse_expression, resolve, to_string,
    CompileOptions, ExprKind, Resolver,
};

/// Nesting limit of the parser and of the tree (`MAX_DEPTH`).
const LIMIT: usize = 100_000;

/// Run `f` on a thread with the default 1 MiB stack; panics of `f` fail the test.
fn on_default_stack<F>(f: F)
where
    F: FnOnce() + Send + 'static,
{
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .expect("thread starts")
        .join()
        .expect("no panic and no stack overflow");
}

/// Parse, resolve (node names unchanged), fold, compile and evaluate `text` with every
/// control (node `a`) equal to `a`.
fn pipeline(text: &str, a: f64) -> f64 {
    let e = parse_expression(text).expect("parses");
    let r = Resolver {
        node: Some(Box::new(|n: &str| n.to_owned())),
        ..Default::default()
    };
    let resolved = resolve(&e, &r).expect("resolves");
    let folded = fold(&resolved).expect("folds");
    let t = compile(&folded, &CompileOptions::default()).expect("compiles");
    let controls: Vec<f64> = t.controls.iter().map(|_| a).collect();
    evaluate::<f64>(&t, &controls)
}

/// Message of the parse error of `text`; panics when `text` parses.
fn parse_msg(text: &str) -> String {
    match parse_expression(text) {
        Ok(e) => panic!("parsed as a tree of {} characters", to_string(&e).len()),
        Err(e) => e.message().to_owned(),
    }
}

const TOO_DEEP: &str = "expression nested too deeply (depth > 100000)";

#[test]
fn thousand_nested_parentheses() {
    on_default_stack(|| {
        let n = 1000;
        let text = format!("{}v(a)+1{}", "(".repeat(n), ")".repeat(n));
        assert_eq!(pipeline(&text, 2.0), 3.0);
        let constant = format!("{}1{}", "(".repeat(n), ")".repeat(n));
        let e = resolve(
            &parse_expression(&constant).expect("parses"),
            &Resolver::default(),
        )
        .expect("resolves");
        assert_eq!(evaluate_constant(&e).expect("constant"), 1.0);
        // Parentheses add no tree levels: the tree is the same as without them.
        assert_eq!(
            to_string(
                &parse_expression(&format!("{}v(a)+1{}", "(".repeat(n), ")".repeat(n)))
                    .expect("parses")
            ),
            "(v(a) + 1)"
        );
    });
}

#[test]
fn two_thousand_and_ten_thousand_term_sums() {
    on_default_stack(|| {
        for n in [2_000usize, 10_000] {
            // Constant chain: folds to one number.
            let constant = format!("1{}", "+1".repeat(n - 1));
            let e = resolve(
                &parse_expression(&constant).expect("parses"),
                &Resolver::default(),
            )
            .expect("resolves");
            let folded = fold(&e).expect("folds");
            assert_eq!(folded.kind, ExprKind::Number(n as f64));
            assert_eq!(evaluate_constant(&e).expect("constant"), n as f64);

            // Chain with a voltage: compiled and evaluated.
            let text = format!("v(a){}", "+1".repeat(n));
            assert_eq!(pipeline(&text, 2.0), 2.0 + n as f64, "{n} terms of +");
        }
    });
}

#[test]
fn ten_thousand_term_products_and_mixed_chains() {
    on_default_stack(|| {
        // `*2/2` is exact in binary floating point, so the value is unchanged.
        let text = format!("v(a){}", "*2/2".repeat(3_000));
        assert_eq!(pipeline(&text, 3.0), 3.0);
        // Mixed: each `+1*2-3` adds 2 and then subtracts 3.
        let n = 10_000;
        let text = format!("v(a){}", "+1*2-3".repeat(n));
        let mut expected = 2.0_f64;
        for _ in 0..n {
            expected = expected + 2.0 - 3.0;
        }
        assert_eq!(pipeline(&text, 2.0), expected);
        assert_eq!(expected, 2.0 - n as f64);
        // A chain of comparisons over a voltage: `(((v(a) < 5) < 5) ...)` with 2000
        // levels; each comparison yields 1 (2 < 5) and then 1 < 5 stays 1.
        let text = format!("v(a){}", "<5".repeat(2_000));
        assert_eq!(pipeline(&text, 2.0), 1.0);
    });
}

#[test]
fn deep_unary_minus() {
    on_default_stack(|| {
        // Odd count: the sign flips.
        let text = format!("{}v(a)", "-".repeat(10_001));
        assert_eq!(pipeline(&text, 2.0), -2.0);
        let text = format!("{}v(a)", "-".repeat(10_000));
        assert_eq!(pipeline(&text, 2.0), 2.0);
        let text = format!("{}1", "-".repeat(4_001));
        assert_eq!(pipeline(&text, 0.0), -1.0);
    });
}

#[test]
fn thousand_nested_functions() {
    on_default_stack(|| {
        let n = 1_000;
        let text = format!("{}v(a){}", "abs(".repeat(n), ")".repeat(n));
        assert_eq!(pipeline(&text, -3.0), 3.0);
        // Nested max with two arguments per level: max(max(...max(v(a), 5)...), 5).
        let mut text = String::from("v(a)");
        for _ in 0..n {
            text = format!("max({text},5)");
        }
        assert_eq!(pipeline(&text, 2.0), 5.0);
        assert_eq!(pipeline(&text, 7.0), 7.0);
    });
}

#[test]
fn deep_powers_and_ternaries_fold_and_evaluate() {
    on_default_stack(|| {
        // Left-associative power chain over a voltage, compiled with constant exponents.
        let text = format!("v(a){}", "**1".repeat(3_000));
        assert_eq!(pipeline(&text, 4.0), 4.0);
        // Right-nested ternaries with constant conditions fold to one branch.
        let text = format!("{}v(a)", "0?1:".repeat(2_000));
        assert_eq!(pipeline(&text, 5.0), 5.0);
    });
}

#[test]
fn nesting_beyond_the_limit_is_an_error() {
    on_default_stack(|| {
        let n = LIMIT + 1;
        // Nesting errors name the token where the limit is hit. The top-level ternary is
        // the first level, so the (LIMIT)th level starts at token LIMIT.
        let parens = format!("{}1{}", "(".repeat(n), ")".repeat(n));
        assert_eq!(
            parse_msg(&parens),
            format!("{TOO_DEEP} at position {LIMIT} in '{parens}'")
        );
        let unary = format!("{}v(a)", "-".repeat(n));
        assert_eq!(
            parse_msg(&unary),
            format!("{TOO_DEEP} at position {LIMIT} in '{unary}'")
        );
        // Each `abs(` is four characters: the level LIMIT starts at character 4 * LIMIT.
        let calls = format!("{}v(a){}", "abs(".repeat(n), ")".repeat(n));
        assert_eq!(
            parse_msg(&calls),
            format!("{TOO_DEEP} at position {} in '{calls}'", 4 * LIMIT)
        );
        // Tree depth errors (chains) have no position.
        assert_eq!(parse_msg(&format!("v(a){}", "+1".repeat(n))), TOO_DEEP);
        assert_eq!(parse_msg(&format!("v(a){}", "**1".repeat(n))), TOO_DEEP);
        // The limit itself is accepted: a chain of LIMIT - 1 terms has depth LIMIT.
        let ok = parse_expression(&format!("1{}", "+1".repeat(LIMIT - 1)));
        assert!(ok.is_ok(), "a chain at the limit parses");
    });
}

#[test]
fn unclosed_deep_input_is_an_error() {
    on_default_stack(|| {
        // Without the closing parentheses the parser reports the missing ')' at the
        // end of the text (the same message as for a short input).
        let n = 5_000;
        let msg = parse_msg(&"(".repeat(n));
        assert!(msg.starts_with("operand expected") || msg.starts_with("expected ')'"));
    });
}
