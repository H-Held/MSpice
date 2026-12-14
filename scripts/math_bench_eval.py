#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
"""R6 evaluation for crates/lohuwika-math (LoHuWiKa#005, checks C11 and C12).

Input: saved outputs of `math_bench`, at least 5 program runs per system.

    python3 scripts/math_bench_eval.py --system linux run1.txt ... \\
        --system windows run1.txt ...

Per function and system: median of the factor and of the library time.
Fails (exit 1) when a median factor is over 1.70 or the library time of
the slower system is over 1.35 times the faster system. Prints one table
line per function and one `over limit:` line per failure.

`--scale <system>:<function>:<factor>` multiplies the library time of one
function on one system before the evaluation (negative check C12).
"""

import argparse
import re
import statistics
import sys

FACTOR_LIMIT = 1.70  # R6, Henry, decision 2026-12-08-005 (was 1.15)
SYSTEM_LIMIT = 1.35
MIN_RUNS = 5
LINE = re.compile(r"^(\w+)\s+std\s+([\d.]+) ns lib\s+([\d.]+) ns factor ([\d.]+)$")


def read_run(path):
    rows = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = LINE.match(line.strip())
            if m:
                rows[m.group(1)] = (float(m.group(2)), float(m.group(3)))
    if not rows:
        raise SystemExit(f"{path}: no math_bench lines")
    return rows


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--system", nargs="+", action="append", required=True, metavar=("NAME", "FILE"))
    p.add_argument("--scale", action="append", default=[], metavar="SYSTEM:FUNCTION:FACTOR")
    args = p.parse_args(argv)

    scale = {}
    for s in args.scale:
        system, function, factor = s.split(":")
        scale[(system, function)] = float(factor)

    systems = {}
    for group in args.system:
        name, files = group[0], group[1:]
        if len(files) < MIN_RUNS:
            raise SystemExit(f"{name}: {len(files)} runs, need at least {MIN_RUNS}")
        systems[name] = [read_run(f) for f in files]

    functions = list(next(iter(systems.values()))[0].keys())
    failures = []
    header = "function " + " ".join(f"{n}_factor {n}_lib_ns" for n in systems) + " slower/faster"
    print(header)
    for fn in functions:
        cells = []
        libs = {}
        for name, runs in systems.items():
            s = scale.get((name, fn), 1.0)
            factors = []
            times = []
            for run in runs:
                if fn not in run:
                    raise SystemExit(f"{name}: function {fn} missing in a run")
                std_ns, lib_ns = run[fn]
                lib_ns *= s
                factors.append(lib_ns / std_ns)
                times.append(lib_ns)
            factor = statistics.median(factors)
            lib = statistics.median(times)
            libs[name] = lib
            cells.append(f"{factor:.3f} {lib:.3f}")
            if factor > FACTOR_LIMIT:
                failures.append(f"over limit: {fn} on {name}: factor {factor:.3f} > {FACTOR_LIMIT}")
        ratio = max(libs.values()) / min(libs.values())
        if ratio > SYSTEM_LIMIT:
            failures.append(f"over limit: {fn}: slower system {ratio:.3f} times the faster > {SYSTEM_LIMIT}")
        print(f"{fn} " + " ".join(cells) + f" {ratio:.3f}")
    for f in failures:
        print(f)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
