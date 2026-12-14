// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Time loop of a co-simulation (R6 of LoHuWiKa#057, DRAFT section 7): the engine computes
//! a window speculatively, grants it with `advance`, and rolls back to its snapshot after
//! an early stop.
//!
//! One window:
//! 1. Snapshot `S` at the circuit time `T`. Run on with
//!    [`Transient::advance_past`] to `T + max step` (no breakpoint), longer while a UART
//!    frame on an input pin is open. `until` = time reached, rounded up to ps.
//! 2. Input events from the new samples (threshold crossings, UART bytes).
//! 3. Per endpoint: `checkpoint` (only with input pins and capability `checkpoint`),
//!    inputs in `[t_acc, until]`, `advance`. An early stop at `t_e` shrinks `until` for
//!    the endpoints after it.
//! 4. Early stop: restore `S`, land on `t_e`, set the output events as drive segments.
//! 5. An input re-derived after the restore can lie before the time an endpoint has run
//!    to. With `checkpoint`: `restore` the endpoints and redo the window once, landing on
//!    `t_e`. Else the input goes out late at `t_acc` (notice).

use std::io::Write;

use lohuwika_core::sim::circuit::{
    ps_to_s, Circuit, DriveSegment, PinDrive, Settings, SimResult, Snapshot, Transient,
};

use crate::config::{Config, Mode, PinConfig};
use crate::error::CosimError;
use crate::pins::{pulses_segment, pwm_segments, uart_segment, Detector, RxByte, UartRx};
use crate::protocol::{Incoming, Uart};
use crate::session::Session;

/// Node of a pin and its driver index (`out` pins).
type PinNode = (usize, Option<usize>);

/// Result of [`run`].
#[derive(Debug)]
pub struct Outcome {
    /// Samples up to the accepted time; on error up to the last time every endpoint had
    /// accepted.
    pub result: SimResult,
    /// Set on error: the CSV ends with `# stopped at <t> s`.
    pub stopped_at: Option<f64>,
    pub error: Option<CosimError>,
    /// Notices (late inputs, UART frame errors), one per pin and kind.
    pub notices: Vec<String>,
    /// Messages of every session (`>` sent, `<` received), for tests and debugging.
    pub log: Vec<String>,
}

/// Payload of an input event.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Payload {
    Level(bool),
    Byte(u8),
}

/// Input event of one pin, time in ps.
#[derive(Debug, Clone, Copy, PartialEq)]
struct InEvent {
    t: u64,
    p: Payload,
}

/// Signal state of one input pin: detector, UART receiver, events so far.
#[derive(Debug, Clone)]
struct InPin {
    det: Detector,
    rx: Option<UartRx>,
    events: Vec<InEvent>,
}

/// One pin of one endpoint, resolved against the circuit.
struct Pin<'c> {
    cfg: &'c PinConfig,
    /// Node index of the net.
    node: usize,
    /// Pin driver (`out`).
    driver: Option<usize>,
    /// Index into the input pin states (`in`).
    input: Option<usize>,
}

struct Ep<'c> {
    s: Session,
    pins: Vec<Pin<'c>>,
    /// Inputs the endpoint has applied, per input pin of this endpoint (same order as
    /// `inputs` of the run).
    applied: Vec<Vec<InEvent>>,
}

fn ps_ceil(t: f64) -> u64 {
    (t * 1e12).ceil().max(0.0) as u64
}

fn ps_round(t: f64) -> u64 {
    (t * 1e12).round().max(0.0) as u64
}

/// Seconds as JSON number text.
fn seconds(ps: u64) -> serde_json::Value {
    serde_json::Number::from_f64(ps_to_s(ps)).map_or(serde_json::Value::Null, Into::into)
}

/// Resolve `net` in the circuit: exact name, else the one name equal without case.
fn find_net(c: &Circuit, net: &str) -> Option<usize> {
    let names = c.node_names();
    if let Some(i) = names.iter().position(|n| n == net) {
        return Some(i);
    }
    let lower: Vec<usize> = names
        .iter()
        .enumerate()
        .filter(|(_, n)| n.eq_ignore_ascii_case(net))
        .map(|(i, _)| i)
        .collect();
    (lower.len() == 1).then(|| lower[0])
}

