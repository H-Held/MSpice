# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# Release archive for Windows x86_64 (LoHuWiKa#077, docs/RELEASING.md):
#   powershell -ExecutionPolicy Bypass -File scripts\package.ps1
# writes dist\lohuwika-<version>-x86_64-pc-windows-msvc.zip and its line in
# dist\SHA256SUMS. Same commit and toolchain give the same bytes (entries sorted,
# time stamps from the commit time).
# $env:LOHUWIKA_PACKAGE_BINARY = <path>: use this binary instead of building (tests).
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Fail([string]$Text) {
    [Console]::Error.WriteLine("package: $Text")
    exit 1
}

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
if (git status --porcelain) { Fail 'working tree not clean' }

$version = $null
$inPackage = $false
foreach ($line in Get-Content Cargo.toml) {
    if ($line -match '^\[') { $inPackage = ($line -eq '[workspace.package]') }
    elseif ($inPackage -and $line -match '^version\s*=\s*"(.*)"') { $version = $Matches[1]; break }
}
if (-not $version) { Fail 'no version in Cargo.toml' }
foreach ($tag in @(git tag --points-at HEAD)) {
    if ($tag -match '^v[0-9]' -and $tag -ne "v$version") {
        Fail "tag $tag does not match Cargo.toml $version"
    }
}
$epoch = [long](git log -1 --format=%ct)
$time = [DateTimeOffset]::FromUnixTimeSeconds($epoch)

$binary = $env:LOHUWIKA_PACKAGE_BINARY
if (-not $binary) {
    $old = $env:RUSTFLAGS
    # Paths remapped (sources, cargo registry): no local paths of the build machine in
    # the binary (release profile keeps line tables for backtraces).
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $env:RUSTFLAGS = "$old --remap-path-prefix=$cargoHome=cargo --remap-path-prefix=$root=lohuwika".Trim()
    cargo build --release --locked -p lohuwika-cli
    $build = $LASTEXITCODE
    $env:RUSTFLAGS = $old
    if ($build -ne 0) { Fail 'cargo build failed' }
    $binary = 'target\release\lohuwika.exe'
}
if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { Fail "binary $binary not found" }

$name = "lohuwika-$version-x86_64-pc-windows-msvc"
$asset = "$name.zip"
# Entry name (forward slashes) -> source file.
$files = @{ "$name/lohuwika.exe" = (Resolve-Path -LiteralPath $binary).Path }
# Short alias and the name before the rename (copies of the same binary).
$files["$name/lhw.exe"] = $files["$name/lohuwika.exe"]
$files["$name/mspice.exe"] = $files["$name/lohuwika.exe"] # alter-name-fallback
foreach ($f in 'LICENSE', 'NOTICE', 'THIRD_PARTY.md', 'README.md', 'CHANGELOG.md') {
    if (Test-Path -LiteralPath $f -PathType Leaf) { $files["$name/$f"] = Join-Path $root $f }
    elseif ($f -ne 'NOTICE') { Fail "$f missing" }
}
foreach ($f in @(git -c core.quotepath=off ls-files -- examples library)) {
    $files["$name/$f"] = Join-Path $root $f
}

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$work = Join-Path ([IO.Path]::GetTempPath()) ("lohuwika-package-" + [Guid]::NewGuid())
New-Item -ItemType Directory $work | Out-Null
try {
    $zipPath = Join-Path $work $asset
    $stream = [IO.File]::Open($zipPath, [IO.FileMode]::CreateNew)
    $zip = New-Object IO.Compression.ZipArchive($stream, [IO.Compression.ZipArchiveMode]::Create)
    try {
        $names = [string[]]@($files.Keys)
        [Array]::Sort($names, [StringComparer]::Ordinal)
        foreach ($entryName in $names) {
            $entry = $zip.CreateEntry($entryName, [IO.Compression.CompressionLevel]::Optimal)
            $entry.LastWriteTime = $time
            $out = $entry.Open()
            try {
                $bytes = [IO.File]::ReadAllBytes($files[$entryName])
                $out.Write($bytes, 0, $bytes.Length)
            } finally { $out.Dispose() }
        }
    } finally {
        $zip.Dispose()
        $stream.Dispose()
    }

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    Move-Item -Force $zipPath (Join-Path $dist $asset)
    # .NET instead of Get-FileHash: the cmdlet is missing when PSModulePath points to
    # PowerShell 7 modules (seen on Windows CI runners).
    $sha = [Security.Cryptography.SHA256]::Create()
    $in = [IO.File]::OpenRead((Join-Path $dist $asset))
    try { $hash = -join ($sha.ComputeHash($in) | ForEach-Object { $_.ToString('x2') }) }
    finally { $in.Dispose(); $sha.Dispose() }
    $sums = Join-Path $dist 'SHA256SUMS'
    $lines = @()
    if (Test-Path -LiteralPath $sums) {
        $lines = @([IO.File]::ReadAllLines($sums) | Where-Object { $_ -and -not $_.EndsWith("  $asset") })
    }
    $lines += "$hash  $asset"
    $sorted = [string[]]$lines
    [Array]::Sort($sorted, [Comparison[string]] {
            param($a, $b) [string]::CompareOrdinal(($a -split '  ', 2)[1], ($b -split '  ', 2)[1])
        })
    [IO.File]::WriteAllText($sums, (($sorted -join "`n") + "`n"))
    [Console]::Out.WriteLine("dist/$asset")
} finally {
    Remove-Item -Recurse -Force $work
}
