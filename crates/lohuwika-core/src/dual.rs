// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Forward-mode dual numbers with `N` partial derivatives.
//!
//! Port of `engine/include/lohuwika/sim/dual.hpp`. Every operation evaluates in
//! the same order as the C++ reference so that values and gradients are
//! bit-identical. Comparisons look at the value only, like the C++ operators.
//!
//! Generic model code is written against the [`Scalar`] trait, which is
//! implemented for `f64` and `Dual<N>` (the C++ code used templates with
//! `using std::exp` and argument-dependent lookup for the same purpose).
//!
//! ```
//! use lohuwika_core::dual::{make_variable, Dual, Scalar};
//! let x: Dual<1> = make_variable(2.0, 0);
//! let y = x * x + x.exp();
//! assert_eq!(y.v, 4.0 + 2.0_f64.exp());
//! assert_eq!(y.d[0], 4.0 + 2.0_f64.exp());
//! ```

use core::cmp::Ordering;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// Value with `N` partial derivatives.
#[derive(Clone, Copy, Debug)]
pub struct Dual<const N: usize> {
    /// Value.
    pub v: f64,
    /// Gradient with respect to the `N` variables.
    pub d: [f64; N],
}

impl<const N: usize> Default for Dual<N> {
    fn default() -> Self {
        Self::constant(0.0)
    }
}

impl<const N: usize> Dual<N> {
    /// Constant (zero gradient).
    pub const fn constant(c: f64) -> Self {
        Self { v: c, d: [0.0; N] }
    }
    /// Value with an explicit gradient.
    pub const fn new(value: f64, grad: [f64; N]) -> Self {
        Self { v: value, d: grad }
    }
}

impl<const N: usize> From<f64> for Dual<N> {
    fn from(c: f64) -> Self {
        Self::constant(c)
    }
}

/// Variable `i` with value `x` (unit gradient in component `i`).
pub fn make_variable<const N: usize>(x: f64, i: usize) -> Dual<N> {
    let mut r = Dual::constant(x);
    r.d[i] = 1.0;
    r
}

/// Variables `0..N` with the values `xs[0..N]`.
pub fn make_variables<const N: usize>(xs: &[f64]) -> [Dual<N>; N] {
    core::array::from_fn(|i| make_variable(xs[i], i))
}

/// `f(x)` with derivative `df` applied by the chain rule.
pub fn chain<const N: usize>(x: &Dual<N>, f: f64, df: f64) -> Dual<N> {
    let mut r = Dual::constant(f);
    for i in 0..N {
        r.d[i] = df * x.d[i];
    }
    r
}

// ------------------------------------------------------------ arithmetic

impl<const N: usize> AddAssign for Dual<N> {
    fn add_assign(&mut self, o: Self) {
        self.v += o.v;
        for i in 0..N {
            self.d[i] += o.d[i];
        }
    }
}
impl<const N: usize> SubAssign for Dual<N> {
    fn sub_assign(&mut self, o: Self) {
        self.v -= o.v;
        for i in 0..N {
            self.d[i] -= o.d[i];
        }
    }
}
impl<const N: usize> MulAssign for Dual<N> {
    fn mul_assign(&mut self, o: Self) {
        for i in 0..N {
            self.d[i] = self.d[i] * o.v + self.v * o.d[i];
        }
        self.v *= o.v;
    }
}
impl<const N: usize> DivAssign for Dual<N> {
    fn div_assign(&mut self, o: Self) {
        let inv = 1.0 / o.v;
        let q = self.v * inv;
        for i in 0..N {
            self.d[i] = (self.d[i] - q * o.d[i]) * inv;
        }
        self.v = q;
    }
}

impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        chain(&self, -self.v, -1.0)
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(mut self, b: Self) -> Self {
        self += b;
        self
    }
}
impl<const N: usize> Add<f64> for Dual<N> {
    type Output = Self;
    fn add(mut self, b: f64) -> Self {
        self.v += b;
        self
    }
}
impl<const N: usize> Add<Dual<N>> for f64 {
    type Output = Dual<N>;
    fn add(self, mut b: Dual<N>) -> Dual<N> {
        b.v += self;
        b
    }
}

impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(mut self, b: Self) -> Self {
        self -= b;
        self
    }
}
impl<const N: usize> Sub<f64> for Dual<N> {
    type Output = Self;
    fn sub(mut self, b: f64) -> Self {
        self.v -= b;
        self
    }
}
impl<const N: usize> Sub<Dual<N>> for f64 {
    type Output = Dual<N>;
    fn sub(self, b: Dual<N>) -> Dual<N> {
        chain(&b, self - b.v, -1.0)
    }
}

impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(mut self, b: Self) -> Self {
        self *= b;
        self
    }
}
impl<const N: usize> Mul<f64> for Dual<N> {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        chain(&self, self.v * b, b)
    }
}
impl<const N: usize> Mul<Dual<N>> for f64 {
    type Output = Dual<N>;
    fn mul(self, b: Dual<N>) -> Dual<N> {
        chain(&b, self * b.v, self)
    }
}

impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(mut self, b: Self) -> Self {
        self /= b;
        self
    }
}
impl<const N: usize> Div<f64> for Dual<N> {
    type Output = Self;
    fn div(self, b: f64) -> Self {
        chain(&self, self.v / b, 1.0 / b)
    }
}
impl<const N: usize> Div<Dual<N>> for f64 {
    type Output = Dual<N>;
    fn div(self, b: Dual<N>) -> Dual<N> {
        let q = self / b.v;
        chain(&b, q, -q / b.v)
    }
}

// ------------------------------------------------------------ comparisons (value only)

impl<const N: usize> PartialEq for Dual<N> {
    fn eq(&self, o: &Self) -> bool {
        self.v == o.v
    }
}
impl<const N: usize> PartialOrd for Dual<N> {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        self.v.partial_cmp(&o.v)
    }
}
impl<const N: usize> PartialEq<f64> for Dual<N> {
    fn eq(&self, o: &f64) -> bool {
        self.v == *o
    }
}
impl<const N: usize> PartialOrd<f64> for Dual<N> {
    fn partial_cmp(&self, o: &f64) -> Option<Ordering> {
        self.v.partial_cmp(o)
    }
}

// ------------------------------------------------------------ generic scalar

/// Number type that generic model and expression code runs on.
///
/// Implemented for `f64` (plain values) and [`Dual<N>`] (values with exact
/// gradients). Method names follow the C++ free functions of `dual.hpp`.
pub trait Scalar:
    Copy
    + core::fmt::Debug
    + From<f64>
    + PartialOrd
    + PartialOrd<f64>
    + PartialEq<f64>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + Add<f64, Output = Self>
    + Sub<f64, Output = Self>
    + Mul<f64, Output = Self>
    + Div<f64, Output = Self>
{
    /// Plain value.
    fn value(&self) -> f64;
    /// Exponential.
    fn exp(self) -> Self;
    /// Natural logarithm.
    fn ln(self) -> Self;
    /// `ln(1 + x)`.
    fn ln_1p(self) -> Self;
    /// Hyperbolic tangent.
    fn tanh(self) -> Self;
    /// Square root.
    fn sqrt(self) -> Self;
    /// `x^p` with a constant exponent.
    fn powf(self, p: f64) -> Self;
    /// `x^y`.
    fn pow(self, y: Self) -> Self;
    /// Absolute value.
    fn abs(self) -> Self;
    /// Smaller of the two (`b < a ? b : a`).
    fn min(self, b: Self) -> Self;
    /// Larger of the two (`a < b ? b : a`).
    fn max(self, b: Self) -> Self;
    /// `x` limited to `[lo, hi]`.
    fn clamp(self, lo: Self, hi: Self) -> Self;
    /// Sine.
    fn sin(self) -> Self;
    /// Cosine.
    fn cos(self) -> Self;
    /// Arc tangent.
    fn atan(self) -> Self;
    /// Hyperbolic sine.
    fn sinh(self) -> Self;
    /// Hyperbolic cosine.
    fn cosh(self) -> Self;
    /// Floor (zero gradient).
    fn floor(self) -> Self;
    /// Ceiling (zero gradient).
    fn ceil(self) -> Self;
    /// Unit step: 1 for x > 0, 0 for x < 0, `at_zero` at 0 (zero gradient).
    fn ustep(self, at_zero: f64) -> Self;
}

