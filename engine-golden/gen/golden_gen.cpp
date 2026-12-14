// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//
// Golden data generator (R2). Builds every circuit that the C++ engine tests simulate (the
// circuits are copied from engine/tests/*.cpp, same parameters and Settings) and writes for
// each case:
//   <name>.csv        time column, then v(<node>) for every node (ground included, index 0 is
//                     the first node) and i(<name>) for every probed current; %.17g values,
//                     so the doubles round-trip exactly.
//   <name>.stats.csv  key,value lines: step and iteration counts and solver statistics of
//                     Result. A failing run is recorded as error,<message> instead.
// Before the cases (LoHuWiKa#009 R5) it writes <output-dir>/../maths_check.csv: 1000 inputs per
// maths function and the result of the routed C function (`std::exp` ...), which must equal
// lohuwika-math (`lohuwika_math_exp` ...) bit for bit. On a mismatch it prints
// `maths mismatch: <function> <input> <cpp bits> <rust bits>`, exits 1 and writes no case.
// Usage: golden_gen <output-dir> [case-name-filter]
#include <lohuwika/sim/circuit.hpp>

#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <exception>
#include <functional>
#include <iostream>
#include <stdexcept>
#include <tuple>
#include <string>
#include <vector>

using namespace lohuwika::sim;

extern "C" {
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
extern int lohuwika_math_route_probe;
extern const double lohuwika_math_probe_value;
}

namespace {

/** @brief Fixed pseudo random numbers (splitmix64) for the maths check. */
struct CheckRng {
    std::uint64_t s;
    std::uint64_t next() {
        s += 0x9e3779b97f4a7c15ULL;
        std::uint64_t z = s;
        z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
        z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
        return z ^ (z >> 31);
    }
    double unit() { return static_cast<double>(next() >> 11) / 9007199254740992.0; }
    /** Mix of engine-like, small, extreme and raw bit pattern inputs. */
    double input(double lo, double hi) {
        switch (next() % 4) {
        case 0: return lo + (hi - lo) * unit();
        case 1: return (lo + (hi - lo) * unit()) * 1e-3;
        case 2: {
            const std::uint64_t b = next();
            double d;
            std::memcpy(&d, &b, sizeof d);
            return d;
        }
        default: return (2.0 * unit() - 1.0) * 1e-12;
        }
    }
};

std::uint64_t bits_of(double d) {
    if (d != d)
        return 0x7ff8000000000000ULL; // every NaN counts as one value
    std::uint64_t b;
    std::memcpy(&b, &d, sizeof b);
    return b;
}

/** @brief R5: routed C maths against lohuwika-math, 1000 inputs per function. */
bool write_maths_check(const std::string &path) {
    using F1 = double (*)(double);
    struct One {
        const char *name;
        F1 cpp, rust;
        double lo, hi;
    };
    // Lambdas call the routed functions through std:: as the engine does.
    const One ones[] = {
        {"exp", [](double x) { return std::exp(x); }, lohuwika_math_exp, -750.0, 750.0},
        {"log", [](double x) { return std::log(x); }, lohuwika_math_log, 0.0, 1e6},
        {"log1p", [](double x) { return std::log1p(x); }, lohuwika_math_log1p, -1.0, 1e3},
        {"sin", [](double x) { return std::sin(x); }, lohuwika_math_sin, -1e3, 1e3},
        {"cos", [](double x) { return std::cos(x); }, lohuwika_math_cos, -1e3, 1e3},
        {"atan", [](double x) { return std::atan(x); }, lohuwika_math_atan, -1e3, 1e3},
        {"tanh", [](double x) { return std::tanh(x); }, lohuwika_math_tanh, -20.0, 20.0},
        {"sinh", [](double x) { return std::sinh(x); }, lohuwika_math_sinh, -720.0, 720.0},
        {"cosh", [](double x) { return std::cosh(x); }, lohuwika_math_cosh, -720.0, 720.0},
        {"cbrt", [](double x) { return std::cbrt(x); }, lohuwika_math_cbrt, -1e6, 1e6},
    };
    // Routing probe: a std:: function that is not routed returns its own result here.
    {
        volatile double a = 0.5;
        lohuwika_math_route_probe = 1;
        const double got[] = {std::exp(a), std::log(a),  std::log1p(a), std::sin(a),
                              std::cos(a), std::atan(a), std::tanh(a),  std::sinh(a),
                              std::cosh(a), std::cbrt(a), std::pow(a, a)};
        lohuwika_math_route_probe = 0;
        const char *names[] = {"exp",  "log",  "log1p", "sin",  "cos", "atan",
                               "tanh", "sinh", "cosh",  "cbrt", "pow"};
        const std::uint64_t want = bits_of(lohuwika_math_probe_value);
        for (int i = 0; i < 11; ++i) {
            if (bits_of(got[i]) != want) {
                std::fprintf(stderr, "maths mismatch: %s 0.5 %016llx %016llx (not routed)\n",
                             names[i], static_cast<unsigned long long>(bits_of(got[i])),
                             static_cast<unsigned long long>(want));
                return false;
            }
        }
    }
    std::string out = "function,x,y,result\n";
    char line[128];
    CheckRng rng{0x5eed0009ULL};
    auto mismatch = [](const char *f, double x, std::uint64_t c, std::uint64_t r) {
        std::fprintf(stderr, "maths mismatch: %s %.17g %016llx %016llx\n", f, x,
                     static_cast<unsigned long long>(c), static_cast<unsigned long long>(r));
    };
    for (const auto &o : ones) {
        for (int i = 0; i < 1000; ++i) {
            const double x = rng.input(o.lo, o.hi);
            const std::uint64_t c = bits_of(o.cpp(x)), r = bits_of(o.rust(x));
            if (c != r) {
                mismatch(o.name, x, c, r);
                return false;
            }
            std::snprintf(line, sizeof line, "%s,%016llx,,%016llx\n", o.name,
                          static_cast<unsigned long long>(bits_of(x)),
                          static_cast<unsigned long long>(c));
            out += line;
        }
    }
    for (int i = 0; i < 1000; ++i) {
        const double x = rng.input(0.0, 1e3), y = rng.input(-8.0, 8.0);
        const std::uint64_t c = bits_of(std::pow(x, y)), r = bits_of(lohuwika_math_pow(x, y));
        if (c != r) {
            mismatch("pow", x, c, r);
            return false;
        }
        std::snprintf(line, sizeof line, "pow,%016llx,%016llx,%016llx\n",
                      static_cast<unsigned long long>(bits_of(x)),
                      static_cast<unsigned long long>(bits_of(y)), static_cast<unsigned long long>(c));
        out += line;
    }
    FILE *f = std::fopen(path.c_str(), "wb");
    if (!f) {
        std::fprintf(stderr, "cannot write %s\n", path.c_str());
        return false;
    }
    std::fwrite(out.data(), 1, out.size(), f);
    std::fclose(f);
    return true;
}

} // namespace