/// Check nets (E1025) and drivers (E1026) of `cfg` against `circuit`; add the pin drivers.
/// Returns per endpoint and pin: node and driver index.
///
/// # Errors
/// E1025, E1026, or a driver the circuit refuses (E1027).
pub fn connect_pins(circuit: &mut Circuit, cfg: &Config) -> Result<Vec<Vec<PinNode>>, CosimError> {
    let mut nodes = Vec::new();
    let mut drivers: Vec<(usize, String)> = Vec::new();
    for e in &cfg.endpoints {
        let mut row = Vec::new();
        for p in &e.pins {
            let Some(node) = find_net(circuit, &p.net) else {
                return Err(CosimError::new(
                    "E1025",
                    format!("cosim pin {}: unknown net '{}'", p.pin, p.net),
                ));
            };
            if p.mode == Mode::Out {
                let me = format!("{}.{}", e.name, p.pin);
                if let Some((_, other)) = drivers.iter().find(|(n, _)| *n == node) {
                    return Err(CosimError::new(
                        "E1026",
                        format!(
                            "net '{}' driven by two endpoint pins ({other}, {me})",
                            circuit.node_names()[node]
                        ),
                    ));
                }
                drivers.push((node, me));
            }
            row.push(node);
        }
        nodes.push(row);
    }
    // Only now change the circuit: nothing is connected after an error.
    let mut out = Vec::new();
    for (e, row) in cfg.endpoints.iter().zip(nodes) {
        let mut r = Vec::new();
        for (p, node) in e.pins.iter().zip(row) {
            let driver = if p.mode == Mode::Out {
                let name = circuit.node_names()[node].clone();
                let d = circuit
                    .pin_driver(
                        &name,
                        PinDrive {
                            low: p.v_low,
                            high: p.v_high,
                            ohms: p.r_out,
                            edge: p.t_edge,
                        },
                        false,
                    )
                    .map_err(|err| {
                        CosimError::new("E1027", format!("cosim pin {}: {}", p.pin, err.message()))
                    })?;
                Some(d)
            } else {
                None
            };
            r.push((node, driver));
        }
        out.push(r);
    }
    Ok(out)
}

/// The run state shared by the window steps.
struct Loop<'c, 'w> {
    tr: Transient<'c>,
    eps: Vec<Ep<'c>>,
    inputs: Vec<InPin>,
    /// Owner of each input: (endpoint, pin index).
    owner: Vec<(usize, usize)>,
    /// Index of the next sample the detectors read.
    next_sample: usize,
    events: Option<&'w mut dyn Write>,
    notices: Vec<String>,
    /// Event lines of the open window `(t, line)`.
    window_log: Vec<(u64, String)>,
    stop: f64,
    stop_ps: u64,
    window: f64,
}

/// Run the co-simulation of `circuit` (pin drivers already added by [`connect_pins`],
/// sessions open) for `settings`; output events log to `events` (`--events`).
fn run_loop<'c>(
    circuit: &'c Circuit,
    settings: &'c Settings,
    eps: Vec<Ep<'c>>,
    events: Option<&mut dyn Write>,
) -> (
    Transient<'c>,
    Vec<Ep<'c>>,
    Vec<String>,
    Result<(), CosimError>,
) {
    let mut tr = Transient::new();
    if let Err(e) = tr.start(circuit, settings) {
        return (
            tr,
            eps,
            Vec::new(),
            Err(CosimError::new(
                "E1013",
                format!("simulation failed: {}", e.message()),
            )),
        );
    }
    let mut inputs = Vec::new();
    let mut owner = Vec::new();
    let mut eps = eps;
    for (ei, ep) in eps.iter_mut().enumerate() {
        for (pi, p) in ep.pins.iter_mut().enumerate() {
            if p.cfg.mode == Mode::In {
                p.input = Some(inputs.len());
                inputs.push(InPin {
                    det: Detector::new(p.cfg.threshold_low, p.cfg.threshold_high),
                    rx: None,
                    events: Vec::new(),
                });
                owner.push((ei, pi));
                ep.applied.push(Vec::new());
            }
        }
    }
    let mut lp = Loop {
        tr,
        eps,
        inputs,
        owner,
        next_sample: 0,
        events,
        notices: Vec::new(),
        window_log: Vec::new(),
        stop: settings.stop,
        stop_ps: ps_ceil(settings.stop),
        window: settings.max_step,
    };
    let r = lp.start_levels().and_then(|()| lp.run());
    (lp.tr, lp.eps, lp.notices, r)
}

