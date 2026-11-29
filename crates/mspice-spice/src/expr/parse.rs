// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Lexer and recursive-descent parser of SPICE expressions.
//!
//! Grammar (lowest precedence first): `?:` (right associative), `||`, `&&`,
//! `== != < <= > >=`, `+ -`, `* /`, unary `- + !`, `**`/`^` (left associative as in
//! ngspice-46: `2**3**2 = 64`, `-x**2 = -(x**2)`), primary.

use super::number::{mantissa_length, scaled_value};
use super::tree::{node, number, ExprError, ExprKind, ExprPtr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    Num,
    Ident,
    Op,
    LParen,
    RParen,
    Comma,
    Question,
    Colon,
    End,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Tok,
    text: String,
    value: f64,
    pos: usize,
}

fn lower(s: &str) -> String {
    s.to_ascii_lowercase()
}

/// Trim C `isspace` characters from both ends.
pub(crate) fn trim_c(s: &str) -> &str {
    s.trim_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c'))
}

/// Recursive-descent parser over a token list produced by the lexer.
struct Parser<'s> {
    src: &'s str,
    toks: Vec<Token>,
    at: usize,
    /// Nesting of the recursive productions (parentheses, arguments, unary signs).
    depth: usize,
}

/// Maximum nesting of parentheses, arguments and unary signs, and maximum depth of the
/// tree. Deeper input is an error: the recursive stages (parser, resolve, fold, compile)
/// would otherwise exhaust the thread stack. The C++ reference overflows its stack on
/// comparable input.
const MAX_DEPTH: usize = 256;

impl<'s> Parser<'s> {
    /// Enter one level of nesting; the caller calls [`Parser::leave`] afterwards.
    fn enter(&mut self) -> Result<(), ExprError> {
        if self.depth >= MAX_DEPTH {
            return self.fail(&format!(
                "expression nested too deeply (depth > {MAX_DEPTH})"
            ));
        }
        self.depth += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Error with the position of the current token (as the C++ reference).
    fn fail<T>(&self, msg: &str) -> Result<T, ExprError> {
        let pos = self.toks.get(self.at).map_or(self.src.len(), |t| t.pos);
        Err(ExprError::new(format!(
            "{msg} at position {pos} in '{}'",
            self.src
        )))
    }

    fn peek(&self) -> &Token {
        // The token list always ends with Tok::End, and `at` never passes it.
        &self.toks[self.at.min(self.toks.len() - 1)]
    }

    fn advance(&mut self) {
        if self.at + 1 < self.toks.len() {
            self.at += 1;
        }
    }

    /// Split the source into tokens; `v(...)` and `i(...)` arguments become raw names.
    fn lex(src: &'s str) -> Result<Vec<Token>, ExprError> {
        let mut p = Parser {
            src,
            toks: Vec::new(),
            at: 0,
            depth: 0,
        };
        let s = src.as_bytes();
        let mut i = 0;
        let mut quote_open = false;
        while i < s.len() {
            let c = s[i];
            if c.is_ascii_whitespace() {
                i += 1;
                continue;
            }
            let mut t = Token {
                kind: Tok::Op,
                text: String::from_utf8_lossy(&s[i..i + 1]).into_owned(),
                value: 0.0,
                pos: i,
            };
            if c.is_ascii_digit() || (c == b'.' && i + 1 < s.len() && s[i + 1].is_ascii_digit()) {
                let m = mantissa_length(&s[i..]);
                let mut j = i + m;
                while j < s.len() && s[j].is_ascii_alphabetic() {
                    j += 1;
                }
                t.kind = Tok::Num;
                t.text = src[i..j].to_owned();
                let Some(value) = scaled_value(&src[i..i + m], &src[i + m..j]) else {
                    p.at = p.toks.len();
                    p.toks.push(t.clone());
                    return p.fail(&format!("number out of range '{}'", t.text));
                };
                t.value = value;
                p.toks.push(t);
                i = j;
                continue;
            }
            if c.is_ascii_alphabetic() || c == b'_' {
                let mut j = i;
                while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == b'_') {
                    j += 1;
                }
                t.kind = Tok::Ident;
                t.text = lower(&src[i..j]);
                let mut k = j;
                while k < s.len() && s[k].is_ascii_whitespace() {
                    k += 1;
                }
                if (t.text == "v" || t.text == "i") && k < s.len() && s[k] == b'(' {
                    // Raw names up to the closing parenthesis.
                    let Some(rel) = src[k..].find(')') else {
                        p.at = p.toks.len();
                        p.toks.push(t.clone());
                        return p.fail(&format!("missing ')' after {}(", t.text));
                    };
                    let close = k + rel;
                    t.text = format!("{}({})", t.text, lower(&src[k + 1..close]));
                    p.toks.push(t);
                    i = close + 1;
                    continue;
                }
                p.toks.push(t);
                i = j;
                continue;
            }
            let two = s.get(i..i + 2);
            if matches!(
                two,
                Some(b"**" | b"==" | b"!=" | b"<=" | b">=" | b"&&" | b"||")
            ) {
                t.text = src[i..i + 2].to_owned();
                p.toks.push(t);
                i += 2;
                continue;
            }
            match c {
                b'(' | b'{' => t.kind = Tok::LParen,
                b')' | b'}' => t.kind = Tok::RParen,
                b'\'' => {
                    t.kind = if quote_open { Tok::RParen } else { Tok::LParen };
                    quote_open = !quote_open;
                }
                b',' => t.kind = Tok::Comma,
                b'?' => t.kind = Tok::Question,
                b':' => t.kind = Tok::Colon,
                b'+' | b'-' | b'*' | b'/' | b'^' | b'<' | b'>' | b'!' => t.kind = Tok::Op,
                _ => {
                    p.at = p.toks.len();
                    p.toks.push(t.clone());
                    return p.fail(&format!(
                        "unknown character '{}'",
                        String::from_utf8_lossy(&s[i..i + 1])
                    ));
                }
            }
            p.toks.push(t);
            i += 1;
        }
        p.toks.push(Token {
            kind: Tok::End,
            text: "<end>".to_owned(),
            value: 0.0,
            pos: s.len(),
        });
        Ok(p.toks)
    }