namespace {

/** @brief Formula of the fitted LED strand in mA (copy of models_test.cpp). */
double formula_ma(double u, double t, double u0, double s, double k, double p) {
    const double x = (u - u0 + 0.012 * (t - 20)) / s;
    const double soft = x > 30 ? x + std::log1p(std::exp(-x)) : std::log1p(std::exp(x));
    return k * std::pow(s * soft, p);
}

/** @brief Pulse waveform helper with the fields the tests set. */
Waveform pulse(double low, double high, double delay, double rise, double fall, double on,
               double period) {
    Waveform w;
    w.pulse = true;
    w.low = low;
    w.high = high;
    w.delay = delay;
    w.rise = rise;
    w.fall = fall;
    w.on = on;
    w.period = period;
    return w;
}

Waveform trace(std::vector<WavePoint> points) {
    Waveform w;
    w.trace = std::move(points);
    return w;
}

// ---- sim_test.cpp ----------------------------------------------------------------------------

Circuit rc_circuit() {
    Circuit rc;
    rc.voltage("VIN", "0", {0, 5});
    rc.resistor("VIN", "OUT", 1000);
    rc.capacitor("OUT", "0", 1e-6);
    return rc;
}

Result sim_rc(bool adaptive, bool reuse, Method method, double stop) {
    Circuit rc = rc_circuit();
    Settings s;
    s.stop = stop;
    s.max_step = 1e-5;
    s.method = method;
    s.adaptive = adaptive;
    s.reuse_matrix = reuse;
    return rc.run(s);
}

Result sim_rlc() {
    Circuit rlc;
    rlc.voltage("P", "0", {0, 1});
    rlc.resistor("P", "Q", 100);
    rlc.inductor("Q", "OUT", 0.01);
    rlc.capacitor("OUT", "0", 1e-6);
    Settings s;
    s.stop = 0.005;
    s.max_step = 1e-5;
    return rlc.run(s);
}

Result sim_diode() {
    Circuit diode;
    diode.voltage("P", "0", {0, 5});
    diode.resistor("P", "Q", 1000);
    diode.diode("Q", "0");
    Settings s;
    s.stop = 0.001;
    s.max_step = 1e-5;
    return diode.run(s);
}

Result sim_mos() {
    Circuit mos;
    mos.voltage("SUP", "0", {0, 5});
    mos.voltage("GATE", "0", {0, 5});
    mos.resistor("SUP", "DRAIN", 100);
    mos.nmos("DRAIN", "GATE", "0", 0.02, 2.0);
    Settings s;
    s.stop = 0.001;
    s.max_step = 1e-5;
    return mos.run(s);
}

// ---- correctness_test.cpp --------------------------------------------------------------------

Result corr_gnd() {
    Circuit c;
    c.voltage("IN", "gnd", {0, 5});
    c.resistor("IN", "OuT", 1000);
    c.resistor("OuT", "GnD", 1000);
    Settings s;
    s.stop = 1e-5;
    s.max_step = 1e-6;
    return c.run(s);
}

Result corr_bdf2() {
    Circuit c;
    Waveform w = pulse(0, 1, 10.5e-6, 0, 0, 1, 2);
    w.rise = 0;
    w.fall = 0;
    c.voltage("IN", "0", w);
    c.resistor("IN", "OUT", 1000);
    c.capacitor("OUT", "0", 1e-6);
    Settings s;
    s.stop = 100e-6;
    s.max_step = 10e-6;
    s.method = Method::BDF2;
    return c.run(s);
}

Result corr_nmos() {
    Circuit c;
    Waveform w = pulse(0, 5, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6);
    c.voltage("VDD", "0", {0, 12});
    c.voltage("G", "0", w);
    c.resistor("VDD", "D", 100);
    c.nmos("D", "G", "0", .5, 2, .01);
    Settings s;
    s.stop = 70e-6;
    s.max_step = 10e-9;
    s.method = Method::BackwardEuler;
    return c.run(s);
}

Result corr_led_dc() {
    Circuit dc;
    dc.current("0", "LED", 1e-3);
    dc.diode("LED", "0", 1e-25, .0517);
    Settings s;
    s.stop = 2e-8;
    s.max_step = 2e-8;
    return dc.run(s);
}

Result corr_led_ladder(int channels) {
    Circuit c;
    Waveform w = pulse(0, 5, 1e-6, 100e-9, 100e-9, 1e-6, 4e-6);
    c.voltage("VIN", "0", {0, 24});
    c.voltage("G", "0", w);
    for (int j = 0; j < channels; ++j) {
        std::string prefix = "L" + std::to_string(j) + "_";
        c.resistor("VIN", prefix + "0", 150);
        for (int k = 0; k < 6; ++k)
            c.diode(prefix + std::to_string(k), prefix + std::to_string(k + 1), 1e-25, .0517);
        c.nmos(prefix + "6", "G", "0", .5, 2, .01);
    }
    Settings s;
    s.stop = 7e-6;
    s.max_step = 20e-9;
    s.method = Method::BackwardEuler;
    return c.run(s);
}

// ---- models_test.cpp -------------------------------------------------------------------------

Result models_pmos(bool p_type) {
    Waveform gate = pulse(0, 5, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6);
    Waveform neg_gate = gate;
    neg_gate.high = -5;
    Circuit c;
    if (p_type) {
        c.voltage("VDD", "0", {0, -12});
        c.voltage("G", "0", neg_gate);
        c.resistor("VDD", "D", 100);
        c.pmos("D", "G", "0", 0.5, -2.0, 0.01);
    } else {
        c.voltage("VDD", "0", {0, 12});
        c.voltage("G", "0", gate);
        c.resistor("VDD", "D", 100);
        c.nmos("D", "G", "0", 0.5, 2.0, 0.01);
    }
    Settings s;
    s.stop = 200e-6;
    s.max_step = 1e-7;
    s.method = Method::BackwardEuler;
    return c.run(s);
}

Result models_switch() {
    Circuit c;
    c.voltage("VIN", "0", {0, 10});
    c.resistor("VIN", "OUT", 1000);
    c.voltage("CTRL", "0", trace({{0, 0}, {100e-6, 5}, {200e-6, 0}}));
    c.voltage_switch("OUT", "0", "CTRL", "0", 1.0, 1e6, 2.5, 0.5);
    Settings s;
    s.stop = 200e-6;
    s.max_step = 1e-7;
    return c.run(s);
}

Result models_switch_threshold(bool initially_on, double hysteresis) {
    Circuit c;
    c.voltage("VIN", "0", {0, 10});
    c.resistor("VIN", "OUT", 1000);
    Waveform ctrl;
    ctrl.trace = {{0, initially_on ? 5.0 : 0.0}, {10e-6, 2.5}};
    for (int i = 0; i < 80; ++i)
        ctrl.trace.push_back({11e-6 + i * 1e-6, 2.5 + (i % 2 ? 0.05 : -0.05)});
    if (hysteresis > 0) {
        c.voltage("CTRL", "0", ctrl);
        c.voltage_switch("OUT", "0", "CTRL", "0", 1.0, 1e6, 2.5, hysteresis, initially_on);
    } else {
        c.voltage("CTRL", "0", {0, 2.5});
        c.voltage_switch("OUT", "0", "CTRL", "0", 1.0, 1e6, 2.5, 0.0);
    }
    Settings s;
    s.stop = 100e-6;
    s.max_step = 1e-7;
    return c.run(s);
}

Result models_gate_driver(int variant) {
    Waveform in = pulse(0, 3.3, 1e-6, 1e-9, 1e-9, 5e-6, 10e-6);
    Settings s;
    s.stop = 10e-6;
    s.max_step = 1e-9;
    s.method = Method::BackwardEuler;
    Circuit c;
    if (variant == 0) {
        c.voltage("VDD", "0", {0, 12});
        c.voltage("IN", "0", in);
        c.gate_driver("IN", "OUT", "VDD", "0");
        c.resistor("OUT", "0", 7);
    } else if (variant == 1) {
        c.voltage("VDD", "0", {0, 12});
        c.voltage("IN", "0", {0, 0});
        c.gate_driver("IN", "OUT", "VDD", "0");
        c.resistor("VDD", "OUT", 7);
    } else {
        c.voltage("VDD", "0", {0, 12});
        c.voltage("IN", "0", in);
        c.gate_driver("IN", "OUT", "VDD", "0");
        c.resistor("OUT", "G", 15);
        c.capacitor("G", "0", 2e-9);
    }
    return c.run(s);
}

Result models_led_curve(double u0, double sc, double k, double p, double du) {
    LedCurve curve;
    curve.k = k;
    curve.u0 = u0;
    curve.s = sc;
    curve.p = p;
    const double u = u0 + du;
    const double expected = formula_ma(u, 20, u0, sc, k, p) * 1e-3;
    const double rs = 0.1;
    Circuit c;
    c.voltage("VS", "0", {0, u + rs * expected});
    c.resistor("VS", "A", rs);
    c.led_strand("A", "0", curve, "LED");
    Settings s;
    s.stop = 1e-6;
    s.max_step = 1e-7;
    return c.run(s);
}

Result models_switch_timing(bool adaptive) {
    Circuit c;
    c.voltage("ctl", "0", trace({{0, 0}, {1e-3, 1}}));
    c.voltage("vs", "0", trace({{0, 1}, {1e-3, 1}}));
    c.voltage_switch("vs", "o", "ctl", "0", 1e-3, 1e9, 0.5137, 0.0);
    c.resistor("o", "0", 1e3);
    Settings s;
    s.stop = 1e-3;
    s.max_step = 10e-6;
    s.adaptive = adaptive;
    return c.run(s);
}

Result models_time_breakpoint(bool with_bp) {
    const double t0 = 0.4567e-3;
    Circuit c;
    c.behavioural_current("0", "a", {Circuit::time_control},
                          [=](const std::vector<double> &v) { return v[0] > t0 ? 1e-3 : 0.0; });
    c.resistor("a", "0", 1e3);
    c.capacitor("a", "0", 1e-6);
    if (with_bp)
        c.breakpoint(t0);
    Settings s;
    s.stop = 3e-3;
    s.max_step = 10e-6;
    s.adaptive = true;
    s.rel_tol = 1e-4;
    s.abs_tol = 1e-9;
    return c.run(s);
}

Result models_operating_point(bool op) {
    Circuit c;
    c.voltage("vs", "0", trace({{0, 5}, {1e-3, 5}}));
    c.resistor("vs", "a", 1e3);
    c.diode("a", "0", 1e-14);
    c.capacitor("a", "0", 1e-6);
    c.resistor("vs", "l", 10);
    c.inductor("l", "m", 1e-3);
    c.resistor("m", "0", 10);
    c.capacitor("vs", "f", 1e-9);
    c.resistor("f", "g", 1e3);
    c.capacitor("g", "0", 1e-9);
    Settings s;
    s.stop = 1e-4;
    s.max_step = 1e-6;
    s.adaptive = true;
    s.operating_point = op;
    return c.run(s);
}

Result models_bjt(bool npn, double vin) {
    Circuit c;
    c.voltage("vcc", "0", trace({{0, 5.0}, {1e-3, 5.0}}));
    c.voltage("in", "0", trace({{0, vin}, {1e-3, vin}}));
    c.resistor("in", "b", 10e3);
    if (npn) {
        c.resistor("vcc", "c", 1e3);
        c.npn("c", "b", "0", 1e-15, 100, 1);
    } else {
        c.pnp("c", "b", "vcc", 1e-15, 100, 1);
        c.resistor("c", "0", 1e3);
    }
    Settings st;
    st.stop = 1e-3;
    st.max_step = 1e-5;
    st.adaptive = true;
    st.abs_tol = 1e-9;
    return c.run(st);
}

// ---- solver_fix_test.cpp ---------------------------------------------------------------------

Result sf_npn() {
    Circuit c;
    c.voltage("VCC", "0", {0, 5});
    c.resistor("VCC", "B", 1000);
    c.resistor("VCC", "C", 1000);
    c.npn("C", "B", "0");
    Settings s;
    s.stop = 1e-5;
    s.max_step = 1e-6;
    return c.run(s);
}

Result sf_gmin() {
    Circuit c;
    c.voltage("VDD", "0", {0, 12});
    c.voltage("G", "0", {0, 0});
    c.nmos("VDD", "G", "S", 0.1, 2.0);
    c.capacitor("S", "X", 1e-9);
    c.resistor("X", "0", 1000);
    Settings s;
    s.stop = 1e-6;
    s.max_step = 1e-7;
    return c.run(s);
}

Result sf_trap_restart() {
    Circuit c;
    Waveform w = pulse(0, 1, 1e-6, 0, 0, 1, 2);
    c.voltage("IN", "0", w);
    c.resistor("IN", "OUT", 1e-3);
    c.capacitor("OUT", "0", 1e-9);
    Settings s;
    s.stop = 3e-6;
    s.max_step = 1e-7;
    s.method = Method::Trapezoid;
    return c.run(s);
}

Result sf_current_pwl() {
    Circuit c;
    c.current("0", "N", trace({{0, 0}, {1e-3, 1e-3}, {2e-3, 0.5e-3}}));
    c.resistor("N", "0", 1000);
    Settings s;
    s.stop = 2e-3;
    s.max_step = 1e-4;
    return c.run(s);
}

Result sf_pulse_count(int cycles) {
    Waveform w = pulse(0, 1e-3, 0, 0, 0, 0.5e-3, 1e-3);
    w.cycles = cycles;
    Circuit c;
    c.current("0", "N", w);
    c.resistor("N", "0", 1000);
    Settings s;
    s.stop = 4e-3;
    s.max_step = 1e-4;
    return c.run(s);
}

Result sf_sine() {
    Waveform w;
    w.sine = true;
    w.low = 1;
    w.high = 2;
    w.freq = 1e3;
    w.delay = 1e-4;
    w.damping = 500;
    w.phase = 30;
    Circuit c;
    c.voltage("S", "0", w);
    c.resistor("S", "0", 1000);
    Waveform iw = w;
    iw.low = 0;
    iw.high = 1e-3;
    c.current("0", "T", iw);
    c.resistor("T", "0", 1000);
    Settings s;
    s.stop = 2e-3;
    s.max_step = 1e-5;
    return c.run(s);
}

Result sf_zener(const DiodeParams &m, double supply, double r) {
    Circuit c;
    c.voltage("P", "0", {0, -supply});
    c.resistor("P", "A", r);
    c.diode("A", "0", m);
    Settings s;
    s.stop = 1e-5;
    s.max_step = 1e-6;
    return c.run(s);
}

Result sf_breakdown_fwd_rev(bool breakdown, double supply) {
    DiodeParams m;
    m.is = 1e-14;
    m.bv = 5.1;
    m.ibv = 5e-3;
    Circuit c;
    c.voltage("P", "0", {0, supply});
    c.resistor("P", "A", 1000);
    if (breakdown)
        c.diode("A", "0", m);
    else
        c.diode("A", "0", 1e-14, 0.02585);
    Settings s;
    s.stop = 1e-5;
    s.max_step = 1e-6;
    return c.run(s);
}

Result sf_bjt_vt(double vt) {
    Circuit c;
    c.voltage("B", "0", {0, 0.65});
    c.voltage("C", "0", {0, 5}, "vc");
    c.npn("C", "B", "0", 1e-12, 100, 2, vt);
    Settings s;
    s.stop = 1e-5;
    s.max_step = 1e-6;
    return c.run(s);
}

Result sf_rl_probe() {
    Circuit c;
    c.voltage("V", "0", {0, 5}, "v1");
    c.resistor("V", "X", 10);
    c.inductor("X", "0", 1e-3, "l1");
    Settings s;
    s.stop = 1e-3;
    s.max_step = 1e-6;
    return c.run(s);
}

Result sf_ammeter_probe() {
    Circuit d;
    d.voltage("V", "0", {0, 5});
    const std::string meter = d.ammeter("V", "Y");
    d.resistor("Y", "0", 100);
    d.probe_current(meter, "im");
    Settings s;
    s.stop = 1e-3;
    s.max_step = 1e-6;
    return d.run(s);
}

Result sf_initial_voltage() {
    Circuit c;
    c.capacitor("N", "0", 1e-6);
    c.resistor("N", "0", 1000);
    c.initial_voltage("N", 2.0);
    Settings s;
    s.stop = 1e-3;
    s.max_step = 1e-5;
    s.adaptive = false;
    return c.run(s);
}

Result sf_cjo(Method method, double peak) {
    Circuit c;
    Waveform w = trace({{0, 0}, {1e-6, 0}, {2e-6, peak}, {3e-6, peak}, {4e-6, 0}, {5e-6, 0}});
    c.voltage("A", "0", w, "vs");
    DiodeParams d;
    d.is = 1e-30;
    d.cjo = 10e-12;
    d.vj = 0.7;
    d.m = 0.4;
    d.fc = 0.5;
    c.diode("A", "0", d);
    Settings s;
    s.stop = 5e-6;
    s.max_step = 5e-9;
    s.method = method;
    return c.run(s);
}

Result sf_tt_recovery() {
    Circuit c;
    Waveform w = pulse(10, -50, 100e-9, 1e-9, 1e-9, 1e-3, 2e-3);
    c.voltage("P", "0", w);
    c.resistor("P", "A", 1000);
    DiodeParams d;
    d.is = 1e-14;
    d.tt = 1e-6;
    c.diode("A", "0", d);
    Settings s;
    s.stop = 400e-9;
    s.max_step = 0.5e-9;
    s.operating_point = true;
    return c.run(s);
}

Result sf_bjt_inverter(bool with_params) {
    Circuit c;
    Waveform w = pulse(0, 5, 1e-6, 10e-9, 10e-9, 2e-6, 5e-6);
    c.voltage("IN", "0", w);
    c.voltage("VCC", "0", {0, 5});
    c.resistor("IN", "B", 10000);
    c.resistor("VCC", "C", 1000);
    c.capacitor("C", "0", 10e-12);
    if (with_params) {
        BjtParams m;
        m.is = 1e-14;
        m.bf = 200;
        m.br = 2;
        c.npn("C", "B", "0", m);
    } else {
        c.npn("C", "B", "0", 1e-14, 200, 2);
    }
    Settings s;
    s.stop = 5e-6;
    s.max_step = 5e-9;
    s.adaptive = true;
    return c.run(s);
}

Result sf_bjt_junction_charge(bool npn_type) {
    const double sgn = npn_type ? 1 : -1;
    Circuit c;
    c.voltage("B", "0", trace({{0, 0}, {1e-6, 0}, {2e-6, -3 * sgn}, {3e-6, -3 * sgn}}), "vb");
    BjtParams m;
    m.is = 1e-30;
    m.cje = 4e-12;
    m.vje = 0.8;
    m.mje = 0.35;
    m.cjc = 2e-12;
    m.vjc = 0.6;
    m.mjc = 0.3;
    if (npn_type)
        c.npn("0", "B", "0", m);
    else
        c.pnp("0", "B", "0", m);
    Settings s;
    s.stop = 3e-6;
    s.max_step = 5e-9;
    return c.run(s);
}

// ---- trace_test.cpp --------------------------------------------------------------------------

Result trace_driver() {
    Waveform w;
    w.trace = {{0, 0}, {0.0002, 0}, {0.0002001, 3.3}, {0.0006, 3.3}, {0.0006001, 0}};
    Circuit c;
    c.trace_driver("OUT", "DRIVE", w.trace, 40);
    c.resistor("OUT", "0", 1000);
    c.capacitor("OUT", "0", 1e-8);
    Settings s;
    s.stop = 0.001;
    s.max_step = 1e-5;
    s.adaptive = false;
    return c.run(s);
}

// ---- benchmark set (sizes as in engine/apps/batch_bench) -------------------------------------

/** @brief RC ladder: n sections of 1 kOhm series and 1 uF shunt, 1 V step at t = 0. */
Result bench_rc_ladder(int n) {
    Circuit c;
    c.voltage("IN", "0", {0, 1});
    std::string prev = "IN";
    for (int i = 1; i <= n; ++i) {
        const std::string node = "n" + std::to_string(i);
        c.resistor(prev, node, 1000);
        c.capacitor(node, "0", 1e-6);
        prev = node;
    }
    Settings s;
    s.stop = 1e-3;
    s.max_step = 2e-6;
    return c.run(s);
}

/** @brief Diode chain: 20 forward-biased junctions in series from a 5 V supply. */
Result bench_diode_chain(int n) {
    Circuit c;
    c.voltage("P", "0", {0, 5});
    c.resistor("P", "d0", 1000);
    for (int i = 0; i < n; ++i)
        c.diode("d" + std::to_string(i), "d" + std::to_string(i + 1), 1e-14, 0.02585);
    c.resistor("d" + std::to_string(n), "0", 100);
    Settings s;
    s.stop = 1e-4;
    s.max_step = 1e-6;
    s.adaptive = true;
    return c.run(s);
}

/** @brief Gate-driven NMOS ladder: a 12 V rail, n resistor-loaded NMOS stages in parallel. */
Result bench_mos_bank(int n) {
    Circuit c;
    c.voltage("VDD", "0", {0, 12});
    c.voltage("G", "0", pulse(0, 5, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6));
    for (int i = 0; i < n; ++i) {
        const std::string id = std::to_string(i);
        c.resistor("VDD", "D" + id, 100);
        c.nmos("D" + id, "G", "0", 0.5, 2, 0.01);
    }
    Settings s;
    s.stop = 70e-6;
    s.max_step = 1e-7;
    s.method = Method::BackwardEuler;
    return c.run(s);
}

// ---- driver ----------------------------------------------------------------------------------

struct Case {
    std::string name;
    std::function<Result()> run;
};

std::vector<Case> cases() {
    std::vector<Case> v;
    v.push_back({"sim_rc_fixed", [] { return sim_rc(false, false, Method::Trapezoid, 0.005); }});
    v.push_back({"sim_rc_adaptive", [] { return sim_rc(true, false, Method::Trapezoid, 0.005); }});
    v.push_back({"sim_rc_reuse", [] { return sim_rc(false, true, Method::Trapezoid, 0.005); }});
    v.push_back({"sim_rc_bdf2", [] { return sim_rc(false, false, Method::BDF2, 0.005); }});
    v.push_back({"sim_rlc", sim_rlc});
    v.push_back({"sim_diode", sim_diode});
    v.push_back({"sim_mos", sim_mos});
    v.push_back({"correctness_gnd", corr_gnd});
    v.push_back({"correctness_bdf2", corr_bdf2});
    v.push_back({"correctness_nmos", corr_nmos});
    v.push_back({"correctness_led_dc", corr_led_dc});
    v.push_back({"correctness_led_ladder1", [] { return corr_led_ladder(1); }});
    v.push_back({"correctness_led_ladder6", [] { return corr_led_ladder(6); }});
    v.push_back({"models_pmos_nmos_mirror", [] { return models_pmos(false); }});
    v.push_back({"models_pmos_pmos_mirror", [] { return models_pmos(true); }});
    v.push_back({"models_switch", models_switch});
    v.push_back({"models_switch_threshold_off", [] { return models_switch_threshold(false, 0.1); }});
    v.push_back({"models_switch_threshold_on", [] { return models_switch_threshold(true, 0.1); }});
    v.push_back({"models_switch_threshold_zero_hyst", [] { return models_switch_threshold(false, 0); }});
    v.push_back({"models_gate_driver_load", [] { return models_gate_driver(0); }});
    v.push_back({"models_gate_driver_pullup", [] { return models_gate_driver(1); }});
    v.push_back({"models_gate_driver_gate", [] { return models_gate_driver(2); }});
    for (const auto &[tag, u0, sc, k, p] :
         {std::tuple{"A", 15.0, 0.25, 200.0, 1.1}, std::tuple{"B", 9.0, 0.15, 120.0, 1.2}})
        for (double du : {1.0, 5.0, 9.0}) {
            const std::string n = std::string("models_led_curve") + tag + "_" +
                                  std::to_string(static_cast<int>(du));
            v.push_back({n, [=] { return models_led_curve(u0, sc, k, p, du); }});
        }
    v.push_back({"models_switch_timing_fixed", [] { return models_switch_timing(false); }});
    v.push_back({"models_switch_timing_adaptive", [] { return models_switch_timing(true); }});
    v.push_back({"models_time_breakpoint_with", [] { return models_time_breakpoint(true); }});
    v.push_back({"models_time_breakpoint_without", [] { return models_time_breakpoint(false); }});
    v.push_back({"models_operating_point_on", [] { return models_operating_point(true); }});
    v.push_back({"models_operating_point_off", [] { return models_operating_point(false); }});
    v.push_back({"models_bjt_npn_active", [] { return models_bjt(true, 1.0); }});
    v.push_back({"models_bjt_npn_sat", [] { return models_bjt(true, 4.0); }});
    v.push_back({"models_bjt_pnp_active", [] { return models_bjt(false, 4.0); }});
    v.push_back({"models_bjt_pnp_sat", [] { return models_bjt(false, 0.0); }});
    v.push_back({"solver_npn_vbe", sf_npn});
    v.push_back({"solver_gmin_offnmos", sf_gmin});
    v.push_back({"solver_trap_restart", sf_trap_restart});
    v.push_back({"solver_current_pwl", sf_current_pwl});
    v.push_back({"solver_pulse_count2", [] { return sf_pulse_count(2); }});
    v.push_back({"solver_pulse_forever", [] { return sf_pulse_count(0); }});
    v.push_back({"solver_sine", sf_sine});
    v.push_back({"solver_zener_ibv", [] {
                     DiodeParams m;
                     m.is = 1e-14;
                     m.bv = 5.1;
                     m.ibv = 5e-3;
                     return sf_zener(m, 10, (10 - 5.1) / 5e-3);
                 }});
    v.push_back({"solver_zener_nbv", [] {
                     DiodeParams m2;
                     m2.is = 1e-14;
                     m2.bv = 12;
                     m2.ibv = 1e-3;
                     m2.nbv = 2;
                     return sf_zener(m2, 20, 600);
                 }});
    v.push_back({"solver_breakdown_fwd", [] { return sf_breakdown_fwd_rev(true, 5); }});
    v.push_back({"solver_plain_fwd", [] { return sf_breakdown_fwd_rev(false, 5); }});
    v.push_back({"solver_breakdown_rev", [] { return sf_breakdown_fwd_rev(true, -3); }});
    v.push_back({"solver_plain_rev", [] { return sf_breakdown_fwd_rev(false, -3); }});
    v.push_back({"solver_bjt_vt_0p02585", [] { return sf_bjt_vt(0.02585); }});
    v.push_back({"solver_bjt_vt_0p0517", [] { return sf_bjt_vt(0.0517); }});
    v.push_back({"solver_rl_probe", sf_rl_probe});
    v.push_back({"solver_ammeter_probe", sf_ammeter_probe});
    v.push_back({"solver_initial_voltage", sf_initial_voltage});
    for (const Method m : {Method::Trapezoid, Method::BackwardEuler, Method::BDF2})
        for (const double peak : {-5.0, 0.6}) {
            const std::string n = std::string("solver_cjo_m") + std::to_string(static_cast<int>(m)) +
                                  (peak < 0 ? "_neg" : "_pos");
            v.push_back({n, [=] { return sf_cjo(m, peak); }});
        }
    v.push_back({"solver_tt_recovery", sf_tt_recovery});
    v.push_back({"solver_bjt_no_charge_params", [] { return sf_bjt_inverter(false); }});
    v.push_back({"solver_bjt_params_inverter", [] { return sf_bjt_inverter(true); }});
    v.push_back({"solver_bjt_charge_npn", [] { return sf_bjt_junction_charge(true); }});
    v.push_back({"solver_bjt_charge_pnp", [] { return sf_bjt_junction_charge(false); }});
    v.push_back({"trace_driver", trace_driver});
    for (int n : {10, 100})
        v.push_back({"bench_rc_ladder_" + std::to_string(n), [=] { return bench_rc_ladder(n); }});
    v.push_back({"bench_diode_chain_20", [] { return bench_diode_chain(20); }});
    for (int n : {4, 32})
        v.push_back({"bench_mos_bank_" + std::to_string(n), [=] { return bench_mos_bank(n); }});
    return v;
}

void write_result(const std::string &dir, const std::string &name, const Result &r) {
    const std::string csv = dir + "/" + name + ".csv";
    FILE *f = std::fopen(csv.c_str(), "wb");
    if (!f)
        throw std::runtime_error("cannot write " + csv);
    std::fprintf(f, "time");
    for (const auto &n : r.nodes)
        std::fprintf(f, ",v(%s)", n.c_str());
    for (const auto &n : r.currents)
        std::fprintf(f, ",i(%s)", n.c_str());
    std::fprintf(f, "\n");
    for (const auto &s : r.samples) {
        std::fprintf(f, "%.17g", s.time);
        for (double v : s.volts)
            std::fprintf(f, ",%.17g", v);
        for (double a : s.amps)
            std::fprintf(f, ",%.17g", a);
        std::fprintf(f, "\n");
    }
    std::fclose(f);

    FILE *st = std::fopen((dir + "/" + name + ".stats.csv").c_str(), "wb");
    if (!st)
        throw std::runtime_error("cannot write stats of " + name);
    std::fprintf(st, "key,value\n");
    std::fprintf(st, "samples,%zu\n", r.samples.size());
    std::fprintf(st, "accepted,%u\n", r.accepted);
    std::fprintf(st, "rejected,%u\n", r.rejected);
    std::fprintf(st, "newton_iterations,%u\n", r.newton_iterations);
    std::fprintf(st, "matrix_reuses,%u\n", r.matrix_reuses);
    std::fprintf(st, "switch_events,%u\n", r.switch_events);
    std::fprintf(st, "post_switch_skipped,%u\n", r.post_switch_skipped);
    std::fprintf(st, "sparse_symbolic_analyses,%u\n", r.sparse_symbolic_analyses);
    std::fprintf(st, "sparse_fallbacks,%u\n", r.sparse_fallbacks);
    std::fprintf(st, "plan_builds,%u\n", r.plan_builds);
    std::fprintf(st, "plan_fallbacks,%u\n", r.plan_fallbacks);
    std::fprintf(st, "backend,%s\n", r.backend.c_str());
    std::fprintf(st, "operating_point,%d\n", r.operating_point ? 1 : 0);
    std::fclose(st);
}

} // namespace

int main(int argc, char **argv) {
    if (argc < 2) {
        std::cerr << "usage: golden_gen <output-dir> [case-name-filter]\n";
        return 2;
    }
    const std::string dir = argv[1];
    const std::string filter = argc > 2 ? argv[2] : "";
    if (!write_maths_check(dir + "/../maths_check.csv"))
        return 1;
    int failures = 0, written = 0;
    for (const auto &c : cases()) {
        if (!filter.empty() && c.name.find(filter) == std::string::npos)
            continue;
        try {
            write_result(dir, c.name, c.run());
            ++written;
        } catch (const std::exception &e) {
            ++failures;
            const std::string msg = e.what();
            FILE *st = std::fopen((dir + "/" + c.name + ".stats.csv").c_str(), "wb");
            if (st) {
                std::fprintf(st, "key,value\nerror,%s\n", msg.c_str());
                std::fclose(st);
            }
            std::cerr << c.name << ": error: " << msg << "\n";
        }
    }
    std::cout << "written " << written << " cases, " << failures << " with exception\n";
    return 0;
}
