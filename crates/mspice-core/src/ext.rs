// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Extended precision for reference computations (replacement for `long double`).
//!
//! The C++ tests evaluate expressions in `long double` (80-bit x87 on MinGW) as a
//! high-precision reference. Rust has no such type, so [`DoubleDouble`] represents a
//! value as the unevaluated sum `hi + lo` of two `f64` with `|lo| <= ulp(hi)/2`. That
//! gives about 106 bits of significand (roughly 32 decimal digits), more than the
//! 64 bits of x87 `long double`, for `+ - * /`, `sqrt` and all [`Scalar`] functions.
//!
//! Accuracy of the transcendental functions: `exp`, `ln`, `sin`, `cos`, `atan`, `sinh`,
//! `cosh`, `tanh` and `pow` are evaluated by Taylor series or Newton iterations in double-
//! double arithmetic and are accurate to a few units in the 30th decimal digit for
//! arguments of moderate size. Trigonometric reduction uses a double-double `pi/2`, so
//! accuracy degrades for `|x|` beyond about `1e15`. `ln_1p` is `ln(1 + x)` in double-double.
//!
//! ```
//! use mspice_core::dual::Scalar;
//! use mspice_core::ext::DoubleDouble;
//!
//! // sqrt(2)^2 - 2 is far below what an f64 can represent.
//! let two = DoubleDouble::from(2.0);
//! let r = two.sqrt();
//! assert!((r * r - two).to_f64().abs() < 1e-30);
//!
//! // exp(ln(10)) == 10 to about 30 digits.
//! let ten = DoubleDouble::from(10.0);
//! assert!((ten.ln().exp() - ten).to_f64().abs() < 1e-29);
//! ```

use core::cmp::Ordering;
use core::ops::{Add, Div, Mul, Neg, Sub};
use std::sync::OnceLock;

use crate::dual::Scalar;

/// Pair `(hi, lo)` with value `hi + lo`, normalised so that `|lo| <= ulp(hi) / 2`.
///
/// Equality and ordering use both components; for normalised values this equals the
/// ordering of the exact sums.
///
/// ```
/// use mspice_core::ext::DoubleDouble;
/// let third = DoubleDouble::from(1.0) / DoubleDouble::from(3.0);
/// // 1/3 is not representable in f64, but its double-double value is recovered by 3 * x.
/// assert_eq!(((third * DoubleDouble::from(3.0)) - DoubleDouble::from(1.0)).to_f64(), 0.0);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoubleDouble {
    /// Leading component (the rounded value).
    pub hi: f64,
    /// Trailing correction.
    pub lo: f64,
}

/// `ln 2` as a double-double pair.
#[allow(clippy::excessive_precision)]
const LN2: DoubleDouble = DoubleDouble {
    hi: core::f64::consts::LN_2,
    lo: 2.319_046_813_846_299_558e-17,
};
/// `pi / 2` as a double-double pair.
#[allow(clippy::excessive_precision)]
const PIO2: DoubleDouble = DoubleDouble {
    hi: core::f64::consts::FRAC_PI_2,
    lo: 6.123_233_995_736_766_036e-17,
};

#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    let e = (a - (s - bb)) + (b - bb);
    (s, e)
}

#[inline]
fn quick_two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let e = b - (s - a);
    (s, e)
}

#[inline]
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let e = a.mul_add(b, -p);
    (p, e)
}

/// `2^k * x` without overflow of the power of two itself.
fn ldexp(x: f64, k: i32) -> f64 {
    let a = k / 2;
    let b = k - a;
    x * 2f64.powi(a) * 2f64.powi(b)
}

impl DoubleDouble {
    /// Value `hi + lo`, renormalised.
    ///
    /// ```
    /// use mspice_core::ext::DoubleDouble;
    /// let x = DoubleDouble::new(1.0, 1e-20);
    /// assert_eq!(x.hi, 1.0);
    /// assert_eq!(x.lo, 1e-20);
    /// ```
    pub fn new(hi: f64, lo: f64) -> Self {
        let (h, l) = quick_two_sum(hi, lo);
        Self { hi: h, lo: l }
    }

