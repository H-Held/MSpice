// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Solver settings and device parameter structs (`sim/circuit.hpp`).

use crate::sim::linear_solver::LinearBackend;

/// Numerical integration scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Method {
    /// Backward Euler.
    BackwardEuler,
    /// Trapezoid rule (default).
    #[default]
    Trapezoid,
    /// Variable-step BDF2.
    BDF2,
}

/// Local-truncation-error estimate of the adaptive step control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LteMethod {
    /// One full and two half steps per step (three solves); the historical default.
    #[default]
    StepDoubling,
    /// Quadratic predictor against the trapezoid corrector (one solve per step).
    Predictor,
}

/// Transient solver settings (C++ `Settings`, same defaults).
///
/// ```
/// use lohuwika_core::sim::circuit::Settings;
/// let s = Settings { stop: 1e-3, adaptive: true, ..Settings::default() };
/// assert_eq!(s.max_step, 1e-5);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// End time in seconds.
    pub stop: f64,
    /// Largest (and initial) step in seconds.
    pub max_step: f64,
    /// Absolute tolerance of the local error control.
    pub abs_tol: f64,
    /// Relative tolerance of the local error control.
    pub rel_tol: f64,
    /// Adaptive step control.
    pub adaptive: bool,
    /// Reuse the LU factors of exactly identical MNA matrices.
    pub reuse_matrix: bool,
    /// Simplified Newton: reuse the LU of an earlier iteration while the update contracts.
    pub reuse_jacobian: bool,
    /// With `false`, `LinearBackend::Auto` always uses dense LU; with `true` it may pick the
    /// own sparse LU (see `LinearBackend::Auto`).
    pub prefer_sparse: bool,
    /// Linear-solver backend.
    pub linear_backend: LinearBackend,
    /// Integration method.
    pub method: Method,
    /// Solve a DC operating point at t = 0 first.
    pub operating_point: bool,
    /// Truncation-error tolerance factor (ngspice TRTOL).
    pub trtol: f64,
    /// Error estimate of the adaptive step control.
    pub lte_method: LteMethod,
    /// Newton iteration limit per transient attempt.
    pub newton_max: i32,
    /// Step reduction factor after a failed Newton attempt.
    pub newton_cut: f64,
    /// Start Newton from a linear extrapolation of the last two points.
    pub predict_guess: bool,
    /// SPICE CHGTOL in coulomb (0 keeps the voltage-only norm). Used only by
    /// [`LteMethod::Predictor`].
    pub lte_chgtol: f64,
    /// `lte_chgtol` applies only to nodes whose total capacitance is at most this value.
    pub lte_chgtol_cmax: f64,
    /// Diagnostics file for one CSV line per Newton attempt; empty disables it.
    pub steplog: String,
    /// Largest number of step attempts of a transient run (LoHuWiKa#118); `None`: the
    /// default of [`Settings::step_limit`].
    pub max_steps: Option<u64>,
    /// Turn the netlist into machine code before the run: same step control and tolerances,
    /// exact device derivatives. Needs the settings of `lohuwika run` (adaptive trapezoid with
    /// predictor); a circuit the compiled solver does not know uses the general one.
    pub compiled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            stop: 0.01,
            max_step: 1e-5,
            abs_tol: 1e-8,
            rel_tol: 1e-4,
            adaptive: false,
            reuse_matrix: false,
            reuse_jacobian: false,
            prefer_sparse: true,
            linear_backend: LinearBackend::Auto,
            method: Method::Trapezoid,
            operating_point: false,
            trtol: 1.0,
            lte_method: LteMethod::StepDoubling,
            newton_max: 200,
            newton_cut: 2.0,
            predict_guess: false,
            lte_chgtol: 0.0,
            lte_chgtol_cmax: f64::INFINITY,
            steplog: String::new(),
            max_steps: None,
            compiled: false,
        }
    }
}

/// Smallest default step limit of a transient run (the fixed limit before LoHuWiKa#118).
pub const MIN_DEFAULT_STEPS: u64 = 3_000_000;

impl Settings {
    /// Step attempts a transient run may make: `max_steps`, or else the larger of
    /// [`MIN_DEFAULT_STEPS`] and `100 * stop / max_step` (saturating, LoHuWiKa#118).
    ///
    /// ```
    /// use lohuwika_core::sim::circuit::Settings;
    /// let s = Settings { stop: 8.0, max_step: 1e-7, ..Settings::default() };
    /// assert_eq!(s.step_limit(), 8_000_000_000);
    /// assert_eq!(Settings::default().step_limit(), 3_000_000);
    /// assert_eq!(Settings { max_steps: Some(5), ..s }.step_limit(), 5);
    /// ```
    #[must_use]
    pub fn step_limit(&self) -> u64 {
        if let Some(n) = self.max_steps {
            return n;
        }
        // `as` saturates: a huge ratio gives u64::MAX, NaN gives 0.
        let scaled = (100.0 * self.stop / self.max_step).ceil() as u64;
        scaled.max(MIN_DEFAULT_STEPS)
    }
}

