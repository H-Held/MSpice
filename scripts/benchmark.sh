#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# Performance comparison of the C++ reference (engine/) and the Rust port (phase R3
# acceptance). The C++ code was removed in phase R4; build the C++ binaries from commit
# 759ab38 (see engine-golden/README.md). Prints Markdown tables with medians; the results are copied to
# engine-golden/BENCHMARK.md by hand together with the machine and compiler versions.
#
# Binaries (all release builds, built beforehand):
#   LOHUWIKA_CPP_CLI    C++ lohuwika.exe            (engine, target lohuwika_cli)
#   LOHUWIKA_CPP_BENCH  C++ bench_time.exe         (engine-golden/gen, target bench_time)
#   LOHUWIKA_CPP_BATCH  C++ lohuwika_batch_bench.exe (engine, target lohuwika_batch_bench; needs libgomp on PATH)
#   LOHUWIKA_RUST_CLI   Rust lohuwika.exe            (cargo build --release -p lohuwika-cli)
#   LOHUWIKA_RUST_BENCH Rust bench_circuits.exe    (cargo build --release -p lohuwika-core --example bench_circuits)
#   LOHUWIKA_RUST_BATCH Rust batch_bench.exe       (cargo build --release -p lohuwika-core --example batch_bench)
#
# Usage: scripts/benchmark.sh [runs=7] [batch_runs=5]
set -euo pipefail

runs="${1:-7}"
batch_runs="${2:-5}"
root="$(cd "$(dirname "$0")/.." && pwd)"
netlist="$root/scripts/bench/rc_ladder_300.cir"

: "${LOHUWIKA_CPP_CLI:?set LOHUWIKA_CPP_CLI}"
: "${LOHUWIKA_CPP_BENCH:?set LOHUWIKA_CPP_BENCH}"
: "${LOHUWIKA_CPP_BATCH:?set LOHUWIKA_CPP_BATCH}"
: "${LOHUWIKA_RUST_CLI:?set LOHUWIKA_RUST_CLI}"
: "${LOHUWIKA_RUST_BENCH:?set LOHUWIKA_RUST_BENCH}"
: "${LOHUWIKA_RUST_BATCH:?set LOHUWIKA_RUST_BATCH}"

# Median of the numbers on stdin (sorted, middle element; ties are not averaged).
median() {
    sort -g | awk '{ a[NR] = $1 } END { print a[int((NR + 1) / 2)] }'
}

# Wall time of one command in milliseconds.
wall_ms() {
    local t0 t1
    t0=$(date +%s%N)
    "$@" > /dev/null 2>&1 || true
    t1=$(date +%s%N)
    awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.3f\n", (b - a) / 1e6 }'
}

echo "## Golden benchmark circuits (median of $runs runs, ms; Rust/C++ < 1 is faster)"
echo
echo "| case | C++ median | Rust median | Rust / C++ | samples (C++, Rust) |"
echo "|---|---|---|---|---|"
for c in bench_rc_ladder_10 bench_rc_ladder_100 bench_diode_chain_20 bench_mos_bank_4 bench_mos_bank_32; do
    cpp=$("$LOHUWIKA_CPP_BENCH" "$c" "$runs")
    rust=$("$LOHUWIKA_RUST_BENCH" "$c" "$runs")
    cpp_med=$(echo "$cpp" | awk '{ print $3 }')
    rust_med=$(echo "$rust" | awk '{ print $3 }')
    cpp_n=$(echo "$cpp" | awk '{ print $6 }')
    rust_n=$(echo "$rust" | awk '{ print $6 }')
    ratio=$(awk -v a="$rust_med" -v b="$cpp_med" 'BEGIN { printf "%.3f", a / b }')
    echo "| $c | $cpp_med | $rust_med | $ratio | $cpp_n, $rust_n |"
done
echo

echo "## CLI, $(basename "$netlist") (wall time incl. process start, median of $runs runs, ms)"
echo
echo "| tool | median | min | max |"
echo "|---|---|---|---|"
for tool in cpp rust; do
    if [ "$tool" = cpp ]; then bin="$LOHUWIKA_CPP_CLI"; else bin="$LOHUWIKA_RUST_CLI"; fi
    times=()
    for _ in $(seq "$runs"); do
        times+=("$(wall_ms "$bin" run "$netlist")")
    done
    sorted=$(printf '%s\n' "${times[@]}" | sort -g)
    med=$(printf '%s\n' "${times[@]}" | median)
    lo=$(echo "$sorted" | head -1)
    hi=$(echo "$sorted" | tail -1)
    echo "| $tool | $med | $lo | $hi |"
done
echo

echo "## Batch benchmark (median of $batch_runs complete runs, ns per variant; columns as in the C++ tool)"
echo
for tool in cpp rust; do
    if [ "$tool" = cpp ]; then bin="$LOHUWIKA_CPP_BATCH"; else bin="$LOHUWIKA_RUST_BATCH"; fi
    out=$(mktemp)
    for _ in $(seq "$batch_runs"); do
        "$bin" 64 3 | tail -n +3 | grep -v '^(sink' >> "$out"
    done
    echo "### $tool"
    echo
    echo "| B | a_single | b_scalar | c_simd | c_simd_wB | a_omp24 | d_omp12 | d_omp24 |"
    echo "|---|---|---|---|---|---|---|---|"
    for nv in 1 16 256 1000 10000; do
        row=$(awk -v nv="$nv" '$1 == nv { for (i = 2; i <= 8; i++) print $i }' "$out" | sort -g)
        cols=()
        for col in 1 2 3 4 5 6 7; do
            cols+=("$(awk -v nv="$nv" -v c="$col" '$1 == nv { print $(c + 1) }' "$out" | median)")
        done
        echo "| $nv | ${cols[0]} | ${cols[1]} | ${cols[2]} | ${cols[3]} | ${cols[4]} | ${cols[5]} | ${cols[6]} |"
    done
    rm -f "$out"
    echo
done