    /// Consume the operator `op` if it is the current token.
    fn accept_op(&mut self, op: &str) -> bool {
        let t = self.peek();
        if t.kind == Tok::Op && t.text == op {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, k: Tok, what: &str) -> Result<(), ExprError> {
        if self.peek().kind != k {
            let found = self.peek().text.clone();
            return self.fail(&format!("expected {what}, found '{found}'"));
        }
        self.advance();
        Ok(())
    }

    fn binary(op: &'static str, a: ExprPtr, b: ExprPtr) -> ExprPtr {
        node(ExprKind::Binary(op), vec![a, b])
    }

    fn ternary(&mut self) -> Result<ExprPtr, ExprError> {
        self.enter()?;
        let r = self.ternary_body();
        self.leave();
        r
    }

    fn ternary_body(&mut self) -> Result<ExprPtr, ExprError> {
        let c = self.logic_or()?;
        if self.peek().kind == Tok::Question {
            self.advance();
            let a = self.ternary()?;
            self.expect(Tok::Colon, "':'")?;
            let b = self.ternary()?;
            return Ok(node(ExprKind::Ternary, vec![c, a, b]));
        }
        Ok(c)
    }

    fn logic_or(&mut self) -> Result<ExprPtr, ExprError> {
        let mut a = self.logic_and()?;
        while self.accept_op("||") {
            a = Self::binary("||", a, self.logic_and()?);
        }
        Ok(a)
    }

    fn logic_and(&mut self) -> Result<ExprPtr, ExprError> {
        let mut a = self.compare()?;
        while self.accept_op("&&") {
            a = Self::binary("&&", a, self.compare()?);
        }
        Ok(a)
    }

    fn compare(&mut self) -> Result<ExprPtr, ExprError> {
        let mut a = self.additive()?;
        'outer: loop {
            for op in ["==", "!=", "<=", ">=", "<", ">"] {
                if self.accept_op(op) {
                    a = Self::binary(op_static(op), a, self.additive()?);
                    continue 'outer;
                }
            }
            return Ok(a);
        }
    }

    fn additive(&mut self) -> Result<ExprPtr, ExprError> {
        let mut a = self.multiplicative()?;
        loop {
            if self.accept_op("+") {
                a = Self::binary("+", a, self.multiplicative()?);
            } else if self.accept_op("-") {
                a = Self::binary("-", a, self.multiplicative()?);
            } else {
                return Ok(a);
            }
        }
    }

    fn multiplicative(&mut self) -> Result<ExprPtr, ExprError> {
        let mut a = self.unary()?;
        loop {
            if self.accept_op("*") {
                a = Self::binary("*", a, self.unary()?);
            } else if self.accept_op("/") {
                a = Self::binary("/", a, self.unary()?);
            } else {
                return Ok(a);
            }
        }
    }

    fn unary(&mut self) -> Result<ExprPtr, ExprError> {
        for op in ["-", "+", "!"] {
            if self.accept_op(op) {
                self.enter()?;
                let operand = self.unary();
                self.leave();
                return Ok(node(ExprKind::Unary(op_static(op)), vec![operand?]));
            }
        }
        self.power()
    }

    /// `primary {(** | ^) operand}`, left associative as ngspice-46.
    fn power(&mut self) -> Result<ExprPtr, ExprError> {
        let mut a = self.primary()?;
        while self.accept_op("**") || self.accept_op("^") {
            a = Self::binary("**", a, self.power_operand()?);
        }
        Ok(a)
    }

