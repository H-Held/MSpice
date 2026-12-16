// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Time loop of a compiled circuit: the predictor branch of the general transient, the step
//! doubling of its first points and the operating point, with the same rules and constants.

#![allow(unsafe_code)] // memory shared with the other cores, see `team`

use super::lu::{ITER, PREP, STEP};
use super::team::{Frame, Job, Part, Places, Team};
use super::{Check, Compiled, Formula, Stop, CA, GOP};
use crate::error::Error;
use crate::sim::circuit::device::NEWTON_STEP_LIMIT;
use crate::sim::circuit::transient::{
    behaviour, eval_with_gradient, partial, start_solution, Rows, Scratch, NO_OPERATING_POINT,
};
use crate::sim::circuit::{SimResult, Waveform};
use crate::sim::linear_solver::{LinearBackend, LinearSolver};
use crate::sim::sparse_lu::PIVOT_MIN;

/// Newton iterations per step of the operating point.
const OP_NEWTON_MAX: usize = 200;
/// Largest residual of a row, relative to the sum of its summands. Above it the solution is
/// computed again with a pivot search.
const RESIDUAL_MAX: f64 = 1e-9;

/// Next event of a waveform. [`Waveform::next_event`] may name a later event when it is asked
/// within its tolerance before the end of a period, so a value is kept only after two different
/// times gave it.
#[derive(Clone, Copy)]
struct NextEvent {
    at: f64,
    asked: f64,
    sure: bool,
}

impl Default for NextEvent {
    fn default() -> Self {
        Self {
            at: f64::NEG_INFINITY,
            asked: f64::NEG_INFINITY,
            sure: false,
        }
    }
}

impl NextEvent {
    fn after(&mut self, wave: &Waveform, t: f64) -> f64 {
        let near = t + 1e-12 * max(1.0, t) >= self.at;
        if !self.sure || near || wave.special.is_some() {
            let at = wave.next_event(t);
            self.sure = !near && at == self.at && t > self.asked;
            self.at = at;
            self.asked = t;
        }
        self.at
    }
}

/// One time point; vectors of unknowns have ground at 0.
#[derive(Clone)]
struct State {
    t: f64,
    /// The last two step sizes.
    h: f64,
    h2: f64,
    steps: u64,
    smooth: u32,
    restart: bool,
    x: Vec<f64>,
    x2: Vec<f64>,
    x3: Vec<f64>,
    cap_current: Vec<f64>,
    charge: Vec<f64>,
    charge_current: Vec<f64>,
    on: Vec<bool>,
}

type Work<'a> = dyn Fn(Job, &mut Part, &Frame) + Sync + 'a;

/// The other cores, seen from the leader.
struct Crew<'a> {
    team: &'a Team,
    own: &'a mut Part,
    work: &'a Work<'a>,
    middle: [Option<super::code::Program>; 4],
    /// Programs large enough to be shared.
    shared: [bool; 4],
}

impl Crew<'_> {
    fn all(&mut self, job: Job, frame: Frame, meanwhile: impl FnOnce()) {
        self.team.all(job, frame, self.own, self.work, meanwhile);
    }
}

/// Job inputs that stay the same for a whole time step.
fn frame(c: &mut Compiled<'_>, x: &[f64], ca: f64, trap: f64) -> Frame {
    Frame {
        memory: c.memory.as_mut_ptr(),
        length: c.memory.len(),
        x: x.as_ptr(),
        x_len: x.len(),
        ca,
        trap,
        q0: std::ptr::null(),
        iq0: std::ptr::null(),
        q: std::ptr::null_mut(),
        iq: std::ptr::null_mut(),
    }
}

fn run_program(c: &mut Compiled<'_>, crew: &mut Option<Crew<'_>>, level: usize) {
    match crew {
        Some(crew) if crew.shared[level] => {
            let f = frame(c, &[], 0.0, 0.0);
            crew.all(Job::First(level), f, || {});
            if let Some(p) = &crew.middle[level] {
                p.run(&mut c.memory);
            }
            let f = frame(c, &[], 0.0, 0.0);
            crew.all(Job::Last(level), f, || {});
        }
        _ => c.programs[level].run(&mut c.memory),
    }
}

