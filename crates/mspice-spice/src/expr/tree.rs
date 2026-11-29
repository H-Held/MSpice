// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Expression syntax tree, name resolution and constant folding.

use std::fmt;
use std::sync::Arc;

use super::func::find_func;
use super::tape::{apply_constant, compile, CompileOptions, OpCode};

/// Error in an expression (syntax, unknown names or functions, limits).
///
/// The message is the diagnostic text of the C++ reference, for example
/// `unknown function 'foo'`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprError {
    message: String,
}

impl ExprError {
    /// Error with message `msg`.
    pub fn new(msg: impl Into<String>) -> Self {
        Self {
            message: msg.into(),
        }
    }
    /// Diagnostic text.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ExprError {}

/// Kind of a tree node with its payload.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Constant.
    Number(f64),
    /// Bare identifier (parameter, `time`, `pi`, `temper` before resolve).
    Name(String),
    /// Simulation time.
    Time,
    /// `v(name)` or `v(name, name2)`.
    Voltage {
        /// First node.
        name: String,
        /// Second node of `v(a,b)`.
        name2: Option<String>,
    },
    /// `i(name)`: current of a voltage source, inductor or B-V source.
    Current(String),
    /// Unary operator `-`, `+` or `!` applied to `args[0]`.
    Unary(&'static str),
    /// Binary operator applied to `args[0]` and `args[1]`.
    Binary(&'static str),
    /// `args[0] ? args[1] : args[2]`.
    Ternary,
    /// Function call with `args`.
    Call(String),
}

/// Node of the expression tree (immutable once built).
#[derive(Debug, Clone, PartialEq)]
pub struct ExprNode {
    /// Kind and payload.
    pub kind: ExprKind,
    /// Operands or call arguments.
    pub args: Vec<ExprPtr>,
}

impl Drop for ExprNode {
    /// Drops the subtree without recursion: a long chain (`1+1+...`) is a deep tree, and
    /// discarding it (for example after a depth error) must not exhaust the stack.
    fn drop(&mut self) {
        let mut pending: Vec<ExprPtr> = std::mem::take(&mut self.args);
        while let Some(child) = pending.pop() {
            if let Ok(mut node) = Arc::try_unwrap(child) {
                pending.append(&mut node.args);
            }
        }
    }
}

/// Shared expression tree.
pub type ExprPtr = Arc<ExprNode>;

pub(crate) fn node(kind: ExprKind, args: Vec<ExprPtr>) -> ExprPtr {
    Arc::new(ExprNode { kind, args })
}

pub(crate) fn number(v: f64) -> ExprPtr {
    node(ExprKind::Number(v), Vec::new())
}

fn with_args(e: &ExprPtr, args: Vec<ExprPtr>) -> ExprPtr {
    node(e.kind.clone(), args)
}

/// Parameter lookup callback.
pub type ParamFn<'a> = Box<dyn Fn(&str) -> Option<f64> + 'a>;
/// Node or device renaming callback.
pub type NameFn<'a> = Box<dyn Fn(&str) -> String + 'a>;

/// Name resolution callbacks of [`resolve`]. Missing callbacks keep names unchanged.
#[derive(Default)]
pub struct Resolver<'a> {
    /// Value of a parameter, `None` when unknown.
    pub param: Option<ParamFn<'a>>,
    /// Flattened node name for a local node name (`v(...)`).
    pub node: Option<NameFn<'a>>,
    /// Flattened device name for a local device name (`i(...)`).
    pub device: Option<NameFn<'a>>,
    /// `true`: `v()`, `i()` and `time` are errors (parameter expressions).
    pub constant_only: bool,
}

/// Replace parameters by constants, `pi` and `temper` by numbers, `time` by
/// [`ExprKind::Time`], and rename nodes and devices. The input is not modified.
///
/// ```
/// use mspice_spice::expr::{parse_expression, resolve, to_string, Resolver};
/// let r = Resolver {
///     param: Some(Box::new(|n: &str| (n == "rbase").then_some(1000.0))),
///     ..Default::default()
/// };
/// let e = resolve(&parse_expression("v(a)*rbase").unwrap(), &r).unwrap();
/// assert_eq!(to_string(&e), "(v(a) * 1000)");
/// ```
///
/// # Errors
/// Unknown names or functions, wrong argument counts and, with
/// [`Resolver::constant_only`], `v()`, `i()` and `time`.
pub fn resolve(e: &ExprPtr, r: &Resolver<'_>) -> Result<ExprPtr, ExprError> {
    match &e.kind {
        ExprKind::Number(_) => Ok(e.clone()),
        ExprKind::Time => {
            if r.constant_only {
                return Err(ExprError::new("'time' in a parameter expression"));
            }
            Ok(e.clone())
        }
        ExprKind::Name(name) => {
            if let Some(v) = r.param.as_ref().and_then(|p| p(name)) {
                return Ok(number(v));
            }
            if name == "time" {
                if r.constant_only {
                    return Err(ExprError::new("'time' in a parameter expression"));
                }
                return Ok(node(ExprKind::Time, Vec::new()));
            }
            if name == "pi" {
                return Ok(number(std::f64::consts::PI));
            }
            if name == "temper" {
                return Ok(number(27.0));
            }
            Err(ExprError::new(format!("unknown name '{name}'")))
        }
        ExprKind::Voltage { name, name2 } => {
            if r.constant_only {
                return Err(ExprError::new(format!(
                    "v({name}) in a parameter expression"
                )));
            }
            let kind = match &r.node {
                Some(f) => ExprKind::Voltage {
                    name: f(name.as_str()),
                    name2: name2.as_ref().map(|n2| f(n2.as_str())),
                },
                None => e.kind.clone(),
            };
            Ok(node(kind, Vec::new()))
        }
        ExprKind::Current(name) => {
            if r.constant_only {
                return Err(ExprError::new(format!(
                    "i({name}) in a parameter expression"
                )));
            }
            let kind = match &r.device {
                Some(f) => ExprKind::Current(f(name.as_str())),
                None => e.kind.clone(),
            };
            Ok(node(kind, Vec::new()))
        }
        ExprKind::Call(name) => {
            let f = find_func(name)
                .ok_or_else(|| ExprError::new(format!("unknown function '{name}'")))?;
            if e.args.len() != f.arity {
                return Err(ExprError::new(format!(
                    "function '{name}' expects {} argument(s), got {}",
                    f.arity,
                    e.args.len()
                )));
            }
            resolve_args(e, r)
        }
        ExprKind::Unary(_) | ExprKind::Binary(_) | ExprKind::Ternary => resolve_args(e, r),
    }
}

fn resolve_args(e: &ExprPtr, r: &Resolver<'_>) -> Result<ExprPtr, ExprError> {
    let args = e
        .args
        .iter()
        .map(|a| resolve(a, r))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(with_args(e, args))
}

/// Opcode of a unary or binary operator node. Unary `+` has no opcode (dropped by fold).
pub(crate) fn op_of(e: &ExprNode) -> Option<OpCode> {
    match e.kind {
        ExprKind::Unary(op) => Some(if op == "-" { OpCode::Neg } else { OpCode::Not }),
        ExprKind::Binary(op) => Some(match op {
            "+" => OpCode::Add,
            "-" => OpCode::Sub,
            "*" => OpCode::Mul,
            "/" => OpCode::Div,
            "**" => OpCode::Pow,
            "==" => OpCode::Eq,
            "!=" => OpCode::Ne,
            "<" => OpCode::Lt,
            "<=" => OpCode::Le,
            ">" => OpCode::Gt,
            ">=" => OpCode::Ge,
            "&&" => OpCode::And,
            "||" => OpCode::Or,
            _ => return None,
        }),
        _ => None,
    }
}

/// Constant folding: every subtree without voltages, currents and time becomes a number.
/// `pwr()` with a negative constant base is left for [`compile`] (psa option).
///
/// ```
/// use mspice_spice::expr::{fold, parse_expression, resolve, ExprKind, Resolver};
/// let e = resolve(&parse_expression("2*(3+4)").unwrap(), &Resolver::default()).unwrap();
/// assert_eq!(fold(&e).unwrap().kind, ExprKind::Number(14.0));
/// ```
///
/// # Errors
/// Only for trees that were not resolved: unknown function, or a wrong argument count
/// (the same checks as [`resolve`], so that folding never evaluates a short argument list).
pub fn fold(e: &ExprPtr) -> Result<ExprPtr, ExprError> {
    if let ExprKind::Call(name) = &e.kind {
        let f =
            find_func(name).ok_or_else(|| ExprError::new(format!("unknown function '{name}'")))?;
        if e.args.len() != f.arity {
            return Err(ExprError::new(format!(
                "function '{name}' expects {} argument(s), got {}",
                f.arity,
                e.args.len()
            )));
        }
    }
    if e.args.is_empty() {
        return Ok(e.clone());
    }
    let args = e.args.iter().map(fold).collect::<Result<Vec<_>, _>>()?;
    let all_const = args.iter().all(|a| matches!(a.kind, ExprKind::Number(_)));
    if let (ExprKind::Ternary, ExprKind::Number(c)) = (&e.kind, &args[0].kind) {
        return Ok(if *c != 0.0 {
            args[1].clone()
        } else {
            args[2].clone()
        });
    }
    if matches!(e.kind, ExprKind::Unary("+")) {
        return Ok(args[0].clone());
    }
    let pwr_negative = matches!(&e.kind, ExprKind::Call(n) if n == "pwr")
        && all_const
        && matches!(args[0].kind, ExprKind::Number(v) if v < 0.0);
    if !all_const || pwr_negative {
        return Ok(with_args(e, args));
    }
    let values: Vec<f64> = args
        .iter()
        .map(|a| match a.kind {
            ExprKind::Number(v) => v,
            _ => f64::NAN,
        })
        .collect();
    let op = match &e.kind {
        ExprKind::Call(name) => find_func(name)
            .map(|f| f.op)
            .ok_or_else(|| ExprError::new(format!("unknown function '{name}'")))?,
        ExprKind::Ternary => OpCode::Select,
        _ => op_of(e).ok_or_else(|| ExprError::new("internal: operator without opcode"))?,
    };
    Ok(number(apply_constant(op, &values)))
}

/// Value of a constant tree (after [`resolve`]).
///
/// # Errors
/// [`ExprError`] when the tree still contains voltages, currents or time.
pub fn evaluate_constant(e: &ExprPtr) -> Result<f64, ExprError> {
    let f = fold(e)?;
    if let ExprKind::Number(v) = f.kind {
        return Ok(v);
    }
    let t = compile(&f, &CompileOptions::default())?;
    if !t.controls.is_empty() {
        return Err(ExprError::new(format!(
            "expression is not constant: {}",
            to_string(e)
        )));
    }
    Ok(super::eval::evaluate::<f64>(&t, &[]))
}

/// Human-readable, fully parenthesised form of a tree (reports and tests).
///
/// ```
/// use mspice_spice::expr::{parse_expression, to_string};
/// let e = parse_expression("v(pi,n)*v(0)").unwrap();
/// assert_eq!(to_string(&e), "(v(pi,n) * v(0))");
/// ```
pub fn to_string(e: &ExprPtr) -> String {
    match &e.kind {
        ExprKind::Number(v) => super::format::fmt_g17(*v),
        ExprKind::Name(n) => n.clone(),
        ExprKind::Time => "time".to_owned(),
        ExprKind::Voltage { name, name2 } => match name2 {
            Some(n2) => format!("v({name},{n2})"),
            None => format!("v({name})"),
        },
        ExprKind::Current(n) => format!("i({n})"),
        ExprKind::Unary(op) => format!("({op}{})", to_string(&e.args[0])),
        ExprKind::Binary(op) => {
            format!("({} {op} {})", to_string(&e.args[0]), to_string(&e.args[1]))
        }
        ExprKind::Ternary => format!(
            "({} ? {} : {})",
            to_string(&e.args[0]),
            to_string(&e.args[1]),
            to_string(&e.args[2])
        ),
        ExprKind::Call(name) => {
            let parts: Vec<String> = e.args.iter().map(to_string).collect();
            format!("{name}({})", parts.join(", "))
        }
    }
}