    /// Exponent operand: an optional sign and a primary (`x**-2`).
    fn power_operand(&mut self) -> Result<ExprPtr, ExprError> {
        for op in ["-", "+"] {
            if self.accept_op(op) {
                self.enter()?;
                let operand = self.power_operand();
                self.leave();
                return Ok(node(ExprKind::Unary(op_static(op)), vec![operand?]));
            }
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<ExprPtr, ExprError> {
        let t = self.peek().clone();
        match t.kind {
            Tok::Num => {
                self.advance();
                Ok(number(t.value))
            }
            Tok::LParen => {
                self.advance();
                let e = self.ternary()?;
                self.expect(Tok::RParen, "')'")?;
                Ok(e)
            }
            Tok::Ident => {
                self.advance();
                if matches!(t.text.as_bytes(), [b'v' | b'i', b'(', ..]) {
                    return self.probe(&t.text);
                }
                if self.peek().kind == Tok::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if self.peek().kind != Tok::RParen {
                        args.push(self.ternary()?);
                        while self.peek().kind == Tok::Comma {
                            self.advance();
                            args.push(self.ternary()?);
                        }
                    }
                    self.expect(Tok::RParen, "')'")?;
                    return Ok(node(ExprKind::Call(t.text), args));
                }
                Ok(node(ExprKind::Name(t.text), Vec::new()))
            }
            _ => self.fail(&format!("operand expected, found '{}'", t.text)),
        }
    }

    /// Node `v(a)`, `v(a,b)` or device `i(name)` from its raw lexer text.
    fn probe(&mut self, text: &str) -> Result<ExprPtr, ExprError> {
        let inner = &text[2..text.len() - 1];
        let comma = inner.find(',');
        if text.starts_with('i') {
            if comma.is_some() {
                return self.fail("i() with two names is not supported");
            }
            let name = trim_c(inner).to_owned();
            if name.is_empty() {
                return self.fail(&format!("empty name in {text}"));
            }
            return Ok(node(ExprKind::Current(name), Vec::new()));
        }
        let name = trim_c(comma.map_or(inner, |c| &inner[..c])).to_owned();
        let name2 = comma.map(|c| trim_c(&inner[c + 1..]).to_owned());
        if let Some(n2) = &name2 {
            if n2.contains(',') {
                return self.fail("v() with more than two nodes");
            }
        }
        if name.is_empty() || name2.as_ref().is_some_and(|n2| n2.is_empty()) {
            return self.fail(&format!("empty name in {text}"));
        }
        Ok(node(ExprKind::Voltage { name, name2 }, Vec::new()))
    }
}

/// Static text of an operator (the operator tables hold only these).
fn op_static(op: &str) -> &'static str {
    match op {
        "-" => "-",
        "+" => "+",
        "!" => "!",
        "*" => "*",
        "/" => "/",
        "**" => "**",
        "==" => "==",
        "!=" => "!=",
        "<=" => "<=",
        ">=" => ">=",
        "<" => "<",
        ">" => ">",
        "&&" => "&&",
        "||" => "||",
        _ => "?",
    }
}

/// Parse an expression. Outer `{}` or `''` are plain parentheses and allowed.
///
/// ```
/// use mspice_spice::expr::{parse_expression, to_string};
/// let e = parse_expression("2**3**2").unwrap();
/// assert_eq!(to_string(&e), "((2 ** 3) ** 2)");
/// ```
///
/// # Errors
/// Empty text, syntax errors (with position), unknown characters.
pub fn parse_expression(text: &str) -> Result<ExprPtr, ExprError> {
    let t = trim_c(text);
    if t.is_empty() {
        return Err(ExprError::new("empty expression"));
    }
    let toks = Parser::lex(t)?;
    let mut p = Parser {
        src: t,
        toks,
        at: 0,
        depth: 0,
    };
    let e = p.ternary()?;
    if p.peek().kind != Tok::End {
        let found = p.peek().text.clone();
        return p.fail(&format!("unexpected character '{found}'"));
    }
    // Left-associative chains (`1+1+...`) nest the tree without nesting the parser.
    if tree_deeper_than(&e, MAX_DEPTH) {
        return Err(ExprError::new(format!(
            "expression nested too deeply (depth > {MAX_DEPTH})"
        )));
    }
    Ok(e)
}

/// True when the tree below `root` is deeper than `max` levels (iterative walk).
fn tree_deeper_than(root: &ExprPtr, max: usize) -> bool {
    let mut stack: Vec<(&ExprPtr, usize)> = vec![(root, 1)];
    while let Some((n, depth)) = stack.pop() {
        if depth > max {
            return true;
        }
        stack.extend(n.args.iter().map(|a| (a, depth + 1)));
    }
    false
}