/// Run `c`, on several cores if it was planned for them.
pub(super) fn run(
    mut c: Compiled<'_>,
    result: &mut SimResult,
    rows: &mut Rows<'_>,
) -> Result<(), Stop> {
    let Some(plan) = c.team.take() else {
        return Sim::new(c).run(result, rows);
    };
    let mut parts = plan.parts;
    let (ne, nm, _) = c.devices.counts();
    let at = Places {
        g: c.at[1],
        j: c.at[2],
        x: c.at[3],
        n: c.n,
        ne,
        nm,
    };
    let team = Team::new(parts.len());
    let check = c.check.clone();
    let exact = move |rows: std::ops::Range<usize>, f: &Frame| {
        // SAFETY: nobody writes the memory while residuals are computed.
        let m = unsafe { std::slice::from_raw_parts(f.memory, f.length) };
        residual_holds(&check, rows, m)
    };
    let work = |job: Job, p: &mut Part, f: &Frame| team.work(job, p, f, &at, &exact);
    let shared = [false, plan.pays[PREP], plan.pays[STEP], true];
    team.run(&mut parts, &work, |own| {
        let mut sim = Sim::new(c);
        sim.crew = Some(Crew {
            team: &team,
            own,
            work: &work,
            middle: plan.middle,
            shared,
        });
        sim.run(result, rows)
    })
}

/// Rows `rows` of the equations hold at the solution in the memory `m`, relative to the size
/// of each row, and no coefficient is so large that the general solver calls the matrix
/// singular.
fn residual_holds(c: &Check, rows: std::ops::Range<usize>, m: &[f64]) -> bool {
    let x = &m[c.x..];
    let (mut i, mut k) = match rows.start {
        0 => (0, 0),
        r => (c.rows[r - 1].0 as usize, c.rows[r - 1].1 as usize),
    };
    let mut largest = 0.0_f64;
    let mut missed = false;
    for &(matrix, rhs) in &c.rows[rows] {
        let (matrix, rhs) = (matrix as usize, rhs as usize);
        let (mut sum, mut size) = (0.0, 1e-30);
        for &(v, s, _) in &c.rhs[k..rhs] {
            let v = v * m[s as usize];
            sum += v;
            size += v.abs();
        }
        for &(v, s, col) in &c.matrix[i..matrix] {
            let a = v * m[s as usize];
            largest = max(largest, a.abs());
            let v = a * x[col as usize];
            sum -= v;
            size += v.abs();
        }
        (i, k) = (matrix, rhs);
        // NaN counts as missed.
        let holds = sum.abs() <= RESIDUAL_MAX * size;
        missed |= !holds;
    }
    !missed && largest < 1.0 / PIVOT_MIN
}

struct Sim<'a> {
    c: Compiled<'a>,
    crew: Option<Crew<'a>>,
    /// Newton start and solution, ground first.
    guess: Vec<f64>,
    solved: Vec<f64>,
    /// `2/h` or `1/h` and operating point, then the switches, the factors belong to.
    prepared: Option<(f64, bool)>,
    prepared_on: Vec<bool>,
    /// The factors have not been checked yet.
    unchecked: bool,
    /// The fixed pivot order does not hold for these factors.
    unstable: bool,
    pivoting: LinearSolver,
    scratch: Scratch,
    events: Vec<NextEvent>,
    iterations: u32,
    pivoted: u32,
}

fn max(a: f64, b: f64) -> f64 {
    if b > a {
        b
    } else {
        a
    }
}

fn min(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}

