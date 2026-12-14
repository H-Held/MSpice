// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Positive and negative tests of the token level: `tokenize_line` and `split_assignments`.
//!
//! The lexer has no error type. Its negative tests assert what malformed text becomes
//! (an unclosed group or quote runs to the end, text before the first assignment makes the
//! result "not ok"). All expected values were produced by the C++ reference
//! (`engine/src/io/spice_netlist.cpp`, `tokenize_line` and `split_assignments`).

use lohuwika_spice::lexer::{split_assignments, tokenize_line};

fn toks(s: &str) -> Vec<String> {
    tokenize_line(s)
}

fn pair(k: &str, v: &str) -> (String, String) {
    (k.to_owned(), v.to_owned())
}

#[test]
fn tokenize_positive() {
    assert_eq!(toks("r1 a b {2*x}, 1k"), ["r1", "a", "b", "{2*x}", "1k"]);
    // Parentheses and '=' are tokens of their own.
    assert_eq!(toks("v(a)=1"), ["v", "(", "a", ")", "=", "1"]);
    assert_eq!(toks("x=(1,2)"), ["x", "=", "(", "1", "2", ")"]);
    // Quoted and braced groups are single tokens, even with spaces inside.
    assert_eq!(toks("a 'x y' b"), ["a", "'x y'", "b"]);
    assert_eq!(toks("a{b}c"), ["a", "{b}", "c"]);
    // Commas and repeated separators give no empty tokens.
    assert_eq!(toks("r1,,a"), ["r1", "a"]);
    assert_eq!(toks("{}"), ["{}"]);
    assert_eq!(toks("a=1,b=2"), ["a", "=", "1", "b", "=", "2"]);
    assert_eq!(toks("  \t "), Vec::<String>::new());
    assert_eq!(toks(""), Vec::<String>::new());
}

#[test]
fn tokenize_unclosed_groups_run_to_the_end() {
    // Negative: an unclosed brace takes the rest of the text, with its spaces.
    assert_eq!(toks("{a b"), ["{a b"]);
    assert_eq!(toks("{a {b} c"), ["{a {b} c"]);
    assert_eq!(toks("x {1 + 2 y"), ["x", "{1 + 2 y"]);
    // Negative: an unclosed quote takes the rest of the text.
    assert_eq!(toks("'abc"), ["'abc"]);
    assert_eq!(toks("a 'b c"), ["a", "'b c"]);
}

#[test]
fn split_assignments_positive() {
    let (pairs, ok) = split_assignments("a=1 b={x*2} c = 'y'");
    assert!(ok);
    assert_eq!(
        pairs,
        [pair("a", "1"), pair("b", "{x*2}"), pair("c", "'y'")]
    );
    // Comma separated, and parenthesised lists keep their inner spaces and commas.
    let (pairs, ok) = split_assignments("x=1,y=2");
    assert!(ok);
    assert_eq!(pairs, [pair("x", "1"), pair("y", "2")]);
    let (pairs, ok) = split_assignments("name=(a b c) k=v");
    assert!(ok);
    assert_eq!(pairs, [pair("name", "(a b c)"), pair("k", "v")]);
    // Keys are lower case.
    let (pairs, ok) = split_assignments("A=1 b=2");
    assert!(ok);
    assert_eq!(pairs, [pair("a", "1"), pair("b", "2")]);
    // Empty text has no pairs and is ok.
    assert_eq!(split_assignments(""), (Vec::new(), true));
    assert_eq!(split_assignments("  "), (Vec::new(), true));
}

#[test]
fn split_assignments_negative() {
    // Text before the first assignment: the pairs are returned, the result is not ok.
    let (pairs, ok) = split_assignments("junk a=1");
    assert!(!ok);
    assert_eq!(pairs, [pair("a", "1")]);
    // "==" is not an assignment, and a key must follow a space or comma.
    let (pairs, ok) = split_assignments("a==1 b=2");
    assert!(!ok);
    assert_eq!(pairs, [pair("b", "2")]);
    // A key must start with a letter and be a whole word: "1b=3" is part of the value.
    let (pairs, ok) = split_assignments("a1=2 1b=3");
    assert!(ok);
    assert_eq!(pairs, [pair("a1", "2 1b=3")]);
    // Without a value the value is empty; "==" inside a value stays in it.
    let (pairs, ok) = split_assignments("a=");
    assert!(ok);
    assert_eq!(pairs, [pair("a", "")]);
    let (pairs, ok) = split_assignments("a=1 == 2");
    assert!(ok);
    assert_eq!(pairs, [pair("a", "1 == 2")]);
    // Text without any key is not ok, and it has no pairs.
    let (pairs, ok) = split_assignments("1 2");
    assert!(!ok);
    assert!(pairs.is_empty());
}
