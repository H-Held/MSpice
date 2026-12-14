# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
# LoHuWiKa#005, C9 and C11 on Windows: build math_bench and run it 5 times.
# Output: target\math-bench\windows<N>.txt. Evaluate together with the Linux
# runs: python scripts\math_bench_eval.py --system linux <files> --system windows <files>
param([int]$Runs = 5)
$ErrorActionPreference = "Stop"
cargo build --release --locked -p lohuwika-math --example math_bench
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$dir = "target\math-bench"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
for ($i = 1; $i -le $Runs; $i++) {
    & target\release\examples\math_bench.exe | Out-File -Encoding utf8 "$dir\windows$i.txt"
    Write-Host "run $i exit $LASTEXITCODE"
}