impl Loop<'_, '_> {
    fn samples(&self) -> &[lohuwika_core::sim::circuit::Sample] {
        self.tr
            .result()
            .map(|r| r.samples.as_slice())
            .unwrap_or(&[])
    }

    /// Start levels of the input pins from the first sample; level 1 is sent at t = 0.
    fn start_levels(&mut self) -> Result<(), CosimError> {
        self.read_samples();
        for k in 0..self.inputs.len() {
            let (ei, pi) = self.owner[k];
            let level = self.inputs[k].det.level();
            if let Some(baud) = self.eps[ei].pins[pi].cfg.uart_baud {
                self.inputs[k].rx = Some(UartRx::new(
                    baud,
                    self.eps[ei].pins[pi].cfg.uart_format,
                    level,
                ));
            } else if level {
                self.inputs[k].events.push(InEvent {
                    t: 0,
                    p: Payload::Level(true),
                });
            }
        }
        Ok(())
    }

    /// Feed the samples recorded since the last call to the detectors.
    fn read_samples(&mut self) {
        let n = self.samples().len();
        for i in self.next_sample..n {
            let s = &self
                .tr
                .result()
                .map(|r| r.samples[i].clone())
                .unwrap_or_default();
            for k in 0..self.inputs.len() {
                let (ei, pi) = self.owner[k];
                let node = self.eps[ei].pins[pi].node;
                let v = s.volts.get(node).copied().unwrap_or(0.0);
                let inp = &mut self.inputs[k];
                if let Some((tc, level)) = inp.det.sample(s.time, v) {
                    match inp.rx.as_mut() {
                        Some(rx) => rx.change(tc, level),
                        None => inp.events.push(InEvent {
                            t: ps_round(tc),
                            p: Payload::Level(level),
                        }),
                    }
                }
                if let Some(rx) = inp.rx.as_mut() {
                    while let Some(b) = rx.poll(s.time) {
                        match b {
                            RxByte::Byte(t, byte) => inp.events.push(InEvent {
                                t: ps_round(f64::from_bits(t)),
                                p: Payload::Byte(byte),
                            }),
                            RxByte::Bad(t) => {
                                let pin = &self.eps[ei].pins[pi].cfg.pin;
                                let text = format!(
                                    "cosim: {}.{}: UART frame at {} s dropped (stop bit or parity wrong)",
                                    self.eps[ei].s.name,
                                    pin,
                                    f64::from_bits(t)
                                );
                                if !self.notices.contains(&text) {
                                    self.notices.push(text);
                                }
                            }
                        }
                    }
                }
            }
        }
        self.next_sample = n;
    }

    /// End of the open UART frames (seconds), if any.
    fn open_frames(&self) -> Option<f64> {
        self.inputs
            .iter()
            .filter_map(|i| i.rx.as_ref().and_then(UartRx::frame_end))
            .reduce(f64::max)
    }

    fn sim_error(e: &lohuwika_core::Error) -> CosimError {
        CosimError::new("E1013", format!("simulation failed: {}", e.message()))
    }

    fn snapshot(&self) -> Result<Snapshot, CosimError> {
        self.tr.snapshot().map_err(|e| Self::sim_error(&e))
    }

    /// Volts of node `node` at `t` ps, linear between the samples.
    fn volts_at(samples: &[lohuwika_core::sim::circuit::Sample], node: usize, t: u64) -> f64 {
        let t = ps_to_s(t);
        let k = samples.partition_point(|s| s.time < t);
        let v = |i: usize| samples[i].volts.get(node).copied().unwrap_or(0.0);
        if k == 0 {
            return samples.first().map_or(0.0, |_| v(0));
        }
        if k >= samples.len() {
            return v(samples.len() - 1);
        }
        let (a, b) = (&samples[k - 1], &samples[k]);
        if b.time <= a.time {
            return v(k);
        }
        v(k - 1) + (v(k) - v(k - 1)) * (t - a.time) / (b.time - a.time)
    }