impl Scalar for f64 {
    fn value(&self) -> f64 {
        *self
    }
    fn exp(self) -> Self {
        lohuwika_math::exp(self)
    }
    fn ln(self) -> Self {
        lohuwika_math::ln(self)
    }
    fn ln_1p(self) -> Self {
        lohuwika_math::ln_1p(self)
    }
    fn tanh(self) -> Self {
        lohuwika_math::tanh(self)
    }
    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }
    fn powf(self, p: f64) -> Self {
        lohuwika_math::powf(self, p)
    }
    fn pow(self, y: Self) -> Self {
        lohuwika_math::powf(self, y)
    }
    fn abs(self) -> Self {
        f64::abs(self)
    }
    // std::min / std::max semantics (not IEEE fmin/fmax).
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
        lohuwika_math::sin(self)
    }
    fn cos(self) -> Self {
        lohuwika_math::cos(self)
    }
    fn atan(self) -> Self {
        lohuwika_math::atan(self)
    }
    fn sinh(self) -> Self {
        lohuwika_math::sinh(self)
    }
    fn cosh(self) -> Self {
        lohuwika_math::cosh(self)
    }
    fn floor(self) -> Self {
        f64::floor(self)
    }
    fn ceil(self) -> Self {
        f64::ceil(self)
    }
    fn ustep(self, at_zero: f64) -> Self {
        if self > 0.0 {
            1.0
        } else if self < 0.0 {
            0.0
        } else {
            at_zero
        }
    }
}

impl<const N: usize> Scalar for Dual<N> {
    fn value(&self) -> f64 {
        self.v
    }
    fn exp(self) -> Self {
        let e = lohuwika_math::exp(self.v);
        chain(&self, e, e)
    }
    fn ln(self) -> Self {
        chain(&self, lohuwika_math::ln(self.v), 1.0 / self.v)
    }
    fn ln_1p(self) -> Self {
        chain(&self, lohuwika_math::ln_1p(self.v), 1.0 / (1.0 + self.v))
    }
    fn tanh(self) -> Self {
        let t = lohuwika_math::tanh(self.v);
        chain(&self, t, 1.0 - t * t)
    }
    fn sqrt(self) -> Self {
        let s = self.v.sqrt();
        chain(&self, s, 0.5 / s)
    }
    fn powf(self, p: f64) -> Self {
        chain(
            &self,
            lohuwika_math::powf(self.v, p),
            p * lohuwika_math::powf(self.v, p - 1.0),
        )
    }
    fn pow(self, y: Self) -> Self {
        let f = lohuwika_math::powf(self.v, y.v);
        let dx = y.v * lohuwika_math::powf(self.v, y.v - 1.0);
        let dy = f * lohuwika_math::ln(self.v);
        let mut r = Dual::constant(f);
        for i in 0..N {
            r.d[i] = dx * self.d[i] + dy * y.d[i];
        }
        r
    }
    fn abs(self) -> Self {
        if self.v < 0.0 {
            -self
        } else {
            self
        }
    }
    fn min(self, b: Self) -> Self {
        if b.v < self.v {
            b
        } else {
            self
        }
    }
    fn max(self, b: Self) -> Self {
        if self.v < b.v {
            b
        } else {
            self
        }
    }
    fn clamp(self, lo: Self, hi: Self) -> Self {
        if self.v < lo.v {
            lo
        } else if hi.v < self.v {
            hi
        } else {
            self
        }
    }
    fn sin(self) -> Self {
        chain(
            &self,
            lohuwika_math::sin(self.v),
            lohuwika_math::cos(self.v),
        )
    }
    fn cos(self) -> Self {
        chain(
            &self,
            lohuwika_math::cos(self.v),
            -lohuwika_math::sin(self.v),
        )
    }
    fn atan(self) -> Self {
        chain(
            &self,
            lohuwika_math::atan(self.v),
            1.0 / (1.0 + self.v * self.v),
        )
    }
    fn sinh(self) -> Self {
        chain(
            &self,
            lohuwika_math::sinh(self.v),
            lohuwika_math::cosh(self.v),
        )
    }
    fn cosh(self) -> Self {
        chain(
            &self,
            lohuwika_math::cosh(self.v),
            lohuwika_math::sinh(self.v),
        )
    }
    fn floor(self) -> Self {
        Dual::constant(self.v.floor())
    }
    fn ceil(self) -> Self {
        Dual::constant(self.v.ceil())
    }
    fn ustep(self, at_zero: f64) -> Self {
        Dual::constant(self.v.ustep(at_zero))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for reference values
    use super::*;

    #[test]
    fn product_rule() {
        let [x, y] = make_variables::<2>(&[3.0, 5.0]);
        let p = x * y;
        assert_eq!(p.v, 15.0);
        assert_eq!(p.d, [5.0, 3.0]);
    }

    #[test]
    fn comparisons_use_value_only() {
        let a = Dual::<1>::new(1.0, [7.0]);
        let b = Dual::<1>::new(1.0, [-7.0]);
        assert!(a == b);
        assert!(a < 2.0);
    }
}

/// Positive and negative tests of every operation of [`Dual`] and of [`Scalar`] for
/// `Dual<N>` (values and gradients; formulas as in `engine/include/lohuwika/sim/dual.hpp`).
#[cfg(test)]
mod operation_tests {
    #![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for reference values
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn variables_have_unit_gradients() {
        let xs = make_variables::<3>(&[1.0, 2.0, 3.0]);
        for (i, x) in xs.iter().enumerate() {
            assert_eq!(x.v, (i + 1) as f64);
            for (j, d) in x.d.iter().enumerate() {
                assert_eq!(*d, if i == j { 1.0 } else { 0.0 });
            }
        }
        assert_eq!(make_variable::<1>(4.0, 0).d, [1.0]);
    }

