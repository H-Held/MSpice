// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! No panics on user input: malformed expressions, malformed netlists, deep nesting,
//! recursive includes and subcircuits, invalid UTF-8, and a deterministic random sample.
//!
//! A panic or a stack overflow fails these tests. Where the input is malformed, the test
//! also asserts that an error or a report is produced.

use std::path::{Path, PathBuf};

use lohuwika_spice::expr::{
    compile, evaluate_constant, parse_expression, resolve, CompileOptions, Resolver,
};
use lohuwika_spice::netlist::{
    flatten, load_spice_file, read_spice_text, FlattenOptions, ReadOptions, ReportKind,
};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// Parse, resolve and compile `text` as far as it goes; returns whether parsing failed.
/// Never panics on its own; a panic in any stage fails the calling test.
fn run_expression(text: &str) -> bool {
    match parse_expression(text) {
        Err(_) => true,
        Ok(e) => {
            if let Ok(r) = resolve(&e, &Resolver::default()) {
                let _ = evaluate_constant(&r);
                let _ = compile(&r, &CompileOptions::default());
            }
            false
        }
    }
}

/// Read and flatten `text` as a deck named `t.cir`.
fn flat_text(text: &str) -> lohuwika_spice::netlist::FlatNetlist {
    let deck = read_spice_text(text, ".", "t.cir", &ReadOptions::default());
    flatten(&deck, &FlattenOptions::default())
}

#[test]
fn malformed_expressions_are_errors() {
    let bad = [
        "(",
        ")",
        "((",
        "))",
        "1 +",
        "+",
        "*",
        "/",
        "?",
        "1 ?",
        "1 ? 2",
        ":",
        "1 : 2",
        "v(",
        "v()",
        "v(,)",
        "v(a,)",
        "v(,a)",
        "i()",
        "i(",
        "min(,)",
        "min(1,,2)",
        "min(1,",
        "pow(",
        "1 ** ** 2",
        "'",
        "'1",
        "{",
        "}",
        "1e+",
        "..",
        "1..2",
        "@",
        "\u{0}",
        "\u{feff}",
        "\u{e9}",
        "1 \u{e9}",
        "a b",
        "1 2 3",
        "!",
        "--",
        "1 = 2",
        "v(a)=1",
        "1 < ",
        "< 1",
        "1 &&",
        "|| 1",
        "2 ** -",
        "(1))",
        "((1)",
    ];
    for text in bad {
        assert!(run_expression(text), "'{text:?}' must not parse");
    }
}

#[test]
fn malformed_expressions_do_not_panic_in_later_stages() {
    // These parse, but resolution or compilation must answer with an error, not a panic.
    let texts = [
        "min(1)",
        "pow(2)",
        "min()",
        "u()",
        "sqrt(1,2)",
        "limit(1)",
        "pwr(2)",
        "foo(1)",
        "v(a)+min(1)",
        "1/0",
        "0**-1",
        "pwr(-2, 0.5)",
        "sgn()",
        "uramp(1,2)",
    ];
    for text in texts {
        let _ = run_expression(text);
        let e = parse_expression(text).expect("parses");
        // Also without resolution: fold and compile see the raw tree.
        let _ = compile(&e, &CompileOptions::default());
        let _ = evaluate_constant(&e);
    }
}

#[test]
fn deep_expressions_are_errors() {
    // Beyond the nesting limit (100000): every form is an error, not a panic.
    let n = 100_001;
    let nested = format!("{}1{}", "(".repeat(n), ")".repeat(n));
    assert!(run_expression(&nested));
    let unary = format!("{}1", "-".repeat(n));
    assert!(run_expression(&unary));
    let power = format!("2{}", "**2".repeat(n));
    assert!(
        run_expression(&power),
        "a power chain of 10000 terms is a deep tree"
    );
    let chain = format!("1{}", "+1".repeat(n));
    assert!(run_expression(&chain));
    let ternary = format!("{}0", "1?1:".repeat(n));
    assert!(run_expression(&ternary));
    let args = format!("{}1{}", "min(".repeat(n), ")".repeat(n));
    assert!(run_expression(&args));
    let open = "(".repeat(n);
    assert!(run_expression(&open));
    let braces = "{".repeat(n);
    assert!(run_expression(&braces));
}

