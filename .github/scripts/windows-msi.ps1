#Requires -Version 7
# Release の Windows の MSI (link-picker-windows-x64.msi) と、その SHA-256 の file (sha256sum の形。LF で終わる) を、
# windows-dist.ps1 の zip から WiX Toolset v3 で作る (GitHub の windows-2025 の runner にある)。
# 設計: docs/superpowers/specs/2026-12-15-installer-design.md
#
# zip を開いたフォルダの中身が wxs の File と違えば落ちる (MSI と zip の中身はずれない)。ProductVersion は exe の
# --version の版 (windows-dist.ps1 が、Cargo.toml の版と同じかを確かめた)。-ProductVersion は試験だけが使い、exe と違う
# 版の MSI (上げる・下げる試験のもの) を作る。
#
#   pwsh -File .github/scripts/windows-msi.ps1 -Zip dist\link-picker-windows-x64.zip -Out dist
param(
  [Parameter(Mandatory)] [string] $Zip,
  [Parameter(Mandatory)] [string] $Out,
  [string] $ProductVersion = '',
  [string] $WixBin = ''
)
$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot/../..").Path
$name = 'link-picker-windows-x64'
$wxs = Join-Path $root 'installer/windows/link-picker.wxs'
$license = Join-Path $root 'LICENSE'
$icon = Join-Path $root 'assets/icon.ico'

function Resolve-WixBin([string] $Override) {
  $candidates = @()
  if ($Override) { $candidates += $Override }
  if ($env:WIX) { $candidates += (Join-Path $env:WIX 'bin') }
  $candidates += 'C:\Program Files (x86)\WiX Toolset v3.14\bin'
  $cmd = Get-Command candle.exe -ErrorAction SilentlyContinue
  if ($cmd) { $candidates += (Split-Path -Parent $cmd.Source) }
  foreach ($dir in $candidates) {
    if ($dir -and (Test-Path -LiteralPath (Join-Path $dir 'candle.exe')) -and (Test-Path -LiteralPath (Join-Path $dir 'light.exe'))) {
      return (Resolve-Path -LiteralPath $dir).Path
    }
  }
  throw "WiX Toolset v3 (candle.exe and light.exe) not found. Looked in: $($candidates -join ', ')"
}