/// Derivatives and companion current of a behavioural source at `x` (ground first).
fn linearise(
    f: &Formula<'_>,
    x: &[f64],
    t: f64,
    mut put: impl FnMut(usize, f64),
    scratch: &mut Scratch,
) {
    scratch.values.clear();
    let value = |c: &Option<usize>| c.map_or(t, |k| x[k]);
    scratch.values.extend(f.controls.iter().map(value));
    let function = behaviour(f.device);
    let gradient = f.device.fg.as_ref();
    let f0 = eval_with_gradient(&mut scratch.values, function, gradient, &mut scratch.grad);
    let mut total = 0.0;
    for (k, control) in f.controls.iter().enumerate() {
        // Ground and time have no column.
        if control.unwrap_or(0) == 0 {
            continue;
        }
        let g = partial(scratch, gradient.is_some(), k, function, f0);
        put(f.g + k, g);
        total += g * scratch.values[k];
    }
    put(f.j, total - f0);
}

impl<'a> Sim<'a> {
    fn new(c: Compiled<'a>) -> Self {
        Self {
            crew: None,
            guess: vec![0.0; c.n + 1],
            solved: vec![0.0; c.n + 1],
            prepared: None,
            prepared_on: vec![false; c.switches.len()],
            unchecked: true,
            unstable: false,
            scratch: Scratch::default(),
            pivoting: LinearSolver::new(),
            events: vec![NextEvent::default(); c.sources.len()],
            iterations: 0,
            pivoted: 0,
            c,
        }
    }

    /// The solution in the memory satisfies every equation.
    fn exact(&mut self) -> bool {
        if let Some(crew) = &mut self.crew {
            let f = frame(&mut self.c, &[], 0.0, 0.0);
            crew.all(Job::Exact, f, || {});
            return crew.team.exact();
        }
        residual_holds(&self.c.check, 0..self.c.n, &self.c.memory)
    }

    /// Solve the current system again with a pivot search (the fixed order did not hold).
    fn solve_with_pivoting(&mut self) -> bool {
        self.pivoted += 1;
        let (n, m) = (self.c.n, &mut self.c.memory);
        let mut values = Vec::with_capacity(self.c.positions.len());
        let mut x = vec![0.0; n];
        let (mut i, mut k) = (0, 0);
        for (x, &(matrix, rhs)) in x.iter_mut().zip(&self.c.check.rows) {
            let (matrix, rhs) = (matrix as usize, rhs as usize);
            let mut last = None;
            for &(v, s, col) in &self.c.check.matrix[i..matrix] {
                if last != Some(col) {
                    values.push(0.0);
                    last = Some(col);
                }
                if let Some(sum) = values.last_mut() {
                    *sum += v * m[s as usize];
                }
            }
            *x = self.c.check.rhs[k..rhs]
                .iter()
                .map(|r| r.0 * m[r.1 as usize])
                .sum();
            (i, k) = (matrix, rhs);
        }
        let at = &self.c.positions;
        let factored = self
            .pivoting
            .factor_entries(&values, at, n, LinearBackend::Auto);
        if factored.is_err() || self.pivoting.solve_in_place(&mut x).is_err() {
            return false;
        }
        let at = self.c.at[3];
        m[at..at + n].copy_from_slice(&x);
        x.iter().all(|v| v.is_finite())
    }

    /// Make the solution in the memory hold: with `check` verify it, and solve again with a
    /// pivot search when the fixed order is not good enough. `false`: no solution.
    fn solution_holds(&mut self, check: bool) -> bool {
        if check && !self.unstable {
            self.unstable = !self.exact();
            self.unchecked = false;
        }
        !self.unstable || self.solve_with_pivoting()
    }

    /// Extrapolated or last solution as Newton start.
    fn start(&mut self, input: &State, h: f64, extrapolate: bool) {
        if extrapolate {
            let f = h / input.h;
            for ((g, &x), &x2) in self.guess.iter_mut().zip(&input.x).zip(&input.x2) {
                *g = x + f * (x - x2);
            }
        } else {
            self.guess.copy_from_slice(&input.x);
        }
    }

