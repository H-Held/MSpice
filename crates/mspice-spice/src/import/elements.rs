// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Element mapping: one flattened element onto the circuit.

use mspice_core::sim::circuit::{BjtParams, DiodeParams};
use mspice_core::Error as CoreError;

use super::behaviour;
use super::diagnostic::{fail, Diagnostic, ImportError, Result};
use super::values::{
    current_name, get, is_positive, keyed_args, letter, model, no_extra, nodes, number, params,
    value,
};
use super::Importer;
use crate::expr::{compile, CompileOptions, ControlKind};
use crate::netlist::FlatElement;

/// Thermal voltage at 300 K used by the diode and BJT stamps.
const THERMAL_VOLTAGE: f64 = 0.02585;

/// Circuit call result as an import error for element `e` (`"<name>: <message>"`).
fn core<T>(e: &FlatElement, r: mspice_core::Result<T>) -> Result<T> {
    r.map_err(|err: CoreError| {
        ImportError::new(vec![Diagnostic::new(
            &e.loc,
            format!("{}: {}", e.name, err.message()),
        )])
    })
}

impl Importer<'_> {
    /// Map one element onto the circuit.
    pub(super) fn element(&mut self, e: &FlatElement) -> Result<()> {
        match e.kind {
            'r' => {
                let n = nodes(e, 2)?;
                let v = value(e)?;
                self.resistors
                    .insert(e.name.clone(), (n[0].clone(), n[1].clone(), v));
                core(e, self.sim.circuit.resistor(&n[0], &n[1], v))
            }
            'c' => {
                let n = nodes(e, 2)?;
                let v = value(e)?;
                core(e, self.sim.circuit.capacitor(&n[0], &n[1], v))
            }
            'l' => {
                let n = nodes(e, 2)?;
                let v = value(e)?;
                core(
                    e,
                    self.sim
                        .circuit
                        .inductor(&n[0], &n[1], v, &current_name(&e.name)),
                )
            }
            'v' => {
                let n = nodes(e, 2)?;
                let w = self.waveform(e)?;
                core(
                    e,
                    self.sim
                        .circuit
                        .voltage(&n[0], &n[1], w, &current_name(&e.name)),
                )
            }
            'i' => {
                let n = nodes(e, 2)?;
                let w = self.waveform(e)?;
                if !w.pulse && !w.sine && w.trace.is_empty() && w.special.is_none() {
                    core(e, self.sim.circuit.current(&n[0], &n[1], w.high))
                } else {
                    core(e, self.sim.circuit.current_wave(&n[0], &n[1], w))
                }
            }
            'd' => self.diode(e),
            'q' => self.bjt(e),
            'm' => self.mosfet(e),
            's' => self.voltage_switch(e),
            'b' => {
                if e.expr_key != "v" && e.expr_key != "i" {
                    return fail(&e.loc, format!("{}: expected v=... or i=...", e.name));
                }
                self.expression_source(e, e.expr_key == "v")
            }
            'e' | 'g' => self.controlled_source(e),
            _ => fail(
                &e.loc,
                format!(
                    "{}: element type {} is not supported by mspice run",
                    e.name,
                    letter(e.kind)
                ),
            ),
        }
    }

    fn diode(&mut self, e: &FlatElement) -> Result<()> {
        let n = nodes(e, 2)?;
        let m = model(self.net, e, &["d"])?;
        no_extra(e, 0)?;
        let p = params(
            e,
            m,
            &[
                "is", "n", "bv", "ibv", "nbv", "cjo", "cj0", "m", "vj", "fc", "tt",
            ],
        )?;
        let d = DiodeParams {
            is: get(&p, "is", 1e-14),
            vt: get(&p, "n", 1.0) * THERMAL_VOLTAGE,
            bv: get(&p, "bv", 0.0),
            ibv: get(&p, "ibv", 1e-3),
            nbv: get(&p, "nbv", 1.0),
            cjo: get(&p, "cjo", get(&p, "cj0", 0.0)),
            m: get(&p, "m", 0.5),
            vj: get(&p, "vj", 1.0),
            fc: get(&p, "fc", 0.5),
            tt: get(&p, "tt", 0.0),
        };
        core(e, self.sim.circuit.diode_model(&n[0], &n[1], &d))
    }

    fn bjt(&mut self, e: &FlatElement) -> Result<()> {
        if e.nodes.len() != 3 {
            return fail(
                &e.loc,
                format!("{}: substrate node is not supported", e.name),
            );
        }
        let m = model(self.net, e, &["npn", "pnp"])?;
        no_extra(e, 0)?;
        let p = params(
            e,
            m,
            &[
                "is", "bf", "br", "nf", "cje", "vje", "mje", "cjc", "vjc", "mjc", "fc", "tf", "tr",
            ],
        )?;
        let b = BjtParams {
            is: get(&p, "is", 1e-16),
            bf: get(&p, "bf", 100.0),
            br: get(&p, "br", 1.0),
            vt: get(&p, "nf", 1.0) * THERMAL_VOLTAGE,
            cje: get(&p, "cje", 0.0),
            vje: get(&p, "vje", 0.75),
            mje: get(&p, "mje", 0.33),
            cjc: get(&p, "cjc", 0.0),
            vjc: get(&p, "vjc", 0.75),
            mjc: get(&p, "mjc", 0.33),
            fc: get(&p, "fc", 0.5),
            tf: get(&p, "tf", 0.0),
            tr: get(&p, "tr", 0.0),
        };
        let n = &e.nodes;
        if m.model_type == "npn" {
            core(e, self.sim.circuit.npn_model(&n[0], &n[1], &n[2], &b))
        } else {
            core(e, self.sim.circuit.pnp_model(&n[0], &n[1], &n[2], &b))
        }
    }

    fn mosfet(&mut self, e: &FlatElement) -> Result<()> {
        if e.nodes.len() != 4 {
            return fail(
                &e.loc,
                format!("{}: expected drain, gate, source and bulk nodes", e.name),
            );
        }
        let n = &e.nodes;
        if n[3] != n[2] {
            return fail(
                &e.loc,
                format!(
                    "{}: bulk must be connected to source (body effect is not modelled)",
                    e.name
                ),
            );
        }
        let m = model(self.net, e, &["nmos", "pmos"])?;
        let p = params(e, m, &["level", "kp", "vto", "lambda"])?;
        if p.get("level").is_some_and(|&l| l != 1.0) {
            return fail(
                &e.loc,
                format!("{}: only level 1 MOSFET models are supported", e.name),
            );
        }
        let inst = keyed_args(e, &["w", "l"])?;
        let w = get(&inst, "w", 1.0);
        let l = get(&inst, "l", 1.0);
        if !is_positive(w) || !is_positive(l) {
            return fail(&e.loc, format!("{}: w and l must be positive", e.name));
        }
        let kp = get(&p, "kp", 2e-5);
        let vto = get(&p, "vto", 0.0);
        let lambda = get(&p, "lambda", 0.0);
        if m.model_type == "nmos" {
            core(
                e,
                self.sim
                    .circuit
                    .nmos(&n[0], &n[1], &n[2], kp * w / l, vto, lambda),
            )
        } else {
            core(
                e,
                self.sim
                    .circuit
                    .pmos(&n[0], &n[1], &n[2], kp * w / l, vto, lambda),
            )
        }
    }

    /// `S a b ctrl+ ctrl- model [on|off]`
    fn voltage_switch(&mut self, e: &FlatElement) -> Result<()> {
        let n = nodes(e, 4)?;
        let m = model(self.net, e, &["sw"])?;
        let p = params(e, m, &["vt", "vh", "ron", "roff"])?;
        let mut on = false;
        if let Some(first) = e.args.first() {
            match first.as_str() {
                "on" => on = true,
                "off" => {}
                other => return fail(&e.loc, format!("{}: unexpected argument '{other}'", e.name)),
            }
            no_extra(e, 1)?;
        }
        core(
            e,
            self.sim.circuit.voltage_switch(
                &n[0],
                &n[1],
                &n[2],
                &n[3],
                get(&p, "ron", 1.0),
                get(&p, "roff", 1e12),
                get(&p, "vt", 0.0),
                get(&p, "vh", 0.0).abs(),
                on,
            ),
        )
    }

    /// Behavioural expression of B/E/G: a voltage or current source.
    fn expression_source(&mut self, e: &FlatElement, voltage: bool) -> Result<()> {
        let n = nodes(e, 2)?;
        let Some(expr) = &e.expr else {
            return fail(&e.loc, format!("{}: expression missing", e.name));
        };
        let tape = match compile(expr, &CompileOptions::default()) {
            Ok(t) => t,
            Err(err) => return fail(&e.loc, format!("{}: {}", e.name, err.message())),
        };
        for c in &tape.controls {
            if c.kind == ControlKind::Current {
                return fail(
                    &e.loc,
                    format!(
                        "{}: current control i({}) is not supported by mspice run",
                        e.name, c.name
                    ),
                );
            }
        }
        let names = tape.control_names();
        for &t in &tape.breakpoints {
            core(e, self.sim.circuit.breakpoint(t))?;
        }
        let controls: Vec<&str> = names.iter().map(String::as_str).collect();
        let grad = behaviour::gradient(tape.clone(), controls.len());
        let f = behaviour::value(tape);
        let (a, b) = (&n[0], &n[1]);
        let r = if voltage {
            self.sim
                .circuit
                .behavioural_voltage(a, b, &controls, f, grad)
        } else {
            self.sim
                .circuit
                .behavioural_current_grad(a, b, &controls, f, grad, "")
        };
        core(e, r)
    }

    /// E (VCVS) and G (VCCS): a linear gain or a value expression.
    fn controlled_source(&mut self, e: &FlatElement) -> Result<()> {
        let voltage = e.kind == 'e';
        if !e.expr_key.is_empty() {
            return self.expression_source(e, voltage);
        }
        if e.nodes.len() != 4 {
            return fail(
                &e.loc,
                format!("{}: expected four nodes and a gain", e.name),
            );
        }
        let n = &e.nodes;
        let Some(first) = e.args.first() else {
            return fail(&e.loc, format!("{}: gain missing", e.name));
        };
        let gain = number(&e.loc, &e.name, first)?;
        no_extra(e, 1)?;
        let controls = [n[2].as_str(), n[3].as_str()];
        let f: mspice_core::sim::circuit::Behaviour =
            Box::new(move |v: &[f64]| gain * (v[0] - v[1]));
        let grad = Some(behaviour::linear_difference(gain));
        let r = if voltage {
            self.sim
                .circuit
                .behavioural_voltage(&n[0], &n[1], &controls, f, grad)
        } else {
            self.sim
                .circuit
                .behavioural_current_grad(&n[0], &n[1], &controls, f, grad, "")
        };
        core(e, r)
    }
}
