// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Directives: `.tran`, `.op`, `.options`, `.ic`; `.meas` and `.check` in [`super::measure`].

use lohuwika_core::sim::circuit::interference::format_g6;
use lohuwika_core::sim::circuit::{LteMethod, Method, Settings};

use super::diagnostic::{fail, Diagnostic, ImportError, Result};
use super::values::{is_positive, number};
use super::Importer;
use crate::netlist::{Directive, SourceLoc};

/// Values of a `.tran` directive.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tran {
    pub step: f64,
    pub stop: f64,
    pub start: f64,
    pub max_step: f64,
    pub uic: bool,
    pub present: bool,
}

/// One `.ic v(net)=value` entry.
pub(crate) struct InitialCondition {
    pub net: String,
    pub volts: f64,
    pub loc: SourceLoc,
}

/// `std::min(a, b)` of the C++ importer: returns `a` unless `b < a`.
fn cpp_min(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}

/// Step and Newton control of `.tran` (also for `.op` alone).
pub(crate) fn step_control(s: &mut Settings, adaptive: bool) {
    s.adaptive = adaptive;
    if adaptive {
        // SPICE-like step and Newton control (see Settings): one solve per step with a
        // predictor error estimate, at most 10 Newton iterations per attempt (ITL4), an
        // eightfold step cut after a failed attempt and an extrapolated Newton start.
        s.lte_method = LteMethod::Predictor;
        s.newton_max = 10;
        s.newton_cut = 8.0;
        s.predict_guess = true;
    }
    // Always asked first: settings it does not know (fixed step, another method) run on the
    // general solver with the reason in `--timing` (LoHuWiKa#162 R6).
    s.compiled = true;
}