    /// Nearest `f64` (the leading component, already rounded).
    ///
    /// ```
    /// use mspice_core::ext::DoubleDouble;
    /// assert_eq!(DoubleDouble::new(0.5, 1e-30).to_f64(), 0.5);
    /// ```
    pub fn to_f64(self) -> f64 {
        self.hi
    }

    /// Square root (Newton step on the f64 root).
    fn sqrt_dd(self) -> Self {
        if self.hi.is_nan() || self.hi < 0.0 {
            return Self::from(f64::NAN);
        }
        if self.hi == 0.0 || !self.hi.is_finite() {
            return Self::from(self.hi.sqrt());
        }
        let s = Self::from(self.hi.sqrt());
        s + (self - s * s) / (s * 2.0)
    }

    /// Exponential by argument reduction `x = k ln2 + r`, Taylor series of `r / 64`
    /// and six squarings.
    fn exp_dd(self) -> Self {
        if self.hi.is_nan() {
            return self;
        }
        if self.hi > 709.8 {
            return Self::from(f64::INFINITY);
        }
        if self.hi < -745.2 {
            return Self::from(0.0);
        }
        let k = (self.hi * core::f64::consts::LOG2_E).round();
        let r = self - LN2 * k;
        let s = r / 64.0;
        let mut term = Self::from(1.0);
        let mut sum = Self::from(1.0);
        for n in 1..=12 {
            term = term * s / f64::from(n);
            sum = sum + term;
        }
        for _ in 0..6 {
            sum = sum * sum;
        }
        let k = k as i32;
        Self {
            hi: ldexp(sum.hi, k),
            lo: ldexp(sum.lo, k),
        }
    }

    /// Natural logarithm: two Newton steps `y += x e^-y - 1` from the f64 logarithm.
    fn ln_dd(self) -> Self {
        if self.hi.is_nan() || self.hi < 0.0 {
            return Self::from(f64::NAN);
        }
        if !self.hi.is_finite() || self.hi == 0.0 {
            return Self::from(self.hi.ln());
        }
        let mut y = Self::from(self.hi.ln());
        for _ in 0..2 {
            y = y + self * (-y).exp_dd() - 1.0;
        }
        y
    }

    /// Reduction modulo `pi/2`: returns `r` with `|r| <= pi/4` and the quadrant `q` in
    /// `0..4` such that `x = r + q pi/2`.
    fn reduce_pio2(self) -> (Self, i64) {
        let k = (self.hi / PIO2.hi).round();
        let r = self - PIO2 * k;
        // Quotients this large are only reached with huge arguments, where the
        // reduction is no longer accurate (documented in the module header).
        let q = (k as i64).rem_euclid(4);
        (r, q)
    }

    /// `sin r` by its Taylor series, `|r| <= pi/4`.
    fn sin_series(r: Self) -> Self {
        let r2 = r * r;
        let mut term = r;
        let mut sum = r;
        for n in 1..=12u32 {
            let d = f64::from((2 * n) * (2 * n + 1));
            term = -(term * r2) / d;
            sum = sum + term;
        }
        sum
    }

    /// `cos r` by its Taylor series, `|r| <= pi/4`.
    fn cos_series(r: Self) -> Self {
        let r2 = r * r;
        let mut term = Self::from(1.0);
        let mut sum = Self::from(1.0);
        for n in 1..=12u32 {
            let d = f64::from((2 * n - 1) * (2 * n));
            term = -(term * r2) / d;
            sum = sum + term;
        }
        sum
    }

    /// `expm1(y)` by its Taylor series; intended for `|y| < 1`.
    fn expm1_series(y: Self) -> Self {
        let mut term = Self::from(1.0);
        let mut sum = Self::from(0.0);
        for n in 1..=40 {
            term = term * y / f64::from(n);
            sum = sum + term;
        }
        sum
    }
}

impl From<f64> for DoubleDouble {
    fn from(v: f64) -> Self {
        Self { hi: v, lo: 0.0 }
    }
}

impl PartialOrd for DoubleDouble {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        match self.hi.partial_cmp(&o.hi)? {
            Ordering::Equal => self.lo.partial_cmp(&o.lo),
            ord => Some(ord),
        }
    }
}