# RTF の字にする (\ { } を逃がし、ASCII の外は \uN? にする)
function ConvertTo-RtfText([string] $Text) {
  $sb = [Text.StringBuilder]::new()
  foreach ($c in $Text.ToCharArray()) {
    $code = [int]$c
    if ($c -eq '\' -or $c -eq '{' -or $c -eq '}') { [void]$sb.Append('\').Append($c) }
    elseif ($code -gt 127) { [void]$sb.Append('\u').Append($(if ($code -gt 32767) { $code - 65536 } else { $code })).Append('?') }
    else { [void]$sb.Append($c) }
  }
  $sb.ToString()
}

# LICENSE を、使用許諾の窓 (WixUI) の RTF にする。段落は空行で分け、段落の中の改行はつなぐ
function ConvertTo-LicenseRtf([string] $Text) {
  $paragraphs = ($Text -replace "`r`n", "`n").Trim() -split "`n[ `t]*`n"
  $body = ($paragraphs | ForEach-Object { ConvertTo-RtfText (($_ -split "`n") -join ' ') }) -join "\par\par`n"
  "{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fswiss\fcharset0 Segoe UI;}}\viewkind4\uc1\pard\f0\fs18 $body\par`n}`n"
}

if (-not (Test-Path -LiteralPath $Zip)) { throw "no zip: $Zip" }
if (-not (Test-Path -LiteralPath $icon)) { throw "no icon: $icon" }
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$work = Join-Path $Out "$name-msi-work"
if (Test-Path -LiteralPath $work) { Remove-Item -Recurse -Force -LiteralPath $work }
New-Item -ItemType Directory -Path $work | Out-Null

try {
  Expand-Archive -LiteralPath $Zip -DestinationPath $work
  $stage = Join-Path $work $name

  # zip の中身と、wxs が入れるファイルが同じか
  [xml] $doc = Get-Content -LiteralPath $wxs -Raw
  $ns = [Xml.XmlNamespaceManager]::new($doc.NameTable)
  $ns.AddNamespace('w', 'http://schemas.microsoft.com/wix/2006/wi')
  $sources = @($doc.SelectNodes('//w:File', $ns) | ForEach-Object { $_.Source -replace '^\$\(var\.StageDir\)\\', '' }) | Sort-Object
  $staged = @(Get-ChildItem -LiteralPath $stage -Recurse -File | ForEach-Object { [IO.Path]::GetRelativePath($stage, $_.FullName) }) | Sort-Object
  if (Compare-Object $sources $staged) {
    throw "the zip holds $($staged -join ', '), but the wxs installs $($sources -join ', ')"
  }
  $upgradeCode = $doc.SelectSingleNode('/w:Wix/w:Product', $ns).UpgradeCode

  # 版は exe の --version から取る (GUI の exe なので、出力をパイプで受けて終わるのを待つ)
  $got = (& (Join-Path $stage 'link-picker.exe') --version | Out-String).Trim()
  if ($LASTEXITCODE -ne 0 -or $got -notmatch '^link-picker (\d+\.\d+\.\d+)$') {
    throw "link-picker.exe --version: exit $LASTEXITCODE, '$got'"
  }
  if (-not $ProductVersion) { $ProductVersion = $Matches[1] }
  if ($ProductVersion -notmatch '^(\d+)\.(\d+)\.(\d+)$' -or [int]$Matches[1] -gt 255 -or [int]$Matches[2] -gt 255 -or [int]$Matches[3] -gt 65535) {
    throw "the MSI's ProductVersion must be X.Y.Z (at most 255.255.65535), got '$ProductVersion'"
  }

  $wix = Resolve-WixBin $WixBin
  $rtf = Join-Path $work 'LICENSE.rtf'
  [IO.File]::WriteAllText($rtf, (ConvertTo-LicenseRtf (Get-Content -LiteralPath $license -Raw)), [Text.Encoding]::ASCII)

  $wixobj = Join-Path $work 'link-picker.wixobj'
  $msi = Join-Path $Out "$name.msi"
  if (Test-Path -LiteralPath $msi) { Remove-Item -Force -LiteralPath $msi }

  & (Join-Path $wix 'candle.exe') -nologo -wx -arch x64 `
    "-dProductVersion=$ProductVersion" `
    "-dStageDir=$stage" `
    "-dLicenseRtf=$rtf" `
    "-dIconFile=$icon" `
    -out $wixobj `
    $wxs
  if ($LASTEXITCODE -ne 0) { throw "candle.exe failed with exit code $LASTEXITCODE" }

  # ICE61: 同じ版の別の build も上げる (MajorUpgrade の AllowSameVersionUpgrades) ので外す。ICE91: ユーザーごとの
  # フォルダが ALLUSERS で変わらないという知らせで、ユーザーごとの MSI では当たり前なので外す。ほかの ICE は誤り (-wx)。
  # 警告 1103: 版の resource の無い exe に File の表の版 (DefaultVersion) を書いたので、MsiFileHash に載らないという知らせ。
  # 版は、install の写しを必ず上書きするために書いた (wxs の CoreComp)。patch は作らず、直すときは exe を写し直すだけなので外す
  & (Join-Path $wix 'light.exe') -nologo -wx -ext WixUIExtension -sice:ICE61 -sice:ICE91 -sw1103 `
    -pdbout (Join-Path $work "$name.wixpdb") `
    -out $msi `
    $wixobj
  if ($LASTEXITCODE -ne 0) { throw "light.exe failed with exit code $LASTEXITCODE" }

  # できた MSI を msi.dll で読んで確かめる: 名乗り、ユーザーごと (管理者の権限を求めない印・ALLUSERS が無い・HKCU だけ)
  if (-not ('LinkPickerMsiFile' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class LinkPickerMsiFile {
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiOpenDatabaseW(string path, IntPtr persist, out IntPtr db);
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiDatabaseOpenViewW(IntPtr db, string query, out IntPtr view);
  [DllImport("msi.dll")]
  static extern uint MsiViewExecute(IntPtr view, IntPtr record);
  [DllImport("msi.dll")]
  static extern uint MsiViewFetch(IntPtr view, out IntPtr record);
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiRecordGetStringW(IntPtr record, int field, StringBuilder value, ref int length);
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiGetSummaryInformationW(IntPtr db, string path, uint updateCount, out IntPtr summary);
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiSummaryInfoGetPropertyW(IntPtr summary, uint property, out uint dataType, out int intValue, out long fileTime, StringBuilder text, ref uint length);
  [DllImport("msi.dll")]
  static extern uint MsiCloseHandle(IntPtr handle);

  // query の行ごとの 1 列目 (文字にして)
  public static string[] Column(string msiPath, string query) {
    IntPtr db = IntPtr.Zero, view = IntPtr.Zero;
    var values = new List<string>();
    try {
      uint r = MsiOpenDatabaseW(msiPath, IntPtr.Zero, out db);
      if (r != 0) throw new InvalidOperationException("MsiOpenDatabaseW: " + r);
      r = MsiDatabaseOpenViewW(db, query, out view);
      if (r != 0) throw new InvalidOperationException("MsiDatabaseOpenViewW: " + r + " (" + query + ")");
      r = MsiViewExecute(view, IntPtr.Zero);
      if (r != 0) throw new InvalidOperationException("MsiViewExecute: " + r);
      while (true) {
        IntPtr record;
        r = MsiViewFetch(view, out record);
        if (r == 259) break; // ERROR_NO_MORE_ITEMS
        if (r != 0) throw new InvalidOperationException("MsiViewFetch: " + r);
        try {
          int length = 0;
          r = MsiRecordGetStringW(record, 1, new StringBuilder(1), ref length);
          if (r != 0 && r != 234) throw new InvalidOperationException("MsiRecordGetStringW: " + r); // 234: ERROR_MORE_DATA
          var value = new StringBuilder(length + 1);
          length = value.Capacity;
          r = MsiRecordGetStringW(record, 1, value, ref length);
          if (r != 0) throw new InvalidOperationException("MsiRecordGetStringW: " + r);
          values.Add(value.ToString());
        } finally {
          MsiCloseHandle(record);
        }
      }
      return values.ToArray();
    } finally {
      if (view != IntPtr.Zero) MsiCloseHandle(view);
      if (db != IntPtr.Zero) MsiCloseHandle(db);
    }
  }

  // Summary Information の Word Count (bit 8: 管理者の権限は要らない)
  public static int WordCount(string msiPath) {
    IntPtr summary = IntPtr.Zero;
    try {
      uint r = MsiGetSummaryInformationW(IntPtr.Zero, msiPath, 0, out summary);
      if (r != 0) throw new InvalidOperationException("MsiGetSummaryInformationW: " + r);
      uint dataType, length = 0;
      int value;
      long fileTime;
      r = MsiSummaryInfoGetPropertyW(summary, 15, out dataType, out value, out fileTime, null, ref length); // PID_WORDCOUNT
      if (r != 0) throw new InvalidOperationException("MsiSummaryInfoGetPropertyW: " + r);
      return value;
    } finally {
      if (summary != IntPtr.Zero) MsiCloseHandle(summary);
    }
  }
}
'@
  }
  $property = { param($key) @([LinkPickerMsiFile]::Column($msi, "SELECT ``Value`` FROM ``Property`` WHERE ``Property``='$key'"))[0] }
  $guid = { param($text) "$text".Trim('{', '}').ToUpperInvariant() }
  $want = [ordered]@{ ProductVersion = $ProductVersion; ProductName = 'Link Picker'; UpgradeCode = (& $guid $upgradeCode); ARPPRODUCTICON = 'LinkPickerIcon.ico' }
  # 回す変数は $name にしない ($name は成果物の名前。foreach の変数は回し終えた後も残る)
  foreach ($key in $want.Keys) {
    $value = & $property $key
    if ($key -eq 'UpgradeCode') { $value = & $guid $value }
    if ($value -ne $want[$key]) { throw "the MSI's $key is '$value', want '$($want[$key])'" }
  }
  $icons = @([LinkPickerMsiFile]::Column($msi, 'SELECT `Name` FROM `Icon`'))
  if ($icons -notcontains 'LinkPickerIcon.ico') { throw "the MSI's Icon table does not contain LinkPickerIcon.ico (got: $($icons -join ', '))" }
  $allUsers = & $property 'ALLUSERS'
  if ($allUsers) { throw "the MSI sets ALLUSERS='$allUsers': it must install for the user only" }
  # Word Count の bit 8: 管理者の権限は要らない (InstallScope="perUser")
  if (-not ([LinkPickerMsiFile]::WordCount($msi) -band 8)) { throw "the MSI's Summary Information does not say that it needs no elevated privileges" }
  # Registry の表の Root は、どれも 1 (HKCU)
  $roots = @([LinkPickerMsiFile]::Column($msi, 'SELECT `Root` FROM `Registry`') | Sort-Object -Unique)
  if (($roots -join ',') -ne '1') { throw "the MSI writes outside HKCU (the roots of its Registry table: $($roots -join ', '))" }

  $hash = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash.ToLowerInvariant()
  [IO.File]::WriteAllText("$msi.sha256", "$hash  $name.msi`n")
  $line = "${name}.msi ($ProductVersion) SHA-256: $hash"
  $line
  if ($env:GITHUB_STEP_SUMMARY) { "$line`n" | Add-Content -Path $env:GITHUB_STEP_SUMMARY -Encoding utf8 }
} finally {
  if (Test-Path -LiteralPath $work) { Remove-Item -Recurse -Force -LiteralPath $work }
}