    #[test]
    fn constants_have_zero_gradient() {
        let c = Dual::<2>::constant(5.0);
        assert_eq!(c.v, 5.0);
        assert_eq!(c.d, [0.0, 0.0]);
        assert_eq!(Dual::<2>::default().v, 0.0);
        assert_eq!(Dual::<2>::from(2.5).d, [0.0, 0.0]);
        assert_eq!(Dual::<2>::new(1.0, [0.5, -0.5]).d, [0.5, -0.5]);
    }

    #[test]
    #[should_panic]
    fn variable_index_beyond_n_is_a_programming_error() {
        // Not an input error: the index is a constant of the caller's code.
        let _ = make_variable::<2>(1.0, 2);
    }

    #[test]
    fn sum_difference_product_quotient() {
        let [x, y] = make_variables::<2>(&[3.0, 5.0]);
        let s = x + y;
        assert_eq!((s.v, s.d), (8.0, [1.0, 1.0]));
        let d = x - y;
        assert_eq!((d.v, d.d), (-2.0, [1.0, -1.0]));
        let p = x * y;
        assert_eq!((p.v, p.d), (15.0, [5.0, 3.0]));
        let q = x / y;
        assert!(close(q.v, 0.6, 1e-15));
        assert!(close(q.d[0], 0.2, 1e-15)); // 1/y
        assert!(close(q.d[1], -0.12, 1e-15)); // -x/y^2
    }

    #[test]
    fn mixed_f64_operations() {
        let x = make_variable::<1>(4.0, 0);
        assert_eq!((x + 2.0).d, [1.0]);
        assert_eq!((x - 2.0).d, [1.0]);
        assert_eq!((2.0 - x).d, [-1.0]);
        assert_eq!((2.0 - x).v, -2.0);
        assert_eq!((x * 2.0).d, [2.0]);
        assert_eq!((2.0 * x).v, 8.0);
        assert_eq!((x / 2.0).d, [0.5]);
        let r = 2.0 / x; // d/dx (2/x) = -2/x^2
        assert_eq!(r.v, 0.5);
        assert!(close(r.d[0], -0.125, 1e-15));
        assert_eq!((3.0 + x).v, 7.0);
    }