impl PartialEq<f64> for DoubleDouble {
    fn eq(&self, o: &f64) -> bool {
        self.hi == *o && self.lo == 0.0
    }
}

impl PartialOrd<f64> for DoubleDouble {
    fn partial_cmp(&self, o: &f64) -> Option<Ordering> {
        self.partial_cmp(&Self::from(*o))
    }
}

impl Neg for DoubleDouble {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            hi: -self.hi,
            lo: -self.lo,
        }
    }
}

impl Add for DoubleDouble {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        // Accurate (IEEE-style) addition of two double-doubles.
        let (s1, s2) = two_sum(self.hi, b.hi);
        let (t1, t2) = two_sum(self.lo, b.lo);
        let s2 = s2 + t1;
        let (s1, s2) = quick_two_sum(s1, s2);
        let s2 = s2 + t2;
        let (hi, lo) = quick_two_sum(s1, s2);
        Self { hi, lo }
    }
}

impl Sub for DoubleDouble {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + (-b)
    }
}

impl Mul for DoubleDouble {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let (p, e) = two_prod(self.hi, b.hi);
        let e = e + (self.hi * b.lo + self.lo * b.hi);
        let (hi, lo) = quick_two_sum(p, e);
        Self { hi, lo }
    }
}

impl Div for DoubleDouble {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        let q1 = self.hi / b.hi;
        // Zero, infinite or NaN operands: the leading quotient is the IEEE result (1/0 is
        // infinity, as in long double; the correction terms would give NaN).
        if !q1.is_finite() || !b.hi.is_finite() {
            return Self::from(q1);
        }
        let r = self - b * q1;
        let q2 = r.hi / b.hi;
        let r = r - b * q2;
        let q3 = r.hi / b.hi;
        let (q1, q2) = quick_two_sum(q1, q2);
        Self { hi: q1, lo: q2 } + q3
    }
}

macro_rules! mixed_ops {
    ($($tr:ident $m:ident),*) => {$(
        impl $tr<f64> for DoubleDouble {
            type Output = Self;
            fn $m(self, b: f64) -> Self {
                $tr::$m(self, Self::from(b))
            }
        }
    )*};
}
mixed_ops!(Add add, Sub sub, Mul mul, Div div);

static LN10: OnceLock<DoubleDouble> = OnceLock::new();