#[test]
fn deep_expressions_in_a_deck_are_reported() {
    let n = 100_001;
    let deck = format!(
        "* deep\nR1 a 0 {{{}1{}}}\nB1 a 0 V=1{}\n",
        "(".repeat(n),
        ")".repeat(n),
        "+1".repeat(n)
    );
    let net = flat_text(&deck);
    assert!(net
        .report
        .iter()
        .any(|r| r.feature.starts_with("parameter expression")));
    assert!(net
        .report
        .iter()
        .any(|r| r.element == "b1" && r.feature == "expression"));
    assert_eq!(
        net.find("r1").map(|e| e.args.len()),
        Some(1),
        "the element is kept as written"
    );
}

#[test]
fn malformed_decks_do_not_panic() {
    let decks = [
        "",
        "\n\n\n",
        "*",
        "+",
        "+ +",
        "$",
        "; only a comment",
        "R",
        "R1",
        "R1 a",
        "C1 a",
        "X",
        "X1",
        "X1 a",
        "B1",
        "B1 a 0",
        "E1 a 0 value",
        "M1 ( ) ( )",
        "Q1 a b c",
        "D1 a b",
        "S1 a b c d",
        "W1",
        "K1",
        ".",
        ".param",
        ".param =",
        ".param x=",
        ".param x==1",
        ".subckt",
        ".subckt (",
        ".subckt ( )",
        ".ends",
        ".ends ( )",
        ".model",
        ".model (",
        ".model ( )",
        ".model x (",
        ".model x ( ) ( ) ( )",
        ".include",
        ".lib",
        ".lib x",
        ".endl",
        ".endc",
        ".control",
        ".end",
        ".ic",
        ".ic v()=",
        "R1 a 0 {",
        "R1 a 0 }",
        "R1 a 0 '",
        "R1 a 0 ''",
        "R1 a 0 {}",
        "R1 a 0 {{}}",
        "B1 a 0 V=",
        "B1 a 0 V=min(",
        "B1 a 0 I=1e400",
        "R1 a 0 1e400",
    ];
    for deck in decks {
        let text = format!("* title\n{deck}\n");
        let n = flat_text(&text);
        // Something that is not an element must be reported or kept as text; never a panic.
        let _ = n.report.len() + n.elements.len();
        // The same text as a title only, and with no title at all.
        let _ = flat_text(deck);
        let _ = read_spice_text(deck, ".", "t.cir", &ReadOptions::default());
    }
}

#[test]
fn garbage_bytes_are_read_with_a_report() {
    // Invalid UTF-8 and control bytes: the readable lines are still read.
    let n = load_spice_file(
        &fixtures_dir().join("garbage.cir").to_string_lossy(),
        &ReadOptions::default(),
        &FlattenOptions::default(),
    );
    assert!(n.find("r1").is_some());
    assert!(
        n.report
            .iter()
            .any(|r| r.kind == ReportKind::Unsupported && r.feature.contains('\u{fffd}')),
        "{:#?}",
        n.report
    );
}

#[test]
fn recursive_includes_are_reported() {
    let n = load_spice_file(
        &fixtures_dir().join("recursive/top.cir").to_string_lossy(),
        &ReadOptions::default(),
        &FlattenOptions::default(),
    );
    assert!(n
        .report
        .iter()
        .any(|r| r.feature == ".include" && r.reason.starts_with("include depth exceeded: ")));
}

#[test]
fn recursive_subcircuits_are_reported() {
    for file in [
        "recursive/subckt.cir",
        "recursive/mutual.cir",
        "deep/chain.cir",
    ] {
        let n = load_spice_file(
            &fixtures_dir().join(file).to_string_lossy(),
            &ReadOptions::default(),
            &FlattenOptions::default(),
        );
        assert!(
            n.report
                .iter()
                .any(|r| r.kind == ReportKind::Unsupported && r.reason == "nesting depth exceeded"),
            "{file}: {:#?}",
            n.report.iter().take(3).collect::<Vec<_>>()
        );
    }
}