    fn log_event(&mut self, ep: &str, pin: &str, t: u64, kind: &str, value: serde_json::Value) {
        if self.events.is_some() {
            let line = serde_json::json!({
                "t": seconds(t),
                "endpoint": ep,
                "pin": pin,
                "kind": kind,
                "value": value,
            });
            self.window_log.push((t, line.to_string()));
        }
    }

    /// Write the events of the committed window, in time order.
    fn flush_log(&mut self) {
        self.window_log.sort_by_key(|l| l.0);
        if let Some(w) = self.events.as_mut() {
            for (_, line) in &self.window_log {
                let _ = writeln!(w, "{line}");
            }
        }
        self.window_log.clear();
    }

    fn run(&mut self) -> Result<(), CosimError> {
        loop {
            let done = self.eps.iter().all(|e| e.s.t_acc >= self.stop_ps);
            let now = self.tr.time().unwrap_or(0.0);
            if done && now >= self.stop {
                return Ok(());
            }
            self.window_step(now, None)?;
        }
    }

    /// One window from circuit time `now`. `land`: redo of a window, land on this time
    /// first (the early stop of the first try).
    fn window_step(&mut self, now: f64, land: Option<u64>) -> Result<(), CosimError> {
        let saved = self.snapshot()?;
        let saved_inputs = self.inputs.clone();
        let saved_next = self.next_sample;
        let saved_applied: Vec<Vec<Vec<InEvent>>> =
            self.eps.iter().map(|e| e.applied.clone()).collect();
        // 1. Speculate.
        if let Some(te) = land {
            self.tr
                .advance_to(ps_to_s(te))
                .map_err(|e| Self::sim_error(&e))?;
            self.read_samples();
        }
        let target = (now + self.window).min(self.stop);
        let mut reached = self
            .tr
            .advance_past(target)
            .map_err(|e| Self::sim_error(&e))?;
        self.read_samples();
        while let Some(end) = self.open_frames() {
            if reached >= self.stop || end <= reached {
                break;
            }
            reached = self
                .tr
                .advance_past(end.min(self.stop))
                .map_err(|e| Self::sim_error(&e))?;
            self.read_samples();
        }
        let mut until = ps_ceil(reached).min(self.stop_ps);
        if reached >= self.stop {
            until = self.stop_ps;
        }
        // 2./3. Inputs and advance per endpoint.
        let use_checkpoint = land.is_none()
            && !self.inputs.is_empty()
            && self.eps.iter().all(|e| e.s.agreed("checkpoint"));
        let mut checkpoints: Vec<Option<u64>> = vec![None; self.eps.len()];
        let mut stops: Vec<Option<(u64, Vec<Incoming>)>> = vec![None; self.eps.len()];
        fn stops_event(s: &(u64, Vec<Incoming>)) -> bool {
            !s.1.is_empty()
        }
        let mut earliest: Option<u64> = None;
        for ei in 0..self.eps.len() {
            let grant = earliest.unwrap_or(until);
            if self.eps[ei].s.t_acc >= grant {
                continue;
            }
            if use_checkpoint {
                checkpoints[ei] = Some(self.eps[ei].s.checkpoint(0)?);
            }
            let stop = self.grant(ei, grant)?;
            if stop.0 < grant || stops_event(&stop) {
                earliest = Some(stop.0);
            }
            stops[ei] = Some(stop);
        }
        // Lockstep: an endpoint that ran past the earliest early stop goes back to its
        // checkpoint and runs to that stop again (it had no event before it).
        if let Some(mut te) = earliest {
            for _ in 0..4 * self.eps.len() {
                let Some(ej) = (0..self.eps.len()).find(|&j| {
                    checkpoints[j].is_some() && stops[j].as_ref().is_some_and(|s| s.0 > te)
                }) else {
                    break;
                };
                let at = checkpoints[ej].unwrap_or(0);
                self.eps[ej].s.restore(0, at)?;
                self.eps[ej].applied = saved_applied[ej].clone();
                let stop = if at < te {
                    self.grant(ej, te)?
                } else {
                    (at, Vec::new())
                };
                if stop.0 < te {
                    te = stop.0;
                }
                stops[ej] = Some(stop);
            }
            earliest = Some(te);
        }
        // 4. Early stop: back to the snapshot, land on t_e.
        if let Some(te) = earliest {
            let te_s = ps_to_s(te);
            if te_s < self.tr.time().unwrap_or(0.0) {
                self.tr.restore(&saved).map_err(|e| Self::sim_error(&e))?;
                self.inputs = saved_inputs.clone();
                self.next_sample = saved_next;
            }
            self.tr.advance_to(te_s).map_err(|e| Self::sim_error(&e))?;
            self.read_samples();
            // 5. Inputs before the time an endpoint has run to.
            if use_checkpoint && self.inputs_behind() {
                for (ei, cp) in checkpoints.iter().enumerate() {
                    if let Some(at) = cp {
                        self.eps[ei].s.restore(0, *at)?;
                        self.eps[ei].applied = saved_applied[ei].clone();
                    }
                }
                self.tr.restore(&saved).map_err(|e| Self::sim_error(&e))?;
                self.inputs = saved_inputs;
                self.next_sample = saved_next;
                return self.window_step(now, Some(te));
            }
        }
        // Commit: apply the output events, log every event of the window in time order.
        for (ei, st) in stops.into_iter().enumerate() {
            let Some((_, evs)) = st else { continue };
            for m in evs {
                self.apply_output(ei, &m)?;
            }
        }
        for k in 0..self.inputs.len() {
            let (ei, pi) = self.owner[k];
            let slot = self.slot(ei, k);
            let from = saved_applied[ei].get(slot).map_or(0, Vec::len);
            let new: Vec<InEvent> = self.eps[ei].applied[slot]
                .iter()
                .skip(from)
                .copied()
                .collect();
            let ep = self.eps[ei].s.name.clone();
            let pin = self.eps[ei].pins[pi].cfg.pin.clone();
            for f in new {
                let (kind, value) = match f.p {
                    Payload::Level(l) => ("edge", serde_json::Value::from(u8::from(l))),
                    Payload::Byte(b) => ("uart", serde_json::json!([b])),
                };
                self.log_event(&ep, &pin, f.t, kind, value);
            }
        }
        self.flush_log();
        Ok(())
    }

