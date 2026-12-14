#Requires -Version 7
# Release の Windows の zip (link-picker-windows-x64.zip) と、その SHA-256 の file (sha256sum の形。LF で終わる) を作る。
# zip の中は 1 つのフォルダ link-picker-windows-x64 で、exe・README (英語と日本語)・LICENSE を置く。
#
# release.yml が下書きの Release に付け、ci.yml が PR ごとに同じ script を流す (tag を打つ前に試す)。MSI は
# windows-msi.ps1 が、この zip から作る。
#
#   pwsh -File .github/scripts/windows-dist.ps1 -Exe target\release\link-picker.exe -Out dist
param(
  [Parameter(Mandatory)] [string] $Exe,
  [Parameter(Mandatory)] [string] $Out
)
$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot/../..").Path
$name = 'link-picker-windows-x64'
# exe の隣に置くもの (tests/installer.rs が、wxs の File と同じかを確かめる)
$files = @('README.md', 'README.ja.md', 'LICENSE')

# Cargo.toml の [package] の version
function Get-CargoVersion([string] $Toml) {
  $table = ''
  foreach ($line in Get-Content -LiteralPath $Toml) {
    if ($line -match '^\[(.+)\]\s*$') { $table = $Matches[1]; continue }
    if ($table -eq 'package' -and $line -match '^version\s*=\s*"([^"]+)"') { return $Matches[1] }
  }
  throw "no version in the [package] table of $Toml"
}

$version = Get-CargoVersion (Join-Path $root 'Cargo.toml')
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$stage = Join-Path $Out $name
if (Test-Path -LiteralPath $stage) { Remove-Item -Recurse -Force -LiteralPath $stage }
New-Item -ItemType Directory -Path $stage | Out-Null
Copy-Item -LiteralPath $Exe -Destination (Join-Path $stage 'link-picker.exe')
foreach ($f in $files) { Copy-Item -LiteralPath (Join-Path $root $f) -Destination $stage }

# GUI の exe なので、出力をパイプで受けて終わるのを待つ
$got = (& (Join-Path $stage 'link-picker.exe') --version | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $got -ne "link-picker $version") {
  throw "link-picker.exe --version: exit $LASTEXITCODE, '$got' (want 'link-picker $version', the version in Cargo.toml)"
}

$zip = Join-Path $Out "$name.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -Force -LiteralPath $zip }
Add-Type -AssemblyName System.IO.Compression.FileSystem
# includeBaseDirectory: 中の名前は link-picker-windows-x64/<file> (区切りは /)
[IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip, [IO.Compression.CompressionLevel]::Optimal, $true)
Remove-Item -Recurse -Force -LiteralPath $stage

# 中身が、置いたものだけか
$want = @(@('link-picker.exe') + $files | ForEach-Object { "$name/$_" }) | Sort-Object
$archive = [IO.Compression.ZipFile]::OpenRead($zip)
try { $have = @($archive.Entries | ForEach-Object { $_.FullName }) | Sort-Object } finally { $archive.Dispose() }
if (Compare-Object $want $have) { throw "unexpected entries in ${name}.zip: $($have -join ', ')" }

$hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText("$zip.sha256", "$hash  $name.zip`n")
$lines = @("${name}.zip ($version) SHA-256: $hash", '', 'Entries:', '') + ($have | ForEach-Object { "- ``$_``" })
$lines -join "`n"
if ($env:GITHUB_STEP_SUMMARY) { ($lines + '') -join "`n" | Add-Content -Path $env:GITHUB_STEP_SUMMARY -Encoding utf8 }