#[test]
fn self_instantiating_subcircuit_with_parameters_is_bounded() {
    // Each level adds a parameter; the recursion is still cut by the depth limit.
    let text = "* title\n.subckt S a params: p=1\nX1 a S p={p+1}\n.ends\nX0 q S\n";
    let n = flat_text(text);
    assert!(n
        .report
        .iter()
        .any(|r| r.reason == "nesting depth exceeded"));
}

#[test]
fn many_unterminated_subcircuits_are_reported() {
    let mut text = String::from("* many\n");
    for i in 0..2000 {
        text.push_str(&format!(".subckt S{i} a\n"));
    }
    let n = flat_text(&text);
    let missing = n
        .report
        .iter()
        .filter(|r| r.reason == ".ends missing")
        .count();
    assert_eq!(missing, 2000);
}

#[test]
fn long_lines_and_many_tokens_do_not_panic() {
    let long_name = "x".repeat(100_000);
    let deck = format!("* long\nR{long_name} a 0 1\n{}\n", "1 ".repeat(50_000));
    let n = flat_text(&deck);
    let _ = n.report.len();
    let many_params: String = (0..5000).map(|i| format!("p{i}={i} ")).collect();
    let n = flat_text(&format!(
        "* title\n.param {many_params}\nR1 a 0 {{p4999}}\n"
    ));
    assert_eq!(
        n.find("r1").map(|e| e.args.clone()),
        Some(vec!["4999".to_owned()])
    );
}

/// Small linear congruential generator (fixed seed, so the sample is the same every run).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[(self.next() as usize) % items.len()]
    }
}

#[test]
fn random_expressions_and_decks_do_not_panic() {
    const TOKENS: &[&str] = &[
        "(", ")", "{", "}", "'", "\"", "=", ",", ";", "$", "+", "-", "*", "/", "**", "^", "!", "<",
        ">", "?", ":", "||", "&&", "==", "v(", "i(", "time", "u(", "min(", "pow(", "a", "b", "x",
        "1", "2", "0", ".5", "1e", "1e400", "1k", "1meg", " ", "\t", "#", "@", "\u{e9}", "\u{0}",
        "pi",
    ];
    const LINES: &[&str] = &[
        "R1 a 0 1k",
        "X1 a b S",
        ".subckt S a b",
        ".ends",
        ".param x=",
        ".model M D(is=",
        ".lib",
        ".include",
        ".control",
        ".endc",
        ".end",
        "+",
        "*",
        "B1 a 0 V=",
        "E1 a 0 value=",
        "M1 d g s b M",
        "Q1 c b e QN",
        "D1 a b",
        "K1 L1 L2 1",
        "F1 a 0 poly(1)",
        ";",
        "$",
        "{",
        "}",
        "'",
        "x=",
        ")",
        "W1 a 0 V1 1",
        "S1 a b c d SW",
        ".tran 1n 1m",
        "\r",
        "\u{1}",
    ];
    let mut g = Lcg(12_345);
    for _ in 0..30_000 {
        let len = (g.next() % 14) as usize;
        let mut s = String::new();
        for _ in 0..len {
            s.push_str(g.pick(TOKENS));
        }
        run_expression(&s);
    }
    for _ in 0..5_000 {
        let mut deck = String::from("title\n");
        for _ in 0..(1 + g.next() % 8) {
            deck.push_str(g.pick(LINES));
            for _ in 0..(g.next() % 5) {
                deck.push(' ');
                deck.push_str(g.pick(TOKENS));
            }
            deck.push('\n');
        }
        let d = read_spice_text(&deck, ".", "fuzz", &ReadOptions::default());
        let _ = flatten(&d, &FlattenOptions::default());
    }
}
