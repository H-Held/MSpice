// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
// MSpice#009 R4: the C library maths functions of the C++ engine (`759ab38`, sources not
// changed) and of the generator go to mspice-math. This object file defines the C names; the
// linker takes them before the system maths library (glibc libm, UCRT). Built with
// `-fno-builtin-<name>` (CMakeLists.txt), so the compiler neither folds nor inlines them.
// No <cmath> here: its declarations would clash with these definitions.
//
// Routing probe (R5): while `mspice_math_route_probe` is not 0, every override returns
// MSPICE_MATH_PROBE_VALUE. golden_gen sets it, calls each std:: function once and so sees a
// function that still goes to the system library, even where that library gives the same bits
// as mspice-math (glibc uses the same ARM routines for exp, log and pow). Costs one load and
// branch per call in the generator only.

extern "C" {
int mspice_math_route_probe = 0;
extern const double mspice_math_probe_value = -1.2345678901234567e77;

double mspice_math_exp(double);
double mspice_math_log(double);
double mspice_math_log1p(double);
double mspice_math_pow(double, double);
double mspice_math_sin(double);
double mspice_math_cos(double);
double mspice_math_atan(double);
double mspice_math_tanh(double);
double mspice_math_sinh(double);
double mspice_math_cosh(double);
double mspice_math_cbrt(double);

double exp(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_exp(x); }
double log(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_log(x); }
double log1p(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_log1p(x); }
double pow(double x, double y) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_pow(x, y); }
double sin(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_sin(x); }
double cos(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_cos(x); }
double atan(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_atan(x); }
double tanh(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_tanh(x); }
double sinh(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_sinh(x); }
double cosh(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_cosh(x); }
double cbrt(double x) { return mspice_math_route_probe ? mspice_math_probe_value : mspice_math_cbrt(x); }
}