    /// Inputs and `advance` of endpoint `ei` up to `grant`; returns `(at, output events)`.
    fn grant(&mut self, ei: usize, grant: u64) -> Result<(u64, Vec<Incoming>), CosimError> {
        self.send_inputs(ei, grant)?;
        let samples: &[lohuwika_core::sim::circuit::Sample] = self
            .tr
            .result()
            .map(|r| r.samples.as_slice())
            .unwrap_or(&[]);
        let ep = &mut self.eps[ei];
        let pins: Vec<(String, usize)> = ep
            .pins
            .iter()
            .map(|p| (p.cfg.pin.clone(), p.node))
            .collect();
        let mut volts = |t: u64, pin: &str| -> f64 {
            let node = pins.iter().find(|p| p.0 == pin).map_or(0, |p| p.1);
            Self::volts_at(samples, node, t)
        };
        let stop = ep.s.advance(grant, &mut volts)?;
        self.settle_inputs(ei, stop.at);
        Ok((stop.at, stop.events))
    }

    /// Whether an input event that the endpoints have not got lies before their `t_acc`,
    /// or one they got is gone.
    fn inputs_behind(&self) -> bool {
        for (k, inp) in self.inputs.iter().enumerate() {
            let (ei, _) = self.owner[k];
            let slot = self.slot(ei, k);
            let applied = &self.eps[ei].applied[slot];
            let t_acc = self.eps[ei].s.t_acc;
            for (i, a) in applied.iter().enumerate() {
                match inp.events.get(i) {
                    Some(f) if f.p == a.p => {}
                    _ => return true,
                }
            }
            if inp.events[applied.len().min(inp.events.len())..]
                .iter()
                .any(|f| f.t < t_acc)
            {
                return true;
            }
        }
        false
    }

    /// Position of input `k` among the input pins of endpoint `ei`.
    fn slot(&self, ei: usize, k: usize) -> usize {
        self.owner[..k].iter().filter(|(e, _)| *e == ei).count()
    }