impl Scalar for DoubleDouble {
    fn value(&self) -> f64 {
        self.hi
    }
    fn exp(self) -> Self {
        self.exp_dd()
    }
    fn ln(self) -> Self {
        self.ln_dd()
    }
    fn ln_1p(self) -> Self {
        (self + 1.0).ln_dd()
    }
    fn tanh(self) -> Self {
        if self.hi.is_nan() {
            return self;
        }
        if self.hi.abs() > 40.0 {
            return Self::from(1.0_f64.copysign(self.hi));
        }
        if self.hi.abs() < 0.5 {
            let em = Self::expm1_series(self * 2.0);
            return em / (em + 2.0);
        }
        let t = (self.abs() * 2.0).exp_dd();
        let r = (t - 1.0) / (t + 1.0);
        if self.hi < 0.0 {
            -r
        } else {
            r
        }
    }
    fn sqrt(self) -> Self {
        self.sqrt_dd()
    }
    fn powf(self, p: f64) -> Self {
        self.pow(Self::from(p))
    }
    fn pow(self, y: Self) -> Self {
        if self.hi == 0.0 {
            return if y.hi > 0.0 {
                Self::from(0.0)
            } else if y.hi == 0.0 {
                Self::from(1.0)
            } else {
                Self::from(f64::INFINITY)
            };
        }
        if self.hi < 0.0 {
            // Non-integer powers of negative bases are NaN, as for f64::powf.
            return Self::from(f64::NAN);
        }
        (y * self.ln_dd()).exp_dd()
    }
    fn abs(self) -> Self {
        if self.hi < 0.0 {
            -self
        } else {
            self
        }
    }
    fn min(self, b: Self) -> Self {
        if b < self {
            b
        } else {
            self
        }
    }
    fn max(self, b: Self) -> Self {
        if self < b {
            b
        } else {
            self
        }
    }
    fn clamp(self, lo: Self, hi: Self) -> Self {
        if self < lo {
            lo
        } else if hi < self {
            hi
        } else {
            self
        }
    }
    fn sin(self) -> Self {
        if !self.hi.is_finite() {
            return Self::from(f64::NAN);
        }
        let (r, q) = self.reduce_pio2();
        match q {
            0 => Self::sin_series(r),
            1 => Self::cos_series(r),
            2 => -Self::sin_series(r),
            _ => -Self::cos_series(r),
        }
    }
    fn cos(self) -> Self {
        if !self.hi.is_finite() {
            return Self::from(f64::NAN);
        }
        let (r, q) = self.reduce_pio2();
        match q {
            0 => Self::cos_series(r),
            1 => -Self::sin_series(r),
            2 => -Self::cos_series(r),
            _ => Self::sin_series(r),
        }
    }
    fn atan(self) -> Self {
        if !self.hi.is_finite() {
            return Self::from(self.hi.atan());
        }
        // Newton on tan(y) = x: y += cos(y) (x cos(y) - sin(y)).
        let mut y = Self::from(self.hi.atan());
        for _ in 0..2 {
            let s = y.sin();
            let c = y.cos();
            y = y + (self * c - s) * c;
        }
        y
    }
    fn sinh(self) -> Self {
        if self.hi.abs() < 0.5 {
            let x2 = self * self;
            let mut term = self;
            let mut sum = self;
            for n in 1..=30u32 {
                term = term * x2 / f64::from((2 * n) * (2 * n + 1));
                sum = sum + term;
            }
            return sum;
        }
        let e = self.abs().exp_dd();
        let r = (e - Self::from(1.0) / e) * 0.5;
        if self.hi < 0.0 {
            -r
        } else {
            r
        }
    }
    fn cosh(self) -> Self {
        let e = self.abs().exp_dd();
        (e + Self::from(1.0) / e) * 0.5
    }
    fn floor(self) -> Self {
        if !self.hi.is_finite() {
            return self;
        }
        let f = self.hi.floor();
        if f == self.hi && self.lo < 0.0 {
            Self::from(f - 1.0)
        } else {
            Self::from(f)
        }
    }
    fn ceil(self) -> Self {
        if !self.hi.is_finite() {
            return self;
        }
        let c = self.hi.ceil();
        if c == self.hi && self.lo > 0.0 {
            Self::from(c + 1.0)
        } else {
            Self::from(c)
        }
    }
    fn ustep(self, at_zero: f64) -> Self {
        if self.hi > 0.0 {
            Self::from(1.0)
        } else if self.hi < 0.0 {
            Self::from(0.0)
        } else {
            Self::from(at_zero)
        }
    }
}

/// `ln 10` in double-double (computed once, from `ln` of 10).
///
/// ```
/// use mspice_core::ext::ln10;
/// // ln(10) = 2.302585092994045684017991454684364207601...
/// assert!((ln10().hi - 2.302585092994045684).abs() < 1e-15);
/// ```
pub fn ln10() -> DoubleDouble {
    *LN10.get_or_init(|| DoubleDouble::from(10.0).ln_dd())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_of_ln2_is_two() {
        let two = LN2.exp();
        assert!((two - DoubleDouble::from(2.0)).to_f64().abs() < 1e-30);
    }

    #[test]
    fn sin_of_pi_is_tiny() {
        #[allow(clippy::excessive_precision)]
        let pi = DoubleDouble::new(core::f64::consts::PI, 1.224_646_799_147_353_207e-16);
        assert!(pi.sin().to_f64().abs() < 1e-30);
    }

    #[test]
    fn ln10_is_rounded_ln_10() {
        assert_eq!(ln10().hi, core::f64::consts::LN_10);
    }

    #[test]
    fn division_is_inverse_of_multiplication() {
        let a = DoubleDouble::from(1.0) / DoubleDouble::from(3.0);
        assert!(
            (a * DoubleDouble::from(3.0) - DoubleDouble::from(1.0))
                .to_f64()
                .abs()
                < 1e-31
        );
    }
}

