#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
"""Reference values for crates/lohuwika-math (LoHuWiKa#005, R1).

Independent of every maths library: only +, -, *, / and comparisons on
Python's `decimal.Decimal` with 120 or more digits, plus own series
(Taylor, atanh, Machin). No `math`, no `decimal` exp/ln/sqrt/power, no
LoHuWiKa code. Each value is rounded once to the nearest double
(`float(Decimal)` rounds correctly).

Output: crates/lohuwika-math/tests/data/reference.txt, one line per value:
`<function> <x bits> <y bits or -> <expected bits>`, hex. The inputs come
from a fixed pseudo random sequence (splitmix64), so every run writes the
same file.

Run: python3 scripts/math_reference.py
"""

import struct
import sys
from decimal import Decimal, localcontext, ROUND_HALF_EVEN
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "crates/lohuwika-math/tests/data/reference.txt"
PREC = 120
PER_FUNCTION = 400


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def from_bits(b):
    return struct.unpack("<d", struct.pack("<Q", b))[0]


class SplitMix64:
    def __init__(self, seed):
        self.state = seed & 0xFFFFFFFFFFFFFFFF

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
        return z ^ (z >> 31)

    def unit(self):
        """Uniform in [0, 1), 53 bits."""
        return (self.next() >> 11) / float(1 << 53)

    def uniform(self, a, b):
        return a + (b - a) * self.unit()

    def log_uniform(self, lo_exp, hi_exp):
        """|x| = 2^e with e uniform in [lo_exp, hi_exp)."""
        e = self.uniform(lo_exp, hi_exp)
        return float(Decimal(2) ** int(e // 1)) * (1.0 + self.unit())


# ---------------------------------------------------------------- arithmetic


def dsqrt(a):
    """Square root by Newton iteration (a >= 0)."""
    if a == 0:
        return Decimal(0)
    x = Decimal(10) ** (a.adjusted() // 2)
    for _ in range(200):
        y = (x + a / x) / 2
        if y == x:
            break
        x = y
    return x


def atanh_series(t):
    """atanh(t) = t + t^3/3 + t^5/5 + ..., |t| <= 0.5."""
    t2 = t * t
    term = t
    total = t
    n = 1
    eps = Decimal(10) ** (-(localcontext_prec() + 5))
    while True:
        term *= t2
        n += 2
        add = term / n
        if abs(add) <= eps * abs(total):
            return total + add
        total += add


def localcontext_prec():
    from decimal import getcontext

    return getcontext().prec


def ln2():
    return 2 * atanh_series(Decimal(1) / 3)


def dln(a):
    """Natural log of a positive Decimal."""
    # a = m * 2^e with m in [0.75, 1.5).
    e = 0
    two = Decimal(2)
    while a >= Decimal("1.5"):
        a /= two
        e += 1
    while a < Decimal("0.75"):
        a *= two
        e -= 1
    return 2 * atanh_series((a - 1) / (a + 1)) + e * ln2()


def dexp(x):
    """e^x by Taylor series after halving."""
    if x == 0:
        return Decimal(1)
    m = 0
    r = x
    while abs(r) > Decimal("1e-3"):
        r /= 2
        m += 1
    term = Decimal(1)
    total = Decimal(1)
    n = 0
    eps = Decimal(10) ** (-(localcontext_prec() + 5))
    while True:
        n += 1
        term = term * r / n
        total += term
        if abs(term) <= eps:
            break
    for _ in range(m):
        total *= total
    return total


def pi():
    """Machin: pi = 16 atan(1/5) - 4 atan(1/239)."""

    def atan_inv(n):
        n = Decimal(n)
        x = 1 / n
        x2 = x * x
        total = x
        term = x
        k = 1
        eps = Decimal(10) ** (-(localcontext_prec() + 5))
        while True:
            term *= -x2
            k += 2
            add = term / k
            if abs(add) <= eps:
                return total + add
            total += add

    return 16 * atan_inv(5) - 4 * atan_inv(239)


def sin_cos_small(r):
    """(sin r, cos r) by Taylor series, |r| <= 1."""
    r2 = r * r
    eps = Decimal(10) ** (-(localcontext_prec() + 5))
    s = r
    term = r
    n = 1
    while True:
        term = -term * r2 / ((n + 1) * (n + 2))
        n += 2
        s += term
        if abs(term) <= eps * abs(s):
            break
    c = Decimal(1)
    term = Decimal(1)
    n = 0
    while True:
        term = -term * r2 / ((n + 1) * (n + 2))
        n += 2
        c += term
        if abs(term) <= eps:
            break
    return s, c


def dsin_cos(x):
    """(sin x, cos x) for any finite Decimal x (exact input)."""
    with localcontext() as ctx:
        # Enough digits for the reduction of |x| up to 2^1024.
        ctx.prec = 420
        p = pi()
        half_pi = p / 2
        k = (x / half_pi).to_integral_value(rounding=ROUND_HALF_EVEN)
        r = x - k * half_pi
        ctx.prec = PREC + 20
        # |r| <= pi/4; halve to speed up the series, then double angles.
        h = 0
        while abs(r) > Decimal("0.01"):
            r /= 2
            h += 1
        s, c = sin_cos_small(r)
        for _ in range(h):
            s, c = 2 * s * c, c * c - s * s
        q = int(k) % 4
        if q == 0:
            return s, c
        if q == 1:
            return c, -s
        if q == 2:
            return -s, -c
        return -c, s


def datan(x):
    """atan by argument halving and Taylor series."""
    if x == 0:
        return Decimal(0)
    neg = x < 0
    x = abs(x)
    inv = False
    if x > 1:
        x = 1 / x
        inv = True
    h = 0
    while x > Decimal("0.01"):
        # atan(x) = 2 atan(x / (1 + sqrt(1 + x^2)))
        x = x / (1 + dsqrt(1 + x * x))
        h += 1
    x2 = x * x
    term = x
    total = x
    k = 1
    eps = Decimal(10) ** (-(localcontext_prec() + 5))
    while True:
        term *= -x2
        k += 2
        add = term / k
        if abs(add) <= eps * abs(total):
            total += add
            break
        total += add
    total *= 2**h
    if inv:
        total = pi() / 2 - total
    return -total if neg else total


def dsinh_small(x):
    """sinh by Taylor series, |x| <= 1 (no cancellation)."""
    x2 = x * x
    term = x
    total = x
    n = 1
    eps = Decimal(10) ** (-(localcontext_prec() + 5))
    while True:
        term = term * x2 / ((n + 1) * (n + 2))
        n += 2
        total += term
        if abs(term) <= eps * abs(total):
            return total


def dsinh(x):
    if abs(x) <= 1:
        return dsinh_small(x)
    e = dexp(x)
    return (e - 1 / e) / 2


def dcosh(x):
    e = dexp(x)
    return (e + 1 / e) / 2


def dtanh(x):
    if abs(x) <= 1:
        s = dsinh_small(x)
        return s / dsqrt(1 + s * s)
    if abs(x) > 40:
        # tanh = +-(1 - 2 e^-2|x| + ...): rounds to +-1 in double.
        return Decimal(1) if x > 0 else Decimal(-1)
    e = dexp(2 * x)
    return (e - 1) / (e + 1)


def dcbrt(a):
    if a == 0:
        return Decimal(0)
    neg = a < 0
    a = abs(a)
    x = Decimal(10) ** (a.adjusted() // 3)
    for _ in range(400):
        y = (2 * x + a / (x * x)) / 3
        if y == x:
            break
        x = y
    return -x if neg else x


def dln1p(x):
    """ln(1+x) without forming 1+x for small x."""
    if abs(x) < Decimal("0.5"):
        return 2 * atanh_series(x / (2 + x))
    return dln(1 + x)


def dpow(x, y):
    """x^y for x > 0, or x < 0 with integer y."""
    if x < 0:
        yi = int(y)
        v = dexp(y * dln(-x))
        return -v if yi % 2 else v
    return dexp(y * dln(x))


def to_double(d):
    return float(d)


# ------------------------------------------------------------------- inputs


def inputs(name, rng):
    xs = []
    if name == "exp":
        xs += [0.5, 1.0, -1.0, 2.0, 10.0, -10.0, 100.0, 700.0, 709.7, -700.0, -740.0, -744.0, 1e-10, -1e-300]
        while len(xs) < PER_FUNCTION:
            xs.append(rng.uniform(-745.0, 709.7) if rng.unit() < 0.6 else rng.uniform(-2.0, 2.0))
    elif name == "ln":
        xs += [0.5, 2.0, 10.0, 1e-300, 5e-324, 1e300, 1.0000001, 0.9999999, 1.06, 0.94, 3.0]
        while len(xs) < PER_FUNCTION:
            u = rng.unit()
            if u < 0.4:
                xs.append(rng.uniform(0.9, 1.1))
            else:
                xs.append(rng.log_uniform(-1074, 1023))
    elif name == "ln_1p":
        xs += [1e-300, -1e-300, 1e-10, -0.5, -0.999999, 1.0, 1e300, 0.3, -0.3]
        while len(xs) < PER_FUNCTION:
            u = rng.unit()
            if u < 0.3:
                xs.append(rng.uniform(-0.99, 1.0))
            elif u < 0.6:
                v = rng.log_uniform(-60, 0)
                xs.append(-v / 2 if rng.unit() < 0.5 else v)
            else:
                xs.append(rng.log_uniform(-1, 1000))
    elif name == "powf":
        pairs = [(2.0, 0.5), (10.0, -3.0), (-2.0, 3.0), (-2.0, -2.0), (0.5, 100.5), (1e-5, 1.5), (3.0, 1e-5)]
        while len(pairs) < PER_FUNCTION:
            u = rng.unit()
            if u < 0.5:
                x = rng.uniform(0.0, 20.0)
                y = rng.uniform(-30.0, 30.0)
            elif u < 0.8:
                x = rng.log_uniform(-60, 60)
                y = rng.uniform(-4.0, 4.0)
            else:
                x = -rng.uniform(0.1, 10.0)
                y = float(int(rng.uniform(-20.0, 20.0)))
            if x == 0.0:
                continue
            pairs.append((x, y))
        return pairs
    elif name in ("sin", "cos"):
        xs += [0.1, 1.0, 3.0, 1e-8, 1e6, 1e22, 1e300, -1e300, 355.0, 1.5707963267948966, 3.141592653589793]
        while len(xs) < PER_FUNCTION:
            u = rng.unit()
            if u < 0.5:
                xs.append(rng.uniform(-10.0, 10.0))
            elif u < 0.85:
                xs.append(rng.uniform(-1e6, 1e6))
            else:
                v = rng.log_uniform(-40, 1023)
                xs.append(-v if rng.unit() < 0.5 else v)
    elif name == "atan":
        xs += [1.0, -1.0, 0.5, 2.0, 1e-20, 1e20, 1e300, 0.4375, 1.1875, 2.4375]
        while len(xs) < PER_FUNCTION:
            v = rng.log_uniform(-60, 80) if rng.unit() < 0.5 else rng.uniform(0.0, 4.0)
            xs.append(-v if rng.unit() < 0.5 else v)
    elif name == "tanh":
        xs += [0.1, 0.2554, 0.5493, 1.0, 20.0, 21.0, 1e-20, -0.3]
        while len(xs) < PER_FUNCTION:
            v = rng.uniform(0.0, 25.0) if rng.unit() < 0.7 else rng.log_uniform(-60, 0)
            xs.append(-v if rng.unit() < 0.5 else v)
    elif name in ("sinh", "cosh"):
        xs += [0.1, 1.0, 22.0, 30.0, 700.0, 709.0, 710.0, 1e-20]
        while len(xs) < PER_FUNCTION:
            u = rng.unit()
            v = rng.uniform(0.0, 710.4) if u < 0.4 else (rng.uniform(0.0, 25.0) if u < 0.8 else rng.log_uniform(-60, 0))
            xs.append(-v if rng.unit() < 0.5 else v)
    elif name == "cbrt":
        xs += [8.0, 27.0, -64.0, 2.0, 1e-310, 5e-324, 1e300, 0.001]
        while len(xs) < PER_FUNCTION:
            v = rng.log_uniform(-1074, 1023)
            xs.append(-v if rng.unit() < 0.5 else v)
    return [(x, None) for x in xs]


def reference(name, x, y):
    dx = Decimal(x)
    if name == "exp":
        return dexp(dx)
    if name == "ln":
        return dln(dx)
    if name == "ln_1p":
        return dln1p(dx)
    if name == "powf":
        return dpow(dx, Decimal(y))
    if name == "sin":
        return dsin_cos(dx)[0]
    if name == "cos":
        return dsin_cos(dx)[1]
    if name == "atan":
        return datan(dx)
    if name == "tanh":
        return dtanh(dx)
    if name == "sinh":
        return dsinh(dx)
    if name == "cosh":
        return dcosh(dx)
    if name == "cbrt":
        return dcbrt(dx)
    raise ValueError(name)


FUNCTIONS = ["exp", "ln", "ln_1p", "powf", "sin", "cos", "atan", "tanh", "sinh", "cosh", "cbrt"]


def main():
    lines = [
        "# Generated by scripts/math_reference.py. Do not edit.",
        "# <function> <x bits> <y bits or -> <expected bits>, correctly rounded.",
    ]
    for i, name in enumerate(FUNCTIONS):
        rng = SplitMix64(0x5EED_0005 + i)
        count = 0
        for x, y in inputs(name, rng):
            with localcontext() as ctx:
                ctx.prec = PREC
                v = to_double(+reference(name, x, y))
            if v != v or v in (float("inf"), float("-inf")):
                continue
            ys = "-" if y is None else f"{bits(y):016x}"
            lines.append(f"{name} {bits(x):016x} {ys} {bits(v):016x}")
            count += 1
        print(f"{name}: {count} values", file=sys.stderr)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", newline="\n")


if __name__ == "__main__":
    main()