    #[test]
    fn negation_and_chain_rule() {
        let x = make_variable::<2>(2.0, 1);
        let n = -x;
        assert_eq!((n.v, n.d), (-2.0, [0.0, -1.0]));
        let c = chain(&x, 7.0, 0.5);
        assert_eq!((c.v, c.d), (7.0, [0.0, 0.5]));
    }

    #[test]
    fn division_by_zero_is_ieee() {
        // Negative: no error is raised; the value is infinite and the gradient is NaN
        // (inf * 0 in the quotient rule), as the C++ formulas give.
        let x = make_variable::<1>(1.0, 0);
        let zero = Dual::<1>::constant(0.0);
        let q = x / zero;
        assert!(q.v.is_infinite());
        assert!(q.d[0].is_nan());
        assert!((1.0 / Dual::<1>::constant(0.0)).v.is_infinite());
        assert!((Dual::<1>::constant(0.0) / Dual::<1>::constant(0.0))
            .v
            .is_nan());
    }

    #[test]
    fn nan_comparisons_are_false() {
        // Negative: comparisons use the value only; NaN is unordered.
        let nan = Dual::<1>::constant(f64::NAN);
        let one = Dual::<1>::constant(1.0);
        assert!(nan != nan);
        assert!(nan.partial_cmp(&one).is_none());
        let (lt, gt, eq) = (nan < one, nan > one, nan == one);
        assert!(!lt && !gt && !eq);
        let not_a_number = f64::NAN;
        let below = one < not_a_number;
        assert!(!below);
        assert!(one == 1.0);
        assert!(one != 2.0);
    }

    #[test]
    fn exp_ln_sqrt_gradients() {
        let x = make_variable::<1>(0.5, 0);
        let e = x.exp();
        assert!(close(e.v, 0.5f64.exp(), 1e-15) && close(e.d[0], 0.5f64.exp(), 1e-15));
        let l = x.ln();
        assert!(close(l.v, 0.5f64.ln(), 1e-15) && close(l.d[0], 2.0, 1e-15));
        let s = x.sqrt();
        assert!(close(s.v, 0.5f64.sqrt(), 1e-15) && close(s.d[0], 0.5 / 0.5f64.sqrt(), 1e-15));
        let p = x.powf(3.0);
        assert!(close(p.v, 0.125, 1e-15) && close(p.d[0], 0.75, 1e-15));
        let l1 = x.ln_1p();
        assert!(close(l1.d[0], 1.0 / 1.5, 1e-15));
    }

    #[test]
    fn trigonometric_and_hyperbolic_gradients() {
        let x = make_variable::<1>(0.5, 0);
        assert!(close(x.sin().d[0], 0.5f64.cos(), 1e-15));
        assert!(close(x.cos().d[0], -0.5f64.sin(), 1e-15));
        assert!(close(x.atan().d[0], 1.0 / 1.25, 1e-15));
        assert!(close(x.sinh().d[0], 0.5f64.cosh(), 1e-15));
        assert!(close(x.cosh().d[0], 0.5f64.sinh(), 1e-15));
        let t = x.tanh();
        assert!(close(t.v, 0.5f64.tanh(), 1e-15));
        assert!(close(t.d[0], 1.0 - 0.5f64.tanh().powi(2), 1e-15));
    }

    #[test]
    fn pow_with_variable_exponent() {
        // d/dx x^y = y x^(y-1); d/dy x^y = x^y ln x.
        let [x, y] = make_variables::<2>(&[2.0, 3.0]);
        let p = x.pow(y);
        assert!(close(p.v, 8.0, 1e-15));
        assert!(close(p.d[0], 12.0, 1e-15));
        assert!(close(p.d[1], 8.0 * 2f64.ln(), 1e-15));
    }