/// Positive and negative tests of the operations of [`DoubleDouble`] and of its [`Scalar`]
/// functions. Accuracy is the one documented in the module header (about 30 decimal digits
/// for the transcendental functions); special values follow IEEE 754 (no errors).
#[cfg(test)]
mod operation_tests {
    use super::*;
    use crate::dual::Scalar;

    fn dd(v: f64) -> DoubleDouble {
        DoubleDouble::from(v)
    }

    #[test]
    fn construction_and_components() {
        assert_eq!(DoubleDouble::default(), dd(0.0));
        assert_eq!(dd(2.0), DoubleDouble { hi: 2.0, lo: 0.0 });
        let x = DoubleDouble::new(1.0, 1e-20);
        assert_eq!((x.hi, x.lo), (1.0, 1e-20));
        assert_eq!(x.to_f64(), 1.0);
        assert_eq!(DoubleDouble::new(0.5, 1e-30).to_f64(), 0.5);
    }

    #[test]
    fn extra_precision_is_kept() {
        // Positive: 1/3 keeps its correction, so 3 * (1/3) - 1 is exactly zero.
        let third = dd(1.0) / dd(3.0);
        assert_eq!((third * dd(3.0) - dd(1.0)).to_f64(), 0.0);
        // Positive: the sum of three thirds is one to about 32 digits (not to 16).
        assert!(((third + third + third) - dd(1.0)).to_f64().abs() < 1e-31);
        // Positive: the value of 1 + 1e-20 keeps the low part.
        let s = DoubleDouble::new(1.0, 0.0) + dd(1e-20);
        assert_eq!(s.lo, 1e-20);
    }

    #[test]
    fn arithmetic_with_f64_operands() {
        assert_eq!(dd(2.0) * 3.0, 6.0);
        assert_eq!(dd(1.0) / 4.0, 0.25);
        assert_eq!(dd(7.0) - 2.0, 5.0);
        assert_eq!(dd(7.0) + 2.0, 9.0);
        assert_eq!(-dd(2.0), -2.0);
        assert_eq!(dd(0.0) - dd(0.0), 0.0);
    }

    #[test]
    fn comparisons() {
        let x = DoubleDouble::new(1.0, 1e-20);
        assert!(x > dd(1.0));
        assert!(dd(1.0) < x);
        assert!(x > 1.0);
        assert!(x != dd(1.0));
        assert_eq!(dd(1.0), 1.0);
        // Negative: equal to a float only when the low part is zero.
        assert!(x != 1.0);
        assert!(!(x == 1.0));
    }

    #[test]
    fn square_root_and_exponentials() {
        let r = Scalar::sqrt(dd(2.0));
        assert!((r * r - dd(2.0)).to_f64().abs() < 1e-30);
        let e = Scalar::exp(Scalar::ln(dd(3.0)));
        assert!((e - dd(3.0)).to_f64().abs() < 1e-29);
        assert!((Scalar::ln(Scalar::exp(dd(1.0))) - dd(1.0)).to_f64().abs() < 1e-29);
        let p = Scalar::pow(dd(2.0), dd(10.0));
        assert!((p - dd(1024.0)).to_f64().abs() < 1e-28);
        assert!((Scalar::powf(dd(9.0), 0.5) - dd(3.0)).to_f64().abs() < 1e-29);
    }

    #[test]
    fn trigonometric_and_hyperbolic_identities() {
        let x = dd(0.7);
        let s = Scalar::sin(x);
        let c = Scalar::cos(x);
        assert!((s * s + c * c - dd(1.0)).to_f64().abs() < 1e-29);
        let y = dd(1.3);
        let sh = Scalar::sinh(y);
        let ch = Scalar::cosh(y);
        assert!((ch * ch - sh * sh - dd(1.0)).to_f64().abs() < 1e-28);
        let t = Scalar::atan(dd(1.0)) * dd(4.0);
        assert!(
            (t - DoubleDouble::new(core::f64::consts::PI, 1.224_646_799_147_353_2e-16))
                .to_f64()
                .abs()
                < 1e-28
        );
    }