/// Diode model parameters of `Circuit::diode` with a [`DiodeParams`] argument.
#[derive(Debug, Clone, PartialEq)]
pub struct DiodeParams {
    /// Saturation current IS in amperes.
    pub is: f64,
    /// Emission-scaled thermal voltage N*Vt in volts.
    pub vt: f64,
    /// Reverse breakdown voltage BV in volts (positive); 0 disables it.
    pub bv: f64,
    /// Current at breakdown IBV in amperes.
    pub ibv: f64,
    /// Breakdown emission coefficient NBV.
    pub nbv: f64,
    /// Zero-bias junction capacitance CJO in farads.
    pub cjo: f64,
    /// Grading coefficient M.
    pub m: f64,
    /// Junction potential VJ in volts.
    pub vj: f64,
    /// Forward-bias depletion coefficient FC.
    pub fc: f64,
    /// Transit time TT in seconds.
    pub tt: f64,
}

impl Default for DiodeParams {
    fn default() -> Self {
        Self {
            is: 1e-12,
            vt: 0.02585,
            bv: 0.0,
            ibv: 1e-3,
            nbv: 1.0,
            cjo: 0.0,
            m: 0.5,
            vj: 1.0,
            fc: 0.5,
            tt: 0.0,
        }
    }
}

/// Gummel-Poon subset of `Circuit::npn`/`pnp` with a [`BjtParams`] argument.
#[derive(Debug, Clone, PartialEq)]
pub struct BjtParams {
    /// Transport saturation current IS.
    pub is: f64,
    /// Forward current gain BF.
    pub bf: f64,
    /// Reverse current gain BR.
    pub br: f64,
    /// Emission-scaled thermal voltage in volts.
    pub vt: f64,
    /// Base-emitter zero-bias depletion capacitance CJE in farads.
    pub cje: f64,
    /// Base-emitter built-in potential VJE.
    pub vje: f64,
    /// Base-emitter grading coefficient MJE.
    pub mje: f64,
    /// Base-collector zero-bias depletion capacitance CJC in farads.
    pub cjc: f64,
    /// Base-collector built-in potential VJC.
    pub vjc: f64,
    /// Base-collector grading coefficient MJC.
    pub mjc: f64,
    /// Forward-bias depletion coefficient FC of both junctions.
    pub fc: f64,
    /// Forward transit time TF in seconds.
    pub tf: f64,
    /// Reverse transit time TR in seconds.
    pub tr: f64,
    /// Forward Early voltage VAF in volts, 0: no Early effect (LoHuWiKa#010).
    pub vaf: f64,
    /// Reverse Early voltage VAR in volts, 0: no Early effect (LoHuWiKa#010).
    pub var: f64,
}

impl Default for BjtParams {
    fn default() -> Self {
        Self {
            is: 1e-15,
            bf: 100.0,
            br: 1.0,
            vt: 0.02585,
            cje: 0.0,
            vje: 0.75,
            mje: 0.33,
            cjc: 0.0,
            vjc: 0.75,
            mjc: 0.33,
            fc: 0.5,
            tf: 0.0,
            tr: 0.0,
            vaf: 0.0,
            var: 0.0,
        }
    }
}

/// Fitted LED-strand curve `I(U,T) = k*(s*ln(1+exp((U-U0+tc*(T-20))/s)))^p`.
///
/// U in volts; `amps` returns amperes (the fit is in milliamperes).
#[derive(Debug, Clone, PartialEq)]
pub struct LedCurve {
    /// Scale factor k.
    pub k: f64,
    /// Threshold voltage U0 in volts.
    pub u0: f64,
    /// Softness s in volts.
    pub s: f64,
    /// Exponent p.
    pub p: f64,
    /// Strand temperature in degrees Celsius.
    pub temp_c: f64,
    /// Left shift of the curve per kelvin above 20 degC.
    pub tc_v_per_k: f64,
}

impl Default for LedCurve {
    fn default() -> Self {
        Self {
            k: 0.0,
            u0: 0.0,
            s: 0.0,
            p: 1.0,
            temp_c: 20.0,
            tc_v_per_k: 0.012,
        }
    }
}

impl LedCurve {
    /// Strand current in amperes at strand voltage `u` (anode minus cathode).
    #[must_use]
    pub fn amps(&self, u: f64) -> f64 {
        let x = (u - self.u0 + self.tc_v_per_k * (self.temp_c - 20.0)) / self.s;
        self.k * lohuwika_math::powf(self.s * super::device::softplus(x), self.p) * 1e-3
    }

    /// Analytic derivative dI/dU in siemens.
    #[must_use]
    pub fn siemens(&self, u: f64) -> f64 {
        let x = (u - self.u0 + self.tc_v_per_k * (self.temp_c - 20.0)) / self.s;
        let base = (self.s * super::device::softplus(x)).max(1e-300);
        self.k
            * self.p
            * lohuwika_math::powf(base, self.p - 1.0)
            * super::device::logistic(x)
            * 1e-3
    }
}

/// Behavioural low-side gate-driver channel (non-inverting).
#[derive(Debug, Clone, PartialEq)]
pub struct GateDriver {
    /// Output resistance to VDD while high, ohms.
    pub r_high: f64,
    /// Output resistance to GND while low, ohms.
    pub r_low: f64,
    /// Input switching threshold relative to the driver GND pin, volts.
    pub threshold: f64,
    /// Half width of the input hysteresis band, volts.
    pub hysteresis: f64,
    /// Input rising crossing to output switching high, seconds.
    pub delay_on: f64,
    /// Input falling crossing to output switching low, seconds.
    pub delay_off: f64,
}

impl Default for GateDriver {
    fn default() -> Self {
        Self {
            r_high: 7.0,
            r_low: 7.0,
            threshold: 1.6,
            hysteresis: 0.0,
            delay_on: 20e-9,
            delay_off: 40e-9,
        }
    }
}
