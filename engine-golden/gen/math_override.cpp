// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
// LoHuWiKa#009 R4: the C library maths functions of the C++ engine (`759ab38`, sources not
// changed) and of the generator go to lohuwika-math. This object file defines the C names; the
// linker takes them before the system maths library (glibc libm, UCRT). Built with
// `-fno-builtin-<name>` (CMakeLists.txt), so the compiler neither folds nor inlines them.
// No <cmath> here: its declarations would clash with these definitions.
//
// Routing probe (R5): while `lohuwika_math_route_probe` is not 0, every override returns
// LOHUWIKA_MATH_PROBE_VALUE. golden_gen sets it, calls each std:: function once and so sees a
// function that still goes to the system library, even where that library gives the same bits
// as lohuwika-math (glibc uses the same ARM routines for exp, log and pow). Costs one load and
// branch per call in the generator only.

extern "C" {
int lohuwika_math_route_probe = 0;
extern const double lohuwika_math_probe_value = -1.2345678901234567e77;

double lohuwika_math_exp(double);
double lohuwika_math_log(double);
double lohuwika_math_log1p(double);
double lohuwika_math_pow(double, double);
double lohuwika_math_sin(double);
double lohuwika_math_cos(double);
double lohuwika_math_atan(double);
double lohuwika_math_tanh(double);
double lohuwika_math_sinh(double);
double lohuwika_math_cosh(double);
double lohuwika_math_cbrt(double);

double exp(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_exp(x); }
double log(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_log(x); }
double log1p(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_log1p(x); }
double pow(double x, double y) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_pow(x, y); }
double sin(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_sin(x); }
double cos(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_cos(x); }
double atan(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_atan(x); }
double tanh(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_tanh(x); }
double sinh(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_sinh(x); }
double cosh(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_cosh(x); }
double cbrt(double x) { return lohuwika_math_route_probe ? lohuwika_math_probe_value : lohuwika_math_cbrt(x); }
}