    #[test]
    fn tanh_saturates() {
        assert_eq!(Scalar::tanh(dd(0.0)), 0.0);
        assert_eq!(Scalar::tanh(dd(50.0)), 1.0);
        assert_eq!(Scalar::tanh(dd(-50.0)), -1.0);
    }

    #[test]
    fn abs_min_max_clamp() {
        assert_eq!(Scalar::abs(dd(-3.0)), 3.0);
        assert_eq!(Scalar::min(dd(2.0), dd(-1.0)), -1.0);
        assert_eq!(Scalar::max(dd(2.0), dd(-1.0)), 2.0);
        assert_eq!(Scalar::clamp(dd(5.0), dd(0.0), dd(1.0)), 1.0);
        assert_eq!(Scalar::clamp(dd(-5.0), dd(0.0), dd(1.0)), 0.0);
    }

    #[test]
    fn floor_ceil_and_ustep() {
        assert_eq!(Scalar::floor(dd(2.7)), 2.0);
        assert_eq!(Scalar::ceil(dd(2.7)), 3.0);
        assert_eq!(Scalar::ustep(dd(1.0), 0.25), 1.0);
        // Negative: below zero the step is zero, whatever the value at zero is.
        assert_eq!(Scalar::ustep(dd(-1.0), 0.25), 0.0);
    }

    #[test]
    fn domain_errors_are_ieee_values() {
        // Negative: no error is raised outside the domain of a function.
        assert!(Scalar::sqrt(dd(-1.0)).to_f64().is_nan());
        assert!(Scalar::ln(dd(-1.0)).to_f64().is_nan());
        assert_eq!(Scalar::ln(dd(0.0)).to_f64(), f64::NEG_INFINITY);
        assert_eq!(Scalar::exp(dd(800.0)).to_f64(), f64::INFINITY);
        assert_eq!(Scalar::exp(dd(-800.0)).to_f64(), 0.0);
        assert!(Scalar::sqrt(dd(f64::NAN)).to_f64().is_nan());
        assert!(Scalar::tanh(dd(f64::NAN)).to_f64().is_nan());
    }

    #[test]
    fn division_by_zero_and_infinities() {
        // Negative: 1/0 is infinite, 0/0 and inf - inf are NaN.
        assert_eq!((dd(1.0) / dd(0.0)).to_f64(), f64::INFINITY);
        assert!((dd(0.0) / dd(0.0)).to_f64().is_nan());
        assert!((dd(f64::INFINITY) - dd(f64::INFINITY)).to_f64().is_nan());
        assert!((dd(f64::NAN) + dd(1.0)).to_f64().is_nan());
        assert!((dd(f64::NAN) * dd(0.0)).to_f64().is_nan());
    }

    #[test]
    fn constructor_absorbs_a_smaller_leading_part() {
        // Negative: `new` renormalises the pair, so a leading part below the rounding of the
        // trailing part is lost.
        let x = DoubleDouble::new(1e-20, 1.0);
        assert_eq!((x.hi, x.lo), (1.0, 0.0));
    }

    #[test]
    fn trigonometry_of_infinity_is_nan() {
        // Negative: the argument reduction of an infinite argument is NaN.
        assert!(Scalar::sin(dd(f64::INFINITY)).to_f64().is_nan());
        assert!(Scalar::cos(dd(f64::INFINITY)).to_f64().is_nan());
    }

    #[test]
    fn min_and_max_do_not_skip_nan() {
        // Negative: the selection is by comparison, so a NaN operand is kept.
        let nan = dd(f64::NAN);
        assert!(Scalar::min(nan, dd(1.0)).to_f64().is_nan());
        assert!(Scalar::max(nan, dd(1.0)).to_f64().is_nan());
    }

    #[test]
    fn nan_is_unordered() {
        let nan = dd(f64::NAN);
        assert!(nan.partial_cmp(&dd(1.0)).is_none());
        let (lt, gt) = (nan < dd(1.0), nan > dd(1.0));
        assert!(!lt && !gt);
        assert!(nan != nan);
        assert!(nan.hi.is_nan());
    }
}
