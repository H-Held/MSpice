// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
/**
 * @file bench_time.cpp
 * @brief Timing of the benchmark golden circuits with the C++ engine (counterpart of
 *        crates/lohuwika-core/examples/bench_circuits.rs; same circuits and settings).
 *
 * Usage: bench_time <case> [runs=7]
 * Prints `<case> <runs> <median_ms> <min_ms> <max_ms> <samples>`; the first run is a warm-up.
 */
#include <lohuwika/sim/circuit.hpp>

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

using namespace lohuwika::sim;

namespace {

Waveform dc(double v) {
    Waveform w;
    w.high = v;
    return w;
}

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

Result bench_rc_ladder(int n) {
    Circuit c;
    c.voltage("IN", "0", dc(1.0));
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

Result bench_diode_chain(int n) {
    Circuit c;
    c.voltage("P", "0", dc(5.0));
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

Result bench_mos_bank(int n) {
    Circuit c;
    c.voltage("VDD", "0", dc(12.0));
    c.voltage("G", "0", pulse(0, 5, 10e-6, 100e-9, 100e-9, 50e-6, 100e-6));
    for (int i = 0; i < n; ++i) {
        const std::string d = "D" + std::to_string(i);
        c.resistor("VDD", d, 100);
        c.nmos(d, "G", "0", 0.5, 2, 0.01);
    }
    Settings s;
    s.stop = 70e-6;
    s.max_step = 1e-7;
    s.method = Method::BackwardEuler;
    return c.run(s);
}

} // namespace

int main(int argc, char **argv) {
    if (argc < 2) {
        std::fprintf(stderr, "usage: bench_time <case> [runs]\n");
        return 2;
    }
    const std::string name = argv[1];
    const int runs = argc > 2 ? std::atoi(argv[2]) : 7;
    auto build = [&]() -> Result {
        if (name == "bench_rc_ladder_10") return bench_rc_ladder(10);
        if (name == "bench_rc_ladder_100") return bench_rc_ladder(100);
        if (name == "bench_diode_chain_20") return bench_diode_chain(20);
        if (name == "bench_mos_bank_4") return bench_mos_bank(4);
        if (name == "bench_mos_bank_32") return bench_mos_bank(32);
        std::fprintf(stderr, "unknown case '%s'\n", name.c_str());
        std::exit(2);
    };
    const Result warm = build();
    std::vector<double> ms;
    for (int r = 0; r < runs; ++r) {
        const auto t0 = std::chrono::steady_clock::now();
        const Result res = build();
        ms.push_back(std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count());
        if (res.samples.size() != warm.samples.size())
            return 1;
    }
    std::sort(ms.begin(), ms.end());
    std::printf("%s %d %.3f %.3f %.3f %zu\n", name.c_str(), runs, ms[ms.size() / 2], ms.front(),
                ms.back(), warm.samples.size());
    return 0;
}