    /// Send the input events of endpoint `ei` up to `until` that it has not got. Events
    /// before its `t_acc` go out at `t_acc` (late, notice); a level it already has is
    /// corrected first.
    fn send_inputs(&mut self, ei: usize, until: u64) -> Result<(), CosimError> {
        let t_acc = self.eps[ei].s.t_acc;
        let ks: Vec<usize> = (0..self.inputs.len())
            .filter(|&k| self.owner[k].0 == ei)
            .collect();
        for (slot, k) in ks.into_iter().enumerate() {
            let pi = self.owner[k].1;
            let pin = self.eps[ei].pins[pi].cfg.pin.clone();
            let events = self.inputs[k].events.clone();
            // Resync after a difference that no restore fixed.
            let applied = &self.eps[ei].applied[slot];
            let same = applied.iter().zip(&events).all(|(a, f)| a.p == f.p)
                && applied.len() <= events.len();
            if !same {
                let have = applied.iter().rev().find_map(|a| match a.p {
                    Payload::Level(l) => Some(l),
                    Payload::Byte(_) => None,
                });
                let keep: Vec<InEvent> = events.iter().copied().filter(|f| f.t <= t_acc).collect();
                let want = keep.iter().rev().find_map(|a| match a.p {
                    Payload::Level(l) => Some(l),
                    Payload::Byte(_) => None,
                });
                if self.eps[ei].pins[pi].cfg.uart_baud.is_none()
                    && have.unwrap_or(false) != want.unwrap_or(false)
                {
                    self.eps[ei]
                        .s
                        .input_edge(t_acc, &pin, want.unwrap_or(false))?;
                    self.late(ei, &pin, t_acc);
                }
                self.eps[ei].applied[slot] = keep;
            }
            let start = self.eps[ei].applied[slot].len();
            for f in events.iter().skip(start) {
                if f.t > until {
                    break;
                }
                let t = if f.t < t_acc {
                    self.late(ei, &pin, t_acc);
                    t_acc
                } else {
                    f.t
                };
                match f.p {
                    Payload::Level(l) => self.eps[ei].s.input_edge(t, &pin, l)?,
                    Payload::Byte(b) => {
                        let cfg = self.eps[ei].pins[pi].cfg;
                        self.eps[ei].s.input_uart(&Uart {
                            t,
                            pin: pin.clone(),
                            baud: cfg.uart_baud.unwrap_or(1),
                            format: cfg.uart_format,
                            data: vec![b],
                        })?;
                    }
                }
            }
        }
        Ok(())
    }

    fn late(&mut self, ei: usize, pin: &str, t: u64) {
        let head = format!("cosim: {}.{}: input sent late", self.eps[ei].s.name, pin);
        if !self.notices.iter().any(|n| n.starts_with(&head)) {
            self.notices.push(format!(
                "{head} at {} s: it lies before the time the endpoint has run to (no checkpoint)",
                ps_to_s(t)
            ));
        }
    }

    /// After `stopped {at}`: the inputs sent with `t <= at` are applied, later ones were
    /// discarded by the endpoint (DRAFT section 7) and are sent again.
    fn settle_inputs(&mut self, ei: usize, at: u64) {
        let ks: Vec<usize> = (0..self.inputs.len())
            .filter(|&k| self.owner[k].0 == ei)
            .collect();
        for (slot, k) in ks.into_iter().enumerate() {
            let pi = self.owner[k].1;
            let start = self.eps[ei].applied[slot].len();
            let new: Vec<InEvent> = self.inputs[k]
                .events
                .iter()
                .skip(start)
                .take_while(|f| f.t <= at)
                .copied()
                .collect();
            let _ = pi;
            self.eps[ei].applied[slot].extend(new);
        }
    }

