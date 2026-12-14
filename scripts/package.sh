#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# Release archive for Linux x86_64 (LoHuWiKa#077, docs/RELEASING.md):
#   scripts/package.sh
# writes dist/lohuwika-<version>-x86_64-unknown-linux-gnu.tar.gz and its line in
# dist/SHA256SUMS. Same commit and toolchain give the same bytes (file order, time
# stamps from the commit time, owner and modes fixed, gzip without name and time).
# LOHUWIKA_PACKAGE_BINARY=<path>: use this binary instead of building (tests).
set -euo pipefail

fail() { echo "package: $*" >&2; exit 1; }

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
[ "$(uname -m)" = "x86_64" ] || fail "only x86_64 is supported"
[ -z "$(git status --porcelain)" ] || fail "working tree not clean"

version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n 1)"
[ -n "$version" ] || fail "no version in Cargo.toml"
for tag in $(git tag --points-at HEAD); do
  case "$tag" in
    v[0-9]*) [ "$tag" = "v$version" ] || fail "tag $tag does not match Cargo.toml $version" ;;
  esac
done
epoch="$(git log -1 --format=%ct)"

binary="${LOHUWIKA_PACKAGE_BINARY:-}"
if [ -z "$binary" ]; then
  # Paths remapped (sources, cargo registry): no local paths of the build machine in
  # the binary (release profile keeps line tables for backtraces).
  cargo_home="${CARGO_HOME:-$HOME/.cargo}"
  RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$cargo_home=cargo --remap-path-prefix=$root=lohuwika" \
    cargo build --release --locked -p lohuwika-cli
  binary="target/release/lohuwika"
fi
[ -f "$binary" ] || fail "binary $binary not found"

name="lohuwika-$version-x86_64-unknown-linux-gnu"
asset="$name.tar.gz"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
stage="$work/$name"
mkdir -p "$stage"
cp "$binary" "$stage/lohuwika"
# Short alias and the name before the rename (copies of the same binary).
cp "$binary" "$stage/lhw"
cp "$binary" "$stage/mspice" # alter-name-fallback
for f in LICENSE NOTICE THIRD_PARTY.md README.md CHANGELOG.md; do
  if [ -f "$f" ]; then
    cp "$f" "$stage/"
  elif [ "$f" != NOTICE ]; then
    fail "$f missing"
  fi
done
# Only files under version control: no build output or local files.
git ls-files -z -- examples library | while IFS= read -r -d '' f; do
  mkdir -p "$stage/$(dirname "$f")"
  cp "$f" "$stage/$f"
done
find "$stage" -type d -exec chmod 755 {} +
find "$stage" -type f -exec chmod 644 {} +
chmod 755 "$stage/lohuwika" "$stage/lhw" "$stage/mspice" # alter-name-fallback
find "$stage" -type f -name '*.sh' -exec chmod 755 {} +

LC_ALL=C tar --sort=name --mtime="@$epoch" --owner=0 --group=0 --numeric-owner \
  --format=gnu -C "$work" -cf - "$name" | gzip -n -9 >"$work/$asset"

mkdir -p dist
mv "$work/$asset" "dist/$asset"
sums="dist/SHA256SUMS"
touch "$sums"
{
  grep -v "  $asset\$" "$sums" || true
  (cd dist && sha256sum "$asset")
} | LC_ALL=C sort -k2 >"$work/SHA256SUMS"
mv "$work/SHA256SUMS" "$sums"
echo "dist/$asset"
