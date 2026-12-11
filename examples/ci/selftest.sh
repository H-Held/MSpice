#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The MSpice Authors
#
# Self-test of the action script (MSpice#056) without GitHub: binary input, download
# from a file:// release copy with SHA256SUMS, wrong checksum, missing release, empty
# glob, same report name twice, empty input. Usage: examples/ci/selftest.sh <path to
# mspice>. Prints "selftest ok" at the end.
set -euo pipefail
bin="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/ci-action.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cd "$root"

check() { # check <name> <expected exit> <expected stderr part> -- env...
  local name="$1" want="$2" text="$3"
  shift 4
  local code=0
  env "$@" GITHUB_OUTPUT="$tmp/$name.out" bash "$script" >"$tmp/$name.log" 2>&1 || code=$?
  if [ "$code" -ne "$want" ] || ! grep -qF -- "$text" "$tmp/$name.log"; then
    echo "selftest $name: exit $code (want $want), log:" >&2
    cat "$tmp/$name.log" >&2
    exit 1
  fi
}

# C1: binary input, passing netlists.
check c1 0 "1 netlists, 0 failed" -- MSPICE_BINARY="$bin" \
  MSPICE_NETLISTS="examples/ci/pass/*.cir" MSPICE_REPORT_DIR="$tmp/r1"
grep -qx "failed=0" "$tmp/c1.out"
test -s "$tmp/r1/rc.xml" && test -s "$tmp/r1/rc.json"

# C2: pass and fail: step fails, failed=1, reports for both.
check c2 1 "2 netlists, 1 failed" -- MSPICE_BINARY="$bin" \
  MSPICE_NETLISTS="examples/ci/**/*.cir" MSPICE_REPORT_DIR="$tmp/r2"
grep -qx "failed=1" "$tmp/c2.out"
for n in rc rc_slow; do test -s "$tmp/r2/$n.xml" && test -s "$tmp/r2/$n.json"; done

# C3: download from a release copy with the GitHub layout.
rel="$tmp/rel/v9.9.9"
mkdir -p "$rel" "$tmp/pkg/mspice-9.9.9-x86_64-unknown-linux-gnu" "$tmp/rel/latest"
cp "$bin" "$tmp/pkg/mspice-9.9.9-x86_64-unknown-linux-gnu/mspice"
asset="mspice-9.9.9-x86_64-unknown-linux-gnu.tar.gz"
tar -czf "$rel/$asset" -C "$tmp/pkg" .
(cd "$rel" && sha256sum "$asset" >SHA256SUMS)
echo "9.9.9" >"$tmp/rel/latest/VERSION"
check c3 0 "1 netlists, 0 failed" -- MSPICE_RELEASE_URL="file://$tmp/rel" \
  MSPICE_VERSION=9.9.9 MSPICE_NETLISTS="examples/ci/pass/*.cir" MSPICE_REPORT_DIR="$tmp/r3"
check c3-latest 0 "1 netlists, 0 failed" -- MSPICE_RELEASE_URL="file://$tmp/rel" \
  MSPICE_VERSION=latest MSPICE_NETLISTS="examples/ci/pass/*.cir" MSPICE_REPORT_DIR="$tmp/r3b"

# C4: wrong checksum: fails, mspice not executed (no report directory).
cp -r "$tmp/rel" "$tmp/bad"
echo "0000000000000000000000000000000000000000000000000000000000000000  $asset" \
  >"$tmp/bad/v9.9.9/SHA256SUMS"
check c4 1 "mspice-action: checksum mismatch for $asset" -- MSPICE_RELEASE_URL="file://$tmp/bad" \
  MSPICE_VERSION=9.9.9 MSPICE_NETLISTS="examples/ci/pass/*.cir" MSPICE_REPORT_DIR="$tmp/r4"
test ! -e "$tmp/r4"

# Missing release.
check missing 1 "mspice-action: release 1.2.3 not found" -- MSPICE_RELEASE_URL="file://$tmp/rel" \
  MSPICE_VERSION=1.2.3 MSPICE_NETLISTS="examples/ci/pass/*.cir" MSPICE_REPORT_DIR="$tmp/r5"

# C5: glob without match.
check c5 1 "mspice-action: no netlist matches 'nothing/*.cir'" -- MSPICE_BINARY="$bin" \
  MSPICE_NETLISTS="nothing/*.cir" MSPICE_REPORT_DIR="$tmp/r6"

# Two netlists with the same report name: fails before running.
mkdir -p "$tmp/d1" "$tmp/d2"
cp examples/ci/pass/rc.cir "$tmp/d1/" && cp examples/ci/pass/rc.cir "$tmp/d2/"
check same-name 1 "mspice-action: two netlists named 'rc'" -- MSPICE_BINARY="$bin" \
  MSPICE_NETLISTS="$tmp/d1/*.cir $tmp/d2/*.cir" MSPICE_REPORT_DIR="$tmp/r7"
test ! -e "$tmp/r7"

# Input netlists empty.
check no-input 1 "mspice-action: input netlists is required" -- MSPICE_BINARY="$bin" \
  MSPICE_NETLISTS= MSPICE_REPORT_DIR="$tmp/r8"

echo "selftest ok"