impl Importer<'_> {
    pub(super) fn directives(&mut self) -> Result<()> {
        let net = self.net;
        let mut method: Option<Method> = None;
        let mut measures = Vec::new();
        for d in &net.directives {
            match d.name.as_str() {
                ".meas" | ".measure" | ".check" => measures.push(d),
                ".tran" => self.transient(d)?,
                ".options" | ".option" | ".opt" => {
                    if let Some(m) = self.options(d)? {
                        method = Some(m);
                    }
                }
                ".ic" => self.initial_conditions(d)?,
                ".save" => self.save(d)?,
                ".op" => {
                    if let Some(extra) = d.tokens.get(1) {
                        return fail(&d.loc, format!(".op: unexpected argument '{extra}'"));
                    }
                    self.sim.op = true;
                }
                _ => {
                    return fail(
                        &d.loc,
                        format!("{}: directive not supported by lohuwika run", d.name),
                    )
                }
            }
        }
        self.sim.transient = self.tran.present;
        if !self.tran.present && self.sim.op && measures.is_empty() {
            // `.op` alone (LoHuWiKa#061): default settings plus `.options`, Newton control
            // as with `.tran`, so the values equal the transient start.
            let s = &mut self.sim.settings;
            if let Some(m) = method {
                s.method = m;
            }
            s.operating_point = true;
            step_control(s, self.opt.adaptive);
            return Ok(());
        }
        if !self.tran.present {
            let file = self.net.files.first().cloned().unwrap_or_default();
            return Err(ImportError::new(vec![Diagnostic {
                file,
                line: 0,
                message: "no .tran directive; lohuwika run needs a transient analysis \
                          (.tran tstep tstop)"
                    .to_owned(),
            }]));
        }
        self.measurements(&measures)?;
        let (uic, max_step, stop, adaptive) = (
            self.tran.uic,
            self.tran.max_step,
            self.tran.stop,
            self.opt.adaptive,
        );
        let s = &mut self.sim.settings;
        if let Some(m) = method {
            s.method = m;
        }
        s.stop = stop;
        s.max_step = max_step;
        s.operating_point = !uic;
        step_control(s, adaptive);
        Ok(())
    }

    /// `.options key=value ...`: reltol, abstol and method; returns the method if given.
    fn options(&mut self, d: &Directive) -> Result<Option<Method>> {
        let t = &d.tokens;
        let mut method = None;
        let mut k = 1;
        while k < t.len() {
            let key = t[k].as_str();
            if k + 2 >= t.len() || t[k + 1] != "=" {
                return fail(
                    &d.loc,
                    format!(".options: option '{key}' needs a value (key=value)"),
                );
            }
            let val = t[k + 2].as_str();
            match key {
                "reltol" => {
                    self.sim.settings.rel_tol = number(&d.loc, ".options reltol", val)?;
                    if !is_positive(self.sim.settings.rel_tol) {
                        return fail(&d.loc, ".options reltol: must be positive");
                    }
                }
                "abstol" => {
                    self.sim.settings.abs_tol = number(&d.loc, ".options abstol", val)?;
                    if !is_positive(self.sim.settings.abs_tol) {
                        return fail(&d.loc, ".options abstol: must be positive");
                    }
                }
                "method" => {
                    method = Some(match val {
                        "trap" | "trapezoidal" => Method::Trapezoid,
                        "gear" => Method::BDF2,
                        "euler" | "be" => Method::BackwardEuler,
                        _ => {
                            return fail(
                                &d.loc,
                                format!(
                                    ".options method: expected trap, gear or euler, got '{val}'"
                                ),
                            )
                        }
                    });
                }
                _ => return fail(&d.loc, format!(".options: option '{key}' is not supported")),
            }
            k += 3;
        }
        Ok(method)
    }

    /// `.tran tstep tstop [tstart [tmax]] [uic]`
    fn transient(&mut self, d: &Directive) -> Result<()> {
        if self.tran.present {
            return fail(&d.loc, ".tran: only one .tran directive is supported");
        }
        let mut uic = false;
        let mut v = Vec::new();
        for tok in d.tokens.iter().skip(1) {
            if tok == "uic" {
                uic = true;
                continue;
            }
            v.push(number(&d.loc, ".tran", tok)?);
        }
        if v.len() < 2 || v.len() > 4 {
            return fail(&d.loc, ".tran: expected tstep tstop [tstart [tmax]] [uic]");
        }
        let mut tr = Tran {
            uic,
            present: true,
            step: v[0],
            stop: v[1],
            ..Tran::default()
        };
        tr.start = if v.len() > 2 { v[2] } else { 0.0 };
        if !is_positive(tr.step) || !is_positive(tr.stop) {
            return fail(&d.loc, ".tran: tstep and tstop must be positive");
        }
        if tr.start < 0.0 || tr.start >= tr.stop {
            return fail(&d.loc, ".tran: tstart must be at least 0 and below tstop");
        }
        // ngspice default for the largest step: min(tstep, (tstop - tstart) / 50).
        tr.max_step = if v.len() > 3 {
            v[3]
        } else {
            cpp_min(tr.step, (tr.stop - tr.start) / 50.0)
        };
        if !is_positive(tr.max_step) {
            return fail(&d.loc, ".tran: tmax must be positive");
        }
        self.tran = tr;
        Ok(())
    }

    /// `.save v(net) i(name) ...` (LoHuWiKa#165): the columns to write; `lohuwika run` checks
    /// them against the result columns.
    fn save(&mut self, d: &Directive) -> Result<()> {
        let t = &d.tokens;
        if t.len() < 2 {
            return fail(&d.loc, ".save: expected v(net) or i(name)");
        }
        let mut k = 1;
        while k < t.len() {
            let kind = t[k].to_ascii_lowercase();
            let token = |n: usize| t.get(k + n).map(String::as_str);
            if !matches!(kind.as_str(), "v" | "i") || token(1) != Some("(") || token(3) != Some(")")
            {
                return fail(&d.loc, ".save: expected v(net) or i(name)");
            }
            let name = format!("{kind}({})", t[k + 2].to_ascii_lowercase());
            self.sim.save.push((name, d.loc.clone()));
            k += 4;
        }
        Ok(())
    }

    /// `.ic v(net)=value ...`
    fn initial_conditions(&mut self, d: &Directive) -> Result<()> {
        let t = &d.tokens;
        let mut k = 1;
        while k < t.len() {
            if k + 5 >= t.len()
                || t[k] != "v"
                || t[k + 1] != "("
                || t[k + 3] != ")"
                || t[k + 4] != "="
            {
                return fail(&d.loc, ".ic: expected v(net)=value");
            }
            let net = t[k + 2].clone();
            let volts = number(&d.loc, &format!(".ic v({net})"), &t[k + 5])?;
            self.ic.push(InitialCondition {
                net,
                volts,
                loc: d.loc.clone(),
            });
            k += 6;
        }
        Ok(())
    }

    /// Apply the `.ic` entries; unknown nets and rejected values are errors.
    pub(super) fn apply_initial_conditions(&mut self) -> Result<()> {
        for ic in &self.ic {
            if !self.nets.knows(&ic.net) {
                return fail(&ic.loc, format!(".ic: unknown node '{}'", ic.net));
            }
            let sim = &mut self.sim;
            if sim.settings.operating_point && sim.circuit.fixed_by_source(&ic.net, ic.volts) {
                sim.notices.push(Diagnostic::new(
                    &ic.loc,
                    format!(
                        ".ic v({})={} ignored: the net is held by a voltage source",
                        ic.net,
                        format_g6(ic.volts)
                    ),
                ));
                continue;
            }
            if let Err(e) = self.sim.circuit.initial_voltage(&ic.net, ic.volts) {
                return fail(&ic.loc, format!(".ic v({}): {}", ic.net, e.message()));
            }
        }
        Ok(())
    }
}