    #[test]
    fn domain_errors_give_nan_or_infinity() {
        // Negative: the functions are not defined on the whole line; the result is the
        // IEEE value (no error), and the gradient of sqrt at 0 is infinite.
        let neg = make_variable::<1>(-1.0, 0);
        assert!(neg.sqrt().v.is_nan());
        assert!(neg.ln().v.is_nan());
        assert!(Dual::<1>::constant(0.0).ln().v.is_infinite());
        assert!(Dual::<1>::constant(0.0).ln().v < 0.0);
        let zero = make_variable::<1>(0.0, 0);
        assert!(zero.sqrt().d[0].is_infinite());
        assert!(Dual::<1>::constant(0.0)
            .pow(Dual::<1>::constant(-1.0))
            .v
            .is_infinite());
        // Trigonometry of an infinite argument is NaN in value and gradient.
        let inf = make_variable::<1>(f64::INFINITY, 0);
        assert!(inf.sin().v.is_nan() && inf.sin().d[0].is_nan());
        assert!(inf.cos().v.is_nan());
    }

    #[test]
    fn abs_min_max_clamp_select_the_branch_gradient() {
        let [x, y] = make_variables::<2>(&[-3.0, 2.0]);
        let a = x.abs();
        assert_eq!((a.v, a.d), (3.0, [-1.0, 0.0]));
        let m = x.min(y);
        assert_eq!((m.v, m.d), (-3.0, [1.0, 0.0]));
        let big = x.max(y);
        assert_eq!((big.v, big.d), (2.0, [0.0, 1.0]));
        let c = y.clamp(Dual::constant(-1.0), Dual::constant(1.0));
        assert_eq!((c.v, c.d), (1.0, [0.0, 0.0]));
        let inside = Dual::<1>::new(0.5, [1.0]).clamp(Dual::constant(-1.0), Dual::constant(1.0));
        assert_eq!(inside.d, [1.0]);
    }

    #[test]
    fn floor_ceil_and_ustep_have_zero_gradient() {
        let x = make_variable::<1>(2.7, 0);
        assert_eq!((x.floor().v, x.floor().d), (2.0, [0.0]));
        assert_eq!((x.ceil().v, x.ceil().d), (3.0, [0.0]));
        assert_eq!(Dual::<1>::new(0.0, [1.0]).ustep(0.25).v, 0.25);
        assert_eq!(Dual::<1>::new(1.0, [1.0]).ustep(0.25).v, 1.0);
        // Negative: below zero the step is 0, not the value at zero.
        assert_eq!(Dual::<1>::new(-1.0, [1.0]).ustep(0.25).v, 0.0);
        assert_eq!(Dual::<1>::new(-1.0, [1.0]).ustep(0.25).d, [0.0]);
    }

    #[test]
    fn constant_inputs_have_no_gradient() {
        // Negative: the chain rule of a constant carries no gradient, whatever the
        // derivative factor is.
        let c = Dual::<2>::constant(2.0);
        assert_eq!(chain(&c, 7.0, 0.5).d, [0.0, 0.0]);
        assert_eq!(c.exp().d, [0.0, 0.0]);
    }

    #[test]
    fn min_and_max_do_not_skip_nan() {
        // Negative: the selection is by comparison, so a NaN operand is kept.
        let nan = Dual::<1>::constant(f64::NAN);
        let one = Dual::<1>::constant(1.0);
        assert!(nan.min(one).v.is_nan());
        assert!(nan.max(one).v.is_nan());
    }

    #[test]
    fn f64_scalar_implementation_matches_lohuwika_math() {
        // TC-009-1: the `f64` maths of `Scalar` is `lohuwika-math` since LoHuWiKa#009 R1 (was
        // `std`, test `f64_scalar_implementation_matches_std`).
        let x: f64 = 0.5;
        assert_eq!(Scalar::value(&x), 0.5);
        assert_eq!(Scalar::exp(x), lohuwika_math::exp(0.5));
        assert_eq!(Scalar::pow(x, 2.0), 0.25);
        assert_eq!(Scalar::min(x, 1.0), 0.5);
        assert_eq!(Scalar::max(x, 1.0), 1.0);
        // Negative: domain errors are NaN or infinity, as for std.
        assert!(Scalar::sqrt(-1.0_f64).is_nan());
        assert!(Scalar::ln(0.0_f64).is_infinite());
    }
}