    /// Factors for `ca` and the switches of `input`, then everything fixed for this step.
    fn prepare(&mut self, input: &State, h: f64, ca: f64, trap: f64, t: f64, frozen: bool) {
        let c = &mut self.c;
        if self.prepared != Some((ca, frozen)) || self.prepared_on != input.on {
            c.memory[CA as usize] = ca;
            c.memory[GOP as usize] = if frozen { 1e-12 } else { 0.0 };
            for (k, (s, &on)) in c.switches.iter().zip(&input.on).enumerate() {
                c.memory[c.at[0] + k] = s.siemens[usize::from(on)];
            }
            // Operations in the order of the general solver: the same last digits.
            let factor = if trap > 0.0 { 2.0 } else { 1.0 };
            for cap in &c.caps {
                c.memory[cap.g] = factor * cap.farads / h;
            }
            run_program(c, &mut self.crew, PREP);
            self.prepared = Some((ca, frozen));
            self.prepared_on.copy_from_slice(&input.on);
            self.unchecked = true;
            self.unstable = false;
        }
        for (cap, &i) in c.caps.iter().zip(&input.cap_current) {
            let v = input.x[cap.a] - input.x[cap.b];
            c.memory[cap.slot] = c.memory[cap.g] * v + trap * i;
        }
        for l in &c.inductors {
            let flux: f64 = l.flux.iter().map(|&(l, i)| l * input.x[i]).sum();
            c.memory[l.slot] = -ca * flux - trap * (input.x[l.a] - input.x[l.b]);
        }
        for s in &c.sources {
            c.memory[s.slot] = s.wave.at(t);
        }
        run_program(c, &mut self.crew, STEP);
    }

    /// One implicit step from `input` over `h`. `frozen`: operating point at t = 0. `false`:
    /// not converged, `out` holds no valid state.
    fn step(&mut self, input: &State, h: f64, out: &mut State, frozen: bool) -> bool {
        // Backward Euler at the start and after an event.
        let euler = input.steps == 0 || input.restart;
        let (ca, trap) = if euler {
            (1.0 / h, 0.0)
        } else {
            (2.0 / h, 1.0)
        };
        let t = if frozen { 0.0 } else { input.t + h };
        self.start(input, h, !euler && input.h > 0.0 && !frozen);
        self.prepare(input, h, ca, trap, t, frozen);
        let n = self.c.n;
        let [_, at_g, at_j, at_x] = self.c.at;
        if !self.c.nonlinear {
            self.iterations += 1;
            if !self.solution_holds(self.unchecked) {
                return false;
            }
            self.guess[1..].copy_from_slice(&self.c.memory[at_x..at_x + n]);
            return self.accept(input, h, ca, trap, out);
        }
        let limit = if frozen {
            OP_NEWTON_MAX
        } else {
            self.c.cfg.newton_max.max(2) as usize
        };
        let tiny = h < self.c.cfg.max_step * 1e-3;
        for it in 0..limit {
            self.iterations += 1;
            let c = &mut self.c;
            let (q, iq) = (&input.charge, &input.charge_current);
            if let Some(crew) = &mut self.crew {
                let mut f = frame(c, &self.guess, ca, trap);
                (f.q0, f.iq0) = (q.as_ptr(), iq.as_ptr());
                let (formulas, guess, scratch) = (&c.formulas, &self.guess, &mut self.scratch);
                crew.all(Job::Devices, f, || {
                    for s in formulas {
                        // SAFETY: the slots of a formula belong to it alone and lie in the
                        // memory.
                        let put = |at: usize, v: f64| unsafe { *f.memory.add(at) = v };
                        linearise(s, guess, t, put, scratch);
                    }
                });
                if let Some(p) = &crew.middle[ITER] {
                    p.run(&mut c.memory);
                }
                let f = frame(c, &self.guess, ca, trap);
                crew.all(Job::Solved, f, || {});
            } else {
                let (g, j) = c.memory[at_g..at_j + c.currents].split_at_mut(at_j - at_g);
                c.devices.linearise(&self.guess, g, j, ca, trap, q, iq);
                for f in &c.formulas {
                    let memory = &mut c.memory;
                    linearise(f, &self.guess, t, |at, v| memory[at] = v, &mut self.scratch);
                }
                c.programs[ITER].run(&mut c.memory);
            }
            // The operating point sweeps the step size over 15 decades: check every solution.
            // Far below the usual step size the first one, else the accepted one.
            if !self.solution_holds(frozen || (it == 0 && self.unchecked && tiny)) {
                return false;
            }
            let mut done = self.update(it);
            // Every accepted solution satisfies its equations.
            if done && !frozen && !self.unstable {
                if !self.solution_holds(true) {
                    return false;
                }
                if self.unstable {
                    done = self.update(it);
                }
            }
            std::mem::swap(&mut self.guess, &mut self.solved);
            if done {
                return self.accept(input, h, ca, trap, out);
            }
        }
        false
    }

