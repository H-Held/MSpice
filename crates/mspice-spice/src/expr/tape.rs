// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Flat tape: postfix code with a constant pool, control references, common
//! subexpression registers and time breakpoints.

use std::collections::HashMap;

use super::eval::evaluate;
use super::func::find_func;
use super::tree::{fold, op_of, ExprError, ExprKind, ExprNode, ExprPtr};

/// Maximum stack depth of a tape (fixed-size stack in [`evaluate`]).
pub const TAPE_MAX_STACK: usize = 64;
/// Maximum number of common-subexpression registers of a tape.
pub const TAPE_MAX_REGISTERS: usize = 64;

/// Opcodes of the tape (postfix, fixed stack). Operands are read from the top of stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpCode {
    /// Push `constants[arg]`.
    Const,
    /// Push `controls[arg]`.
    Control,
    /// Push register `arg` (common subexpression).
    Load,
    /// Copy top of stack into register `arg` (no pop).
    Store,
    /// Negate.
    Neg,
    /// Logical not (1 for 0, else 0).
    Not,
    /// Addition.
    Add,
    /// Subtraction.
    Sub,
    /// Multiplication.
    Mul,
    /// Division.
    Div,
    /// `<` (1 or 0).
    Lt,
    /// `<=`.
    Le,
    /// `>`.
    Gt,
    /// `>=`.
    Ge,
    /// `==`.
    Eq,
    /// `!=`.
    Ne,
    /// `&&` on values (1 or 0).
    And,
    /// `||` on values (1 or 0).
    Or,
    /// `c a b -> c != 0 ? a : b`.
    Select,
    /// `|a|^b`.
    Pow,
    /// `|a|^constants[arg]`.
    PowC,
    /// `sign(a)|a|^b`.
    Pwr,
    /// `sign(a)|a|^constants[arg]`.
    PwrC,
    /// `a*a` (replaces `PowC` with exponent 2; same value and derivative).
    Sqr,
    /// Smaller of two (`b < a ? b : a`).
    Min,
    /// Larger of two (`a < b ? b : a`).
    Max,
    /// Absolute value.
    Abs,
    /// Square root.
    Sqrt,
    /// Exponential.
    Exp,
    /// Natural logarithm.
    Ln,
    /// Base-10 logarithm.
    Log10,
    /// Hyperbolic tangent.
    Tanh,
    /// Sine.
    Sin,
    /// Cosine.
    Cos,
    /// Tangent.
    Tan,
    /// Arc tangent.
    Atan,
    /// Hyperbolic sine.
    Sinh,
    /// Hyperbolic cosine.
    Cosh,
    /// Floor.
    Floor,
    /// Ceiling.
    Ceil,
    /// Unit step `u(x)` (0.5 at 0).
    Step,
    /// Sign: 1, -1 or 0.
    Sgn,
    /// `x > 0 ? x : 0`.
    Uramp,
    /// `x lo hi -> clamp(x, lo, hi)`.
    Limit,
}

/// One tape instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instr {
    /// Operation.
    pub op: OpCode,
    /// Operand index (constant, control, register) where the opcode uses one.
    pub arg: u32,
}

/// Kind of a control value read by a tape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    /// Voltage of a node.
    Node,
    /// Current of a device.
    Current,
    /// Simulation time.
    Time,
}

/// Control quantity read by a tape (`controls[k]` is the value passed for it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlRef {
    /// Kind of control.
    pub kind: ControlKind,
    /// Node or device name; empty for time.
    pub name: String,
}

/// Compiled expression: postfix code, constants, controls and time breakpoints.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tape {
    /// Instructions in execution order.
    pub code: Vec<Instr>,
    /// Constant pool.
    pub constants: Vec<f64>,
    /// Controls in order of first appearance (unique).
    pub controls: Vec<ControlRef>,
    /// Sorted, unique times where the expression changes behaviour (`c` of `u(time-c)`,
    /// `time > c`, ...).
    pub breakpoints: Vec<f64>,
    /// Largest stack depth used by [`evaluate`].
    pub max_stack: usize,
    /// Number of common-subexpression registers used.
    pub registers: usize,
}

impl Tape {
    /// Control names in the form the circuit expects: nodes by name, time as `#T`,
    /// currents as `i(<device>)` (the caller maps them to `#I<n>`).
    ///
    /// ```
    /// use mspice_spice::expr::{compile, parse_expression, resolve, CompileOptions, Resolver};
    /// let e = resolve(&parse_expression("u(time-4m)*v(a)").unwrap(), &Resolver::default()).unwrap();
    /// let t = compile(&e, &CompileOptions::default()).unwrap();
    /// assert_eq!(t.control_names(), vec!["#T".to_owned(), "a".to_owned()]);
    /// ```
    pub fn control_names(&self) -> Vec<String> {
        self.controls
            .iter()
            .map(|c| match c.kind {
                ControlKind::Node => c.name.clone(),
                ControlKind::Time => "#T".to_owned(),
                ControlKind::Current => format!("i({})", c.name),
            })
            .collect()
    }
}

