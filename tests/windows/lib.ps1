# Windows の試験 (tests/windows/*.test.ps1) が dot-source する手助け。PowerShell 7 で読む。
$script:passCount = 0
$script:failCount = 0

function Check([string] $Name, [bool] $Condition, [string] $Detail = '') {
  if ($Condition) {
    $script:passCount++
    Write-Host "  ok   $Name"
  } else {
    $script:failCount++
    Write-Host "  FAIL $Name"
    if ($Detail) { Write-Host ('       ' + ($Detail -replace "`n", "`n       ")) }
  }
}

function Complete-Tests {
  Write-Host ''
  Write-Host "pass=$($script:passCount) fail=$($script:failCount)"
  if ($script:failCount -gt 0) { exit 1 }
  exit 0
}

# 2 つの並びが、並べ替えて同じか
function Test-SameItems([object[]] $A, [object[]] $B) {
  ((@($A) | Sort-Object) -join "`n") -ceq ((@($B) | Sort-Object) -join "`n")
}

# msi.dll: MSI の file の property と、入っている product
if (-not ('LinkPickerMsiTest' -as [type])) {
  Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class LinkPickerMsiTest {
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
  [DllImport("msi.dll")]
  static extern uint MsiCloseHandle(IntPtr handle);
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiEnumRelatedProductsW(string upgradeCode, uint reserved, uint index, StringBuilder productCode);
  [DllImport("msi.dll", CharSet = CharSet.Unicode)]
  static extern uint MsiGetProductInfoW(string product, string property, StringBuilder value, ref uint length);

  // The value of a property in the Property table of an MSI file, or null.
  public static string GetProperty(string msiPath, string property) {
    IntPtr db = IntPtr.Zero, view = IntPtr.Zero, record = IntPtr.Zero;
    try {
      uint r = MsiOpenDatabaseW(msiPath, IntPtr.Zero, out db);
      if (r != 0) throw new InvalidOperationException("MsiOpenDatabaseW: " + r);
      r = MsiDatabaseOpenViewW(db, "SELECT `Value` FROM `Property` WHERE `Property`='" + property.Replace("'", "''") + "'", out view);
      if (r != 0) throw new InvalidOperationException("MsiDatabaseOpenViewW: " + r);
      r = MsiViewExecute(view, IntPtr.Zero);
      if (r != 0) throw new InvalidOperationException("MsiViewExecute: " + r);
      r = MsiViewFetch(view, out record);
      if (r == 259) return null; // ERROR_NO_MORE_ITEMS
      if (r != 0) throw new InvalidOperationException("MsiViewFetch: " + r);
      int length = 0;
      r = MsiRecordGetStringW(record, 1, new StringBuilder(1), ref length);
      if (r != 0 && r != 234) throw new InvalidOperationException("MsiRecordGetStringW: " + r); // 234: ERROR_MORE_DATA
      var value = new StringBuilder(length + 1);
      length = value.Capacity;
      r = MsiRecordGetStringW(record, 1, value, ref length);
      if (r != 0) throw new InvalidOperationException("MsiRecordGetStringW: " + r);
      return value.ToString();
    } finally {
      if (record != IntPtr.Zero) MsiCloseHandle(record);
      if (view != IntPtr.Zero) MsiCloseHandle(view);
      if (db != IntPtr.Zero) MsiCloseHandle(db);
    }
  }

  // The ProductCodes of the products installed with this UpgradeCode ({GUID}).
  public static string[] RelatedProducts(string upgradeCode) {
    var list = new List<string>();
    for (uint i = 0; ; i++) {
      var code = new StringBuilder(39);
      uint r = MsiEnumRelatedProductsW(upgradeCode, 0, i, code);
      if (r == 259) break; // ERROR_NO_MORE_ITEMS
      if (r != 0) throw new InvalidOperationException("MsiEnumRelatedProductsW: " + r);
      list.Add(code.ToString());
    }
    return list.ToArray();
  }

  // A property of an installed product (VersionString, InstalledProductName...), or null.
  public static string ProductInfo(string productCode, string property) {
    uint length = 0;
    uint r = MsiGetProductInfoW(productCode, property, null, ref length);
    if (r == 1605 || r == 1608) return null; // ERROR_UNKNOWN_PRODUCT, ERROR_UNKNOWN_PROPERTY
    if (r != 0 && r != 234) throw new InvalidOperationException("MsiGetProductInfoW: " + r);
    var value = new StringBuilder((int)length + 1);
    length = (uint)value.Capacity;
    r = MsiGetProductInfoW(productCode, property, value, ref length);
    if (r != 0) throw new InvalidOperationException("MsiGetProductInfoW: " + r);
    return value.ToString();
  }
}
'@
}