    /// Set an output event of endpoint `ei` as drive segment and log it.
    fn apply_output(&mut self, ei: usize, m: &Incoming) -> Result<(), CosimError> {
        let ep = self.eps[ei].s.name.clone();
        let driver = |pins: &[Pin<'_>], name: &str| {
            pins.iter()
                .find(|p| p.cfg.pin == name)
                .and_then(|p| p.driver)
        };
        let mut segs: Vec<(usize, DriveSegment)> = Vec::new();
        match m {
            Incoming::Edge { t, pin, level } => {
                if let Some(d) = driver(&self.eps[ei].pins, pin) {
                    segs.push((d, DriveSegment::level(*t, *level)));
                }
                self.log_event(&ep, pin, *t, "edge", u8::from(*level).into());
            }
            Incoming::Pwm(p) => {
                let (main, comp) = pwm_segments(p);
                if let Some(d) = driver(&self.eps[ei].pins, &p.pin) {
                    segs.push((d, main));
                }
                if let (Some(n), Some(c)) = (&p.pin_n, comp) {
                    if let Some(d) = driver(&self.eps[ei].pins, n) {
                        segs.push((d, c));
                    }
                }
                let mut v = serde_json::json!({
                    "channel": p.channel,
                    "period_ps": p.period_ps,
                    "high_ps": p.high_ps,
                    "polarity": if p.active_high { "high" } else { "low" },
                });
                if let Some(n) = &p.pin_n {
                    v["pin_n"] = n.as_str().into();
                    v["dead_ps"] = p.dead_ps.into();
                }
                self.log_event(&ep, &p.pin, p.t, "pwm", v);
            }
            Incoming::Pulses(p) => {
                if let Some(d) = driver(&self.eps[ei].pins, &p.pin) {
                    segs.push((d, pulses_segment(p)));
                }
                let items: Vec<serde_json::Value> = p
                    .items
                    .iter()
                    .map(|&(l, d)| serde_json::json!([u8::from(l), d]))
                    .collect();
                self.log_event(
                    &ep,
                    &p.pin,
                    p.t,
                    "pulses",
                    serde_json::json!({"channel": p.channel, "items": items, "idle": u8::from(p.idle)}),
                );
            }
            Incoming::Uart(u) => {
                if let Some(d) = driver(&self.eps[ei].pins, &u.pin) {
                    segs.push((d, uart_segment(u)));
                }
                self.log_event(&ep, &u.pin, u.t, "uart", serde_json::json!(u.data));
            }
            _ => {}
        }
        for (d, seg) in segs {
            self.tr.drive(d, seg).map_err(|e| Self::sim_error(&e))?;
        }
        Ok(())
    }
}

/// Run a co-simulation: check and connect the pins, open every endpoint, run the time
/// loop, end every session with `bye`.
///
/// `events`: `--events` sink, one JSON line per pin event.
#[must_use]
pub fn run(
    circuit: &mut Circuit,
    settings: &Settings,
    cfg: &Config,
    version: &str,
    events: Option<&mut dyn Write>,
) -> Outcome {
    let fail = |e: CosimError| Outcome {
        result: SimResult::default(),
        stopped_at: None,
        error: Some(e),
        notices: Vec::new(),
        log: Vec::new(),
    };
    let resolved = match connect_pins(circuit, cfg) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let mut sessions = Vec::new();
    for e in &cfg.endpoints {
        match Session::open(e, version) {
            Ok(s) => sessions.push(s),
            Err(err) => {
                let mut log = Vec::new();
                for mut s in sessions {
                    s.bye_done();
                    log.append(&mut s.log);
                }
                let mut o = fail(err);
                o.log = log;
                return o;
            }
        }
    }
    let circuit: &Circuit = circuit;
    let eps: Vec<Ep<'_>> = sessions
        .into_iter()
        .zip(&cfg.endpoints)
        .zip(resolved)
        .map(|((s, e), r)| Ep {
            s,
            pins: e
                .pins
                .iter()
                .zip(r)
                .map(|(cfg, (node, driver))| Pin {
                    cfg,
                    node,
                    driver,
                    input: None,
                })
                .collect(),
            applied: Vec::new(),
        })
        .collect();
    let (tr, eps, notices, r) = run_loop(circuit, settings, eps, events);
    let accepted = eps.iter().map(|e| e.s.t_acc).min().unwrap_or(0);
    let mut log = Vec::new();
    for mut e in eps {
        e.s.bye_done();
        log.append(&mut e.s.log);
    }
    let mut result = tr.into_result().unwrap_or_default();
    match r {
        Ok(()) => {
            // Samples past stop cannot exist; the run ends at stop.
            Outcome {
                result,
                stopped_at: None,
                error: None,
                notices,
                log,
            }
        }
        Err(e) => {
            let t = ps_to_s(accepted);
            result.samples.retain(|s| s.time <= t);
            Outcome {
                result,
                stopped_at: Some(t),
                error: Some(e),
                notices,
                log,
            }
        }
    }
}