    /// Damped solution of iteration `it` into `solved`; `true` if converged. As ngspice
    /// `NIiter`, the first iteration never counts.
    fn update(&mut self, it: usize) -> bool {
        let at = self.c.at[3];
        self.solved[1..].copy_from_slice(&self.c.memory[at..at + self.c.n]);
        self.damp();
        it > 0 && self.converged()
    }

    /// Scale the whole update so that no PN junction moves more than the limit.
    fn damp(&mut self) {
        let biggest = match &mut self.crew {
            Some(crew) => {
                if self.unstable {
                    let f = frame(&mut self.c, &[], 0.0, 0.0);
                    crew.all(Job::Moved, f, || {});
                }
                crew.team.largest_move()
            }
            None => self.c.devices.largest_move(&self.solved),
        };
        if biggest > NEWTON_STEP_LIMIT {
            let f = NEWTON_STEP_LIMIT / biggest;
            for (s, &g) in self.solved.iter_mut().zip(&self.guess) {
                *s = g + f * (*s - g);
            }
        }
    }

    /// Every unknown moved by less than its tolerance.
    fn converged(&self) -> bool {
        let (abs, rel) = (self.c.cfg.abs_tol, self.c.cfg.rel_tol);
        let mut missed = 0_u64;
        for (&g, &s) in self.guess[1..].iter().zip(&self.solved[1..]) {
            let within = (s - g).abs() < abs + rel * max(g.abs(), s.abs());
            missed |= u64::from(!within);
        }
        missed == 0
    }

    /// Take the solution in `guess` as the point after `input`.
    fn accept(&mut self, input: &State, h: f64, ca: f64, trap: f64, out: &mut State) -> bool {
        let c = &mut self.c;
        out.t = input.t + h;
        out.h = h;
        out.h2 = input.h;
        out.steps = input.steps + 1;
        out.restart = false;
        out.smooth = if trap > 0.0 {
            (input.smooth + 1).min(3)
        } else {
            2
        };
        out.x3.copy_from_slice(&input.x2);
        out.x2.copy_from_slice(&input.x);
        std::mem::swap(&mut out.x, &mut self.guess);
        out.x[0] = 0.0;
        out.on.copy_from_slice(&input.on);
        for s in &c.sources {
            if let Some((a, b)) = s.check {
                let (want, got) = (c.memory[s.slot], out.x[a] - out.x[b]);
                let limit = c.cfg.abs_tol + c.cfg.rel_tol * max(1.0, want.abs());
                if (got - want).abs() > limit || got.is_nan() {
                    return false;
                }
            }
        }
        let currents = out.cap_current.iter_mut().zip(&input.cap_current);
        for (cap, (i, &i0)) in c.caps.iter().zip(currents) {
            let v = out.x[cap.a] - out.x[cap.b];
            let v0 = input.x[cap.a] - input.x[cap.b];
            *i = c.memory[cap.g] * (v - v0) - trap * i0;
        }
        if c.charges > 0 {
            if let Some(crew) = &mut self.crew {
                let mut f = frame(c, &out.x, ca, trap);
                (f.q0, f.iq0) = (input.charge.as_ptr(), input.charge_current.as_ptr());
                f.q = out.charge.as_mut_ptr();
                f.iq = out.charge_current.as_mut_ptr();
                crew.all(Job::Charges, f, || {});
                return true;
            }
            c.devices.charge(&out.x);
            out.charge.copy_from_slice(&c.devices.charges.q);
            for k in 0..c.charges {
                out.charge_current[k] =
                    ca * (out.charge[k] - input.charge[k]) - trap * input.charge_current[k];
            }
        }
        true
    }