# msiexec を流し、終了コードを返す (引数の文字列は、空白を含むパスを呼び手が " で囲む)。/norestart を付ける (黙って入れると
# き、使用中のファイルがあると PC を再起動しうる)。0 でも 3010 でもなければ、ログの末尾を出す
function Invoke-MsiExec([string] $Arguments, [string] $Log) {
  $p = Start-Process -FilePath 'msiexec.exe' -ArgumentList "$Arguments /norestart /l*v `"$Log`"" -Wait -PassThru -NoNewWindow
  $code = $p.ExitCode
  if ($code -ne 0 -and $code -ne 3010 -and (Test-Path -LiteralPath $Log)) {
    Write-Host "  msiexec $Arguments exited with $code. The end of ${Log}:"
    Get-Content -LiteralPath $Log -Tail 30 | ForEach-Object { Write-Host "    $_" }
  }
  $code
}

# exe を起こし、終了コードと出力を返す。標準出力をパイプにする (link-picker は GUI の exe で、パイプが無いとメッセージ
# ボックスを出して待つ)。$Env の環境変数を足し、$TimeoutSec 秒で打ち切る
function Invoke-Exe([string] $File, [string[]] $Arguments = @(), [hashtable] $Env = @{}, [int] $TimeoutSec = 60) {
  $psi = [Diagnostics.ProcessStartInfo]::new($File)
  foreach ($a in $Arguments) { [void]$psi.ArgumentList.Add($a) }
  $psi.UseShellExecute = $false
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  foreach ($k in $Env.Keys) { $psi.Environment[$k] = $Env[$k] }
  $p = [Diagnostics.Process]::Start($psi)
  $out = $p.StandardOutput.ReadToEndAsync()
  $err = $p.StandardError.ReadToEndAsync()
  if (-not $p.WaitForExit($TimeoutSec * 1000)) {
    try { $p.Kill($true) } catch {}
    throw "$File $($Arguments -join ' ') did not end within $TimeoutSec s"
  }
  $p.WaitForExit()
  [pscustomobject]@{ Code = $p.ExitCode; Out = ($out.Result + $err.Result).Trim() }
}

# 置き場所 $Dir の exe とフォルダを <exe> と <dir> に置き換える (大文字小文字を問わない)
function Format-InstallPaths([string] $Text, [string] $Dir) {
  $dir = $Dir.TrimEnd('\')
  $Text = [regex]::Replace($Text, [regex]::Escape("$dir\link-picker.exe"), '<exe>', 'IgnoreCase')
  [regex]::Replace($Text, [regex]::Escape($dir), '<dir>', 'IgnoreCase')
}

# キー $Path とその下の値の並び: "<下のキー>|<名前>|<型>|<値>"。キーと名前は小文字にし、値の中の置き場所は置き換える
function Get-RegValues([string] $Path, [string] $Dir) {
  if (-not (Test-Path -LiteralPath $Path)) { return @() }
  $top = Get-Item -LiteralPath $Path
  $keys = @($top) + @(Get-ChildItem -LiteralPath $Path -Recurse)
  $out = foreach ($key in $keys) {
    $sub = $key.Name.Substring($top.Name.Length).TrimStart('\').ToLowerInvariant()
    foreach ($name in $key.GetValueNames()) {
      $data = [string]$key.GetValue($name, $null, 'DoNotExpandEnvironmentNames')
      "$sub|$($name.ToLowerInvariant())|$($key.GetValueKind($name))|$(Format-InstallPaths $data $Dir)"
    }
  }
  @($out | Sort-Object)
}

# 値 1 つ (キーか値が無ければ $null)
function Get-RegValue([string] $Path, [string] $Name) {
  $key = Get-Item -LiteralPath $Path -ErrorAction SilentlyContinue
  if (-not $key) { return $null }
  $key.GetValue($Name, $null, 'DoNotExpandEnvironmentNames')
}

# キーの値の名前 (キーが無ければ空)
function Get-RegNames([string] $Path) {
  $key = Get-Item -LiteralPath $Path -ErrorAction SilentlyContinue
  if (-not $key) { return @() }
  @($key.GetValueNames())
}

# ショートカットの中身 (対象・引数・作業フォルダ・説明・表示)。置き場所は置き換える
function Get-Lnk([string] $Path, [string] $Dir) {
  if (-not (Test-Path -LiteralPath $Path)) { return '(none)' }
  $link = (New-Object -ComObject WScript.Shell).CreateShortcut($Path)
  @(
    "target=$(Format-InstallPaths $link.TargetPath $Dir)"
    "arguments=$($link.Arguments)"
    "workdir=$(Format-InstallPaths $link.WorkingDirectory.TrimEnd('\') $Dir)"
    "description=$($link.Description)"
    "show=$($link.WindowStyle)"
  ) -join '; '
}

# ユーザーの PATH (HKCU\Environment の Path。広げない字のまま) を読む・書く (書くときは前の型を保つ)
function Get-UserPathRaw {
  Get-RegValue 'HKCU:\Environment' 'Path'
}

function Set-UserPathRaw([AllowNull()] [string] $Value) {
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
  try {
    if ($null -eq $Value -or $Value -eq '') {
      $key.DeleteValue('Path', $false)
    } else {
      $kind = if ($key.GetValueNames() -contains 'Path') { $key.GetValueKind('Path') } else { [Microsoft.Win32.RegistryValueKind]::ExpandString }
      $key.SetValue('Path', $Value, $kind)
    }
  } finally {
    $key.Dispose()
  }
}

# ユーザーの PATH で $Dir を指す項目の数
function Get-PathCount([string] $Dir) {
  $want = $Dir.Trim().TrimEnd('\').ToLowerInvariant()
  @("$(Get-UserPathRaw)" -split ';' | Where-Object { $_.Trim().TrimEnd('\').ToLowerInvariant() -eq $want }).Count
}

# 新しいプロセスが受ける PATH (マシンとユーザーの PATH をつないだもの)
function Get-FreshPath {
  (@([Environment]::GetEnvironmentVariable('Path', 'Machine'), [Environment]::GetEnvironmentVariable('Path', 'User')) | Where-Object { $_ }) -join ';'
}