/// Options of [`compile`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompileOptions {
    /// ngspice option `ngbehavior=psa`: `pwr(x,y) = |x|^y` (default: `sign(x)|x|^y`).
    pub psa: bool,
}

/// Evaluate one operation on constant arguments with the tape semantics.
pub(crate) fn apply_constant(op: OpCode, args: &[f64]) -> f64 {
    let mut t = Tape::default();
    for (k, &a) in args.iter().enumerate() {
        t.constants.push(a);
        t.code.push(Instr {
            op: OpCode::Const,
            arg: k as u32,
        });
    }
    t.code.push(Instr { op, arg: 0 });
    evaluate::<f64>(&t, &[])
}

/// Affine form `a*time + b` of `e`, or `None` when it is not affine in time.
fn affine_time(e: &ExprPtr) -> Option<(f64, f64)> {
    match &e.kind {
        ExprKind::Number(v) => Some((0.0, *v)),
        ExprKind::Time => Some((1.0, 0.0)),
        ExprKind::Unary(op) => {
            let (a, b) = affine_time(&e.args[0])?;
            Some(if *op == "-" { (-a, -b) } else { (a, b) })
        }
        ExprKind::Binary(op) => {
            let (ax, bx) = affine_time(&e.args[0])?;
            let (ay, by) = affine_time(&e.args[1])?;
            match *op {
                "+" => Some((ax + ay, bx + by)),
                "-" => Some((ax - ay, bx - by)),
                "*" if ax == 0.0 => Some((bx * ay, bx * by)),
                "*" if ay == 0.0 => Some((by * ax, by * bx)),
                "/" if ay == 0.0 && by != 0.0 => Some((ax / by, bx / by)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Compile a resolved tree to a tape. Constants are folded first; repeated subtrees
/// are computed once and kept in registers.
///
/// ```
/// use mspice_spice::expr::{compile, evaluate, parse_expression, resolve, CompileOptions, Resolver};
/// let e = resolve(&parse_expression("v(a)*v(a)+1").unwrap(), &Resolver::default()).unwrap();
/// let t = compile(&e, &CompileOptions::default()).unwrap();
/// assert_eq!(evaluate::<f64>(&t, &[3.0]), 10.0);
/// ```
///
/// # Errors
/// Unknown function or name left in the tree, or the stack or register limit exceeded.
pub fn compile(e: &ExprPtr, opt: &CompileOptions) -> Result<Tape, ExprError> {
    let root = fold(e)?;
    let mut c = Compiler {
        t: Tape::default(),
        opt: *opt,
        keys: HashMap::new(),
        uses: HashMap::new(),
        reg: HashMap::new(),
        depth: 0,
    };
    c.count(&root);
    c.emit(&root)?;
    let mut t = c.t;
    t.breakpoints
        .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    t.breakpoints.dedup();
    Ok(t)
}

struct Compiler {
    t: Tape,
    opt: CompileOptions,
    /// Canonical text per node (memoised by node address; nodes outlive the compile).
    keys: HashMap<usize, String>,
    uses: HashMap<String, usize>,
    reg: HashMap<String, usize>,
    depth: isize,
}

impl Compiler {
    fn key(&mut self, e: &ExprPtr) -> String {
        let addr = std::sync::Arc::as_ptr(e) as usize;
        if let Some(k) = self.keys.get(&addr) {
            return k.clone();
        }
        let k = super::tree::to_string(e);
        self.keys.insert(addr, k.clone());
        k
    }

    /// Count the occurrences of each non-leaf subtree.
    fn count(&mut self, e: &ExprPtr) {
        if e.args.is_empty() {
            return;
        }
        let k = self.key(e);
        let n = self.uses.entry(k).or_insert(0);
        *n += 1;
        if *n > 1 {
            return; // children were counted with the first occurrence
        }
        for a in &e.args {
            self.count(a);
        }
    }

    fn push(&mut self, op: OpCode, arg: u32, delta: isize) -> Result<(), ExprError> {
        self.t.code.push(Instr { op, arg });
        self.depth += delta;
        self.t.max_stack = self.t.max_stack.max(self.depth.max(0) as usize);
        if self.t.max_stack > TAPE_MAX_STACK {
            return Err(ExprError::new(format!(
                "expression nested too deeply (stack > {TAPE_MAX_STACK})"
            )));
        }
        Ok(())
    }

    /// Index of a constant (equal values with equal sign are shared).
    fn constant(&mut self, v: f64) -> u32 {
        let found = self
            .t
            .constants
            .iter()
            .position(|c| *c == v && c.is_sign_negative() == v.is_sign_negative());
        match found {
            Some(k) => k as u32,
            None => {
                self.t.constants.push(v);
                (self.t.constants.len() - 1) as u32
            }
        }
    }

    /// Index of a control (deduplicated, order of first appearance).
    fn control(&mut self, kind: ControlKind, name: &str) -> u32 {
        let found = self
            .t
            .controls
            .iter()
            .position(|c| c.kind == kind && c.name == name);
        match found {
            Some(k) => k as u32,
            None => {
                self.t.controls.push(ControlRef {
                    kind,
                    name: name.to_owned(),
                });
                (self.t.controls.len() - 1) as u32
            }
        }
    }

    /// Record a breakpoint if `e` is affine in time with a non-zero slope.
    fn breakpoint_from(&mut self, e: &ExprPtr) {
        if let Some((a, b)) = affine_time(e) {
            if a != 0.0 {
                self.t.breakpoints.push(-b / a);
            }
        }
    }

    /// Power with constant exponent `c` on the top of stack; `|x|^2` becomes `Sqr`.
    fn pow_const(&mut self, op: OpCode, c: f64) -> Result<(), ExprError> {
        if op == OpCode::PowC && c == 2.0 {
            self.push(OpCode::Sqr, 0, 0)
        } else {
            let k = self.constant(c);
            self.push(op, k, 0)
        }
    }

    /// Emit code for `e` in post-order, reusing registers for repeated subtrees.
    fn emit(&mut self, e: &ExprPtr) -> Result<(), ExprError> {
        if !e.args.is_empty() {
            let k = self.key(e);
            if let Some(&r) = self.reg.get(&k) {
                return self.push(OpCode::Load, r as u32, 1);
            }
        }
        match &e.kind {
            ExprKind::Number(v) => {
                let k = self.constant(*v);
                return self.push(OpCode::Const, k, 1);
            }
            ExprKind::Time => {
                let k = self.control(ControlKind::Time, "");
                return self.push(OpCode::Control, k, 1);
            }
            ExprKind::Voltage { name, name2 } => {
                let k = self.control(ControlKind::Node, name);
                self.push(OpCode::Control, k, 1)?;
                if let Some(n2) = name2 {
                    let k2 = self.control(ControlKind::Node, n2);
                    self.push(OpCode::Control, k2, 1)?;
                    self.push(OpCode::Sub, 0, -1)?;
                }
                return Ok(());
            }
            ExprKind::Current(name) => {
                let k = self.control(ControlKind::Current, name);
                return self.push(OpCode::Control, k, 1);
            }
            ExprKind::Name(name) => {
                return Err(ExprError::new(format!("unresolved name '{name}'")));
            }
            ExprKind::Unary(op) => {
                self.emit(&e.args[0])?;
                if *op != "+" {
                    self.push(op_code(e)?, 0, 0)?;
                }
            }
            ExprKind::Binary(_) => {
                let op = op_code(e)?;
                if matches!(op, OpCode::Lt | OpCode::Le | OpCode::Gt | OpCode::Ge) {
                    let diff = ExprNode {
                        kind: ExprKind::Binary("-"),
                        args: e.args.clone(),
                    };
                    self.breakpoint_from(&std::sync::Arc::new(diff));
                }
                if op == OpCode::Pow {
                    if let ExprKind::Number(c) = e.args[1].kind {
                        self.emit(&e.args[0])?;
                        return self.pow_const(OpCode::PowC, c).and_then(|()| self.store(e));
                    }
                }
                self.emit(&e.args[0])?;
                self.emit(&e.args[1])?;
                self.push(op, 0, -1)?;
            }
            ExprKind::Ternary => {
                for a in &e.args {
                    self.emit(a)?;
                }
                self.push(OpCode::Select, 0, -2)?;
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
                if matches!(f.op, OpCode::Step | OpCode::Uramp) {
                    self.breakpoint_from(&e.args[0]);
                }
                // ngbehavior=psa: pwr() equals pow().
                let fop = if f.op == OpCode::Pwr && self.opt.psa {
                    OpCode::Pow
                } else {
                    f.op
                };
                if matches!(fop, OpCode::Pow | OpCode::Pwr) {
                    if let ExprKind::Number(c) = e.args[1].kind {
                        self.emit(&e.args[0])?;
                        let pc = if fop == OpCode::Pow {
                            OpCode::PowC
                        } else {
                            OpCode::PwrC
                        };
                        return self.pow_const(pc, c).and_then(|()| self.store(e));
                    }
                }
                for a in &e.args {
                    self.emit(a)?;
                }
                let delta = 1 - e.args.len() as isize;
                self.push(fop, 0, delta)?;
            }
        }
        self.store(e)
    }

    /// Store the value of a repeated subtree in a register (if it has one and a
    /// register is free; otherwise later occurrences are recomputed).
    fn store(&mut self, e: &ExprPtr) -> Result<(), ExprError> {
        let k = self.key(e);
        if self.uses.get(&k).copied().unwrap_or(0) > 1 {
            let r = self.reg.len();
            if r >= TAPE_MAX_REGISTERS {
                return Ok(());
            }
            self.reg.insert(k, r);
            self.t.registers = r + 1;
            self.push(OpCode::Store, r as u32, 0)?;
        }
        Ok(())
    }
}

/// Opcode of an operator node, for emit.
fn op_code(e: &ExprNode) -> Result<OpCode, ExprError> {
    op_of(e).ok_or_else(|| ExprError::new("internal: operator without opcode"))
}