    /// Pseudo-transient continuation at t = 0.
    fn operating_point(&mut self, state: &mut State, next: &mut State) -> bool {
        let mut op = state.clone();
        let mut hk = 1e-9_f64;
        while hk <= 1e6 * 1.0001 {
            op.restart = true;
            op.steps = 0;
            if !self.step(&op, hk, next, true) {
                return false;
            }
            std::mem::swap(&mut op, next);
            op.t = 0.0;
            hk *= 10f64.sqrt();
        }
        state.x.copy_from_slice(&op.x);
        state.x2.copy_from_slice(&op.x);
        state.charge.copy_from_slice(&op.charge);
        state.restart = true;
        true
    }

    /// Switches after the accepted point `s`.
    fn settle(&self, s: &mut State, result: &mut SimResult) {
        for (sw, on) in self.c.switches.iter().zip(&mut s.on) {
            let v = s.x[sw.p] - s.x[sw.m];
            let next = if *on {
                v >= sw.threshold - sw.hysteresis
            } else {
                v > sw.threshold + sw.hysteresis
            };
            if next != *on {
                *on = next;
                s.restart = true;
                result.switch_events += 1;
            }
        }
    }

    /// Earliest interpolated switching time in the step, infinity if none.
    fn crossing(&self, before: &State, after: &State) -> f64 {
        let mut first = f64::INFINITY;
        for (sw, &on) in self.c.switches.iter().zip(&after.on) {
            let v0 = before.x[sw.p] - before.x[sw.m];
            let v1 = after.x[sw.p] - after.x[sw.m];
            let level = if on {
                sw.threshold - sw.hysteresis
            } else {
                sw.threshold + sw.hysteresis
            };
            let toggles = if on { v1 < level } else { v1 > level };
            if toggles && v1 != v0 {
                let f = ((level - v0) / (v1 - v0)).clamp(0.0, 1.0);
                first = min(first, before.t + f * (after.t - before.t));
            }
        }
        first
    }

    fn record(&self, s: &State, rows: &mut Rows<'_>) {
        rows.row.clear();
        rows.row.push(s.t);
        rows.row.extend_from_slice(&s.x[1..=self.c.nodes]);
        rows.row.extend(self.c.probes.iter().map(|&p| s.x[p]));
        (rows.sink)(&rows.row);
    }

    /// Largest scaled difference to the quadratic extrapolation over the last three points.
    fn predictor_ratio(&self, s: &State, next: &State, dt: f64) -> f64 {
        let (h1, h2) = (s.h, s.h2);
        let l0 = (dt + h1) * (dt + h1 + h2) / (h1 * (h1 + h2));
        let l1 = -dt * (dt + h1 + h2) / (h1 * h2);
        let l2 = dt * (dt + h1) / (h2 * (h1 + h2));
        let trap = dt * dt * dt / 12.0;
        let scale = trap / (trap + dt * (dt + h1) * (dt + h1 + h2) / 6.0);
        let cfg = self.c.cfg;
        let len = self.c.n + 1;
        let (y, a) = (&next.x[..len], &s.x[..len]);
        let (b, c) = (&s.x2[..len], &s.x3[..len]);
        let worst = self.largest(|i| {
            let xp = l0 * a[i] + l1 * b[i] + l2 * c[i];
            (y[i] - xp).abs() / (cfg.abs_tol + cfg.rel_tol * y[i].abs())
        });
        worst * scale / cfg.trtol
    }

