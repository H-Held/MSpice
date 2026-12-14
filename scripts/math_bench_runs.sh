#!/bin/sh
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
# LoHuWiKa#005, C9 and C11 on Linux: build math_bench and run it 5 times.
# Output: target/math-bench/linux<N>.txt. Evaluate together with the Windows
# runs: python3 scripts/math_bench_eval.py --system linux <files> --system windows <files>
set -e
runs=${1:-5}
cargo build --release --locked -p lohuwika-math --example math_bench
mkdir -p target/math-bench
i=1
while [ "$i" -le "$runs" ]; do
    st=0
    ./target/release/examples/math_bench > "target/math-bench/linux$i.txt" || st=$?
    echo "run $i exit $st"
    i=$((i + 1))
done