    /// Largest `value(i)` over the unknowns of the local error estimate.
    #[inline(always)]
    fn largest(&self, value: impl Fn(usize) -> f64) -> f64 {
        let lte = &self.c.lte;
        // Four independent maxima: the compiler can use SIMD registers.
        let mut top = [0.0_f64; 4];
        let whole = lte.len() / 4 * 4;
        for k in (0..whole).step_by(4) {
            for (j, t) in top.iter_mut().enumerate() {
                *t = max(*t, value(k + j + 1) * lte[k + j]);
            }
        }
        for (k, &weight) in lte.iter().enumerate().skip(whole) {
            top[0] = max(top[0], value(k + 1) * weight);
        }
        top.into_iter().fold(0.0, max)
    }

    pub(super) fn run(mut self, result: &mut SimResult, rows: &mut Rows<'_>) -> Result<(), Stop> {
        let outcome = self.time_loop(result, rows);
        result.newton_iterations = self.iterations;
        result.plan_builds = 1;
        result.plan_fallbacks = self.pivoted;
        outcome
    }

    #[allow(clippy::too_many_lines)] // the same loop as `Run::advance`
    fn time_loop(&mut self, result: &mut SimResult, rows: &mut Rows<'_>) -> Result<(), Stop> {
        let cfg = self.c.cfg;
        let (stop, max_step) = (cfg.stop, cfg.max_step);
        let newton_cut = cfg.newton_cut.max(1.5);
        let failed = || Err(Stop::Unsupported("Newton iteration failed"));
        self.c.devices.charge(&self.c.initial);
        let x = self.c.initial.clone();
        let mut s = State {
            t: 0.0,
            h: 0.0,
            h2: 0.0,
            steps: 0,
            smooth: 0,
            restart: false,
            x2: x.clone(),
            x3: x.clone(),
            x,
            cap_current: vec![0.0; self.c.caps.len()],
            charge: self.c.devices.charges.q.clone(),
            charge_current: vec![0.0; self.c.charges],
            on: self.c.switches.iter().map(|s| s.initial).collect(),
        };
        let mut next = s.clone();
        let mut half = s.clone();
        let mut half2 = s.clone();
        if cfg.operating_point {
            let mut found = self.operating_point(&mut s, &mut next);
            if !found {
                // The general solver searches with other pivots and derivatives.
                let general = start_solution(self.c.circuit, cfg).map_err(Stop::Failed)?;
                if let Some(x) = &general {
                    s.x[1..].copy_from_slice(x);
                    s.x2[1..].copy_from_slice(x);
                    self.c.devices.charge(&s.x);
                    s.charge.copy_from_slice(&self.c.devices.charges.q);
                    s.restart = true;
                }
                found = general.is_some();
            }
            result.operating_point = found;
            if !found {
                result.warning = NO_OPERATING_POINT.into();
            }
        }
        self.record(&s, rows);
        let mut h = max_step;
        let mut count = 0_u64;
        let max_steps = cfg.step_limit();
        while s.t < stop - 1e-14 {
            count += 1;
            if count > max_steps {
                return Err(Stop::Failed(Error::Solver(format!(
                    "maximum step count {max_steps} exceeded at t = {:.6e} s; raise it with --max-steps",
                    s.t
                ))));
            }
            let events_before = result.switch_events;
            let mut limit = stop - s.t;
            let mut wave_step = f64::INFINITY;
            for (src, event) in self.c.sources.iter().zip(&mut self.events) {
                limit = min(limit, event.after(src.wave, s.t) - s.t);
                if src.wave.special.is_some() {
                    wave_step = min(wave_step, src.wave.step_limit(s.t));
                }
            }
            let mut dt = min(min(h, limit), wave_step);
            if s.restart && s.steps > 0 {
                dt = min(dt, max(0.1 * h, max_step * 1e-6));
            }
            let hits_event = limit < h && limit < stop - s.t;
            if dt <= 0.0 {
                return failed();
            }
            if !s.restart && s.smooth >= 3 && s.h > 0.0 && s.h2 > 0.0 {
                if !self.step(&s, dt, &mut next, false) {
                    if dt < max_step * 1e-6 {
                        return failed();
                    }
                    h = dt / newton_cut;
                    result.rejected += 1;
                    continue;
                }
                let ratio = self.predictor_ratio(&s, &next, dt);
                if ratio > 1.0 && dt > max_step * 1e-6 {
                    result.rejected += 1;
                    h = dt * (0.9 / lohuwika_math::cbrt(ratio)).clamp(0.2, 0.8);
                    continue;
                }
                let tsw = self.crossing(&s, &next);
                if tsw < next.t && next.t - tsw > 1e-3 * dt && tsw - s.t > max_step * 1e-6 {
                    h = (tsw - s.t) * (1.0 + 1e-6);
                    continue;
                }
                std::mem::swap(&mut s, &mut next);
                s.restart = hits_event;
                h = if ratio > 1.0 {
                    min(max_step, 2.0 * dt)
                } else {
                    let f = 0.9 / lohuwika_math::cbrt(max(ratio, 1e-6));
                    min(max_step, dt * f.clamp(0.2, 2.0))
                };
            } else {
                let solved = self.step(&s, dt, &mut next, false)
                    && self.step(&s, dt / 2.0, &mut half, false)
                    && self.step(&half, dt / 2.0, &mut half2, false);
                if !solved {
                    if dt < max_step * 1e-6 {
                        return failed();
                    }
                    h = dt / newton_cut;
                    result.rejected += 1;
                    continue;
                }
                let worst = self.largest(|i| {
                    let (a, b) = (next.x[i], half2.x[i]);
                    (a - b).abs() / (cfg.abs_tol + cfg.rel_tol * max(a.abs(), b.abs()))
                }) / cfg.trtol;
                if worst > 1.0 && dt > max_step * 1e-6 {
                    result.rejected += 1;
                    h = dt * (0.85 / worst.sqrt()).clamp(0.2, 0.8);
                    continue;
                }
                let tsw = self.crossing(&s, &half2);
                if tsw < half2.t && half2.t - tsw > 1e-3 * dt && tsw - s.t > max_step * 1e-6 {
                    h = (tsw - s.t) * (1.0 + 1e-6);
                    continue;
                }
                std::mem::swap(&mut s, &mut half2);
                s.restart = hits_event;
                h = if worst > 1.0 {
                    min(max_step, 2.0 * dt)
                } else {
                    let f = 0.85 / max(worst, 1e-6).sqrt();
                    min(max_step, dt * f.clamp(0.6, 2.0))
                };
            }
            self.settle(&mut s, result);
            result.accepted += 1;
            self.record(&s, rows);
            if result.switch_events != events_before && s.t < stop - 1e-14 {
                // Right-hand limit of the algebraic nodes after a switch event.
                let tiny = max(1e-15, 1e-9 * max_step);
                s.restart = true;
                if self.step(&s, tiny, &mut next, false) {
                    next.restart = true;
                    std::mem::swap(&mut s, &mut next);
                    result.accepted += 1;
                    self.record(&s, rows);
                } else {
                    result.post_switch_skipped += 1;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every edge is found from any step sequence that lands on the events, also when the sum
    /// of the steps ends just before a period.
    #[test]
    fn kept_events_equal_the_asked_ones() {
        let wave = Waveform {
            high: 1.0,
            pulse: true,
            delay: 2e-7,
            rise: 1e-9,
            fall: 2e-9,
            on: 3e-7,
            period: 1e-6,
            ..Waveform::default()
        };
        for offset in [0.0, -5e-14, 5e-14, -2e-13] {
            let (mut t, mut event) = (0.0, NextEvent::default());
            let (mut steps, mut edges) = (0, 0);
            while t < 2e-5 {
                let want = wave.next_event(t);
                assert_eq!(event.after(&wave, t), want, "t = {t}");
                if want - t <= 1.7e-8 {
                    t = want + offset;
                    edges += 1;
                    // Continue behind the event, as the steps after a restart.
                    assert_eq!(event.after(&wave, t), wave.next_event(t));
                    t = want + 1e-12;
                } else {
                    t += 1.7e-8;
                }
                steps += 1;
            }
            assert!(steps > 1000 && edges > 75, "{steps} {edges}");
        }
    }
}
