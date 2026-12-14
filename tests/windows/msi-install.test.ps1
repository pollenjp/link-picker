#Requires -Version 7
# MSI (link-picker-windows-x64.msi) を、この runner のユーザーに本当に入れて確かめる (設計 2026-12-15 §12):
#   1. 既定で入れる (/qn): link-picker install の古い写しを上書きし、ファイル・product・印・登録の値 (install が書く値と
#      同じ)・ショートカット (install が置くものと同じ) を置く
#   2. 同じ MSI をもう一度 /qn で入れても、0 で終わり、product は 1 つのまま
#   3. MSI で入れたとき、install と uninstall は断る (入れた exe からも、zip の exe からも)
#   4. 変える: ADDLOCAL=DesktopShortcut,UserPath REMOVE=StartMenuShortcut,Registration
#   5. 上げる: 次の版の MSI で、部品の選びと置き場所が残り、PATH の項目が重ならない
#   6. 下げる: 前の版の MSI は断られる
#   7. 外す: 入れたものが消え、設定と控えと、前からあった PATH の項目が残る
#   8. 空白を含む置き場所に ADDLOCAL=Core,Registration,UserPath で入れ、部品を足し、同じ版の別の build で上げてから外す
#
# 次の版と同じ版の別の build の MSI は、.github/scripts/windows-msi.ps1 で zip から作る (WiX が要る)。本物のユーザーの
# 登録・スタートメニュー・PATH を変えるので、CI (GitHub の runner) だけで流し、link-picker の跡がある PC では始めない。
#
#   pwsh -File tests\windows\msi-install.test.ps1 -Msi dist\link-picker-windows-x64.msi -Zip dist\link-picker-windows-x64.zip
param(
  [Parameter(Mandatory)] [string] $Msi,
  [Parameter(Mandatory)] [string] $Zip,
  [string] $LogDir = ''
)
$ErrorActionPreference = 'Stop'
if (-not $env:CI) {
  throw 'msi-install.test.ps1 runs only where CI is set: it installs the MSI for this user and changes the registration, the Start menu and PATH'
}

. (Join-Path $PSScriptRoot 'lib.ps1')
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Msi = (Resolve-Path -LiteralPath $Msi).Path
$Zip = (Resolve-Path -LiteralPath $Zip).Path

$dir = Join-Path $env:LOCALAPPDATA 'Programs\link-picker'
$exe = Join-Path $dir 'link-picker.exe'
$stateDir = Join-Path $env:APPDATA 'link-picker'
$startLnk = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Link Picker.lnk'
$desktopLnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Link Picker.lnk'
$marker = 'HKCU:\Software\pollenjp\link-picker'
$clientKey = 'Software\Clients\StartMenuInternet\LinkPicker'
$classKey = 'Software\Classes\LinkPickerURL'
$appsKey = 'Software\RegisteredApplications'

# %TEMP% は runner で 8.3 の短い名前なので、長い名前の %LOCALAPPDATA%\Temp の下に作る
$work = Join-Path $env:LOCALAPPDATA ('Temp\lp-msi-test-' + [guid]::NewGuid().ToString('N').Substring(0, 8))
if (-not $LogDir) { $LogDir = Join-Path $work 'logs' }
New-Item -ItemType Directory -Force -Path $work, $LogDir | Out-Null
$LogDir = (Resolve-Path -LiteralPath $LogDir).Path
$customDir = Join-Path $work 'lp msi custom'
$customExe = Join-Path $customDir 'link-picker.exe'
$sentinel = Join-Path $work 'sentinel-path-entry'

$upgradeCode = [LinkPickerMsiTest]::GetProperty($Msi, 'UpgradeCode')
$version = [LinkPickerMsiTest]::GetProperty($Msi, 'ProductVersion')
$v = [version]$version
$nextVersion = "$($v.Major).$($v.Minor).$($v.Build + 1)"

# 関数の出力は並びがほどけるので (1 つだけなら文字列になる)、, で包んで並びのまま返す
function Get-Products { , [LinkPickerMsiTest]::RelatedProducts($upgradeCode) }

function Get-ProductVersion([string] $ProductCode) { [LinkPickerMsiTest]::ProductInfo($ProductCode, 'VersionString') }

function Test-Registered {
  (Test-Path -LiteralPath "HKCU:\$clientKey") -or (Test-Path -LiteralPath "HKCU:\$classKey") -or
  ($null -ne (Get-RegValue "HKCU:\$appsKey" 'LinkPicker'))
}

# windows-msi.ps1 で、zip から別の MSI を作る (別のプロセスで流し、Step Summary には書かせない)
function New-TestMsi([string] $Out, [string] $ProductVersion = '') {
  $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $root '.github\scripts\windows-msi.ps1'), '-Zip', $Zip, '-Out', $Out)
  if ($ProductVersion) { $arguments += @('-ProductVersion', $ProductVersion) }
  $summary = $env:GITHUB_STEP_SUMMARY
  $env:GITHUB_STEP_SUMMARY = $null
  try { & pwsh @arguments | Out-Host } finally { $env:GITHUB_STEP_SUMMARY = $summary }
  if ($LASTEXITCODE -ne 0) { throw "windows-msi.ps1 exited with $LASTEXITCODE" }
  Join-Path $Out 'link-picker-windows-x64.msi'
}

function Invoke-Msi([string] $Arguments, [string] $Name) {
  Invoke-MsiExec $Arguments (Join-Path $LogDir "$Name.log")
}

# 始める前に: link-picker の跡が無いこと (この試験は、それを入れて外す)
$traces = @(
  $dir, $stateDir, $startLnk, $desktopLnk, $marker, "HKCU:\$clientKey", "HKCU:\$classKey" |
    Where-Object { Test-Path -LiteralPath $_ }
)
if ($null -ne (Get-RegValue "HKCU:\$appsKey" 'LinkPicker')) { $traces += "HKCU\$appsKey\LinkPicker" }
if ((Get-Products).Count) { $traces += 'an installed Link Picker' }
if ($traces.Count) { throw "link-picker is already here, so the test does not start: $($traces -join ', ')" }

$origUserPath = Get-UserPathRaw
try {
  # 前からあるユーザーの PATH の項目 (入れても外しても残るか)
  Set-UserPathRaw ((@($origUserPath, $sentinel) | Where-Object { $_ }) -join ';')
  # 設定と控え (外しても残るか)。英語にして、断る文を読めるようにする
  New-Item -ItemType Directory -Force -Path $stateDir | Out-Null
  Set-Content -LiteralPath (Join-Path $stateDir 'settings.json') -Value '{"v":1,"lang":"en"}' -Encoding utf8NoBOM
  Set-Content -LiteralPath (Join-Path $stateDir 'state.json') -Value '{"version":1,"last":{"browser":"C:\\b\\browser.exe","profile":null}}' -Encoding utf8NoBOM
  $stateHash = { @(Get-ChildItem -LiteralPath $stateDir -File | Sort-Object Name | ForEach-Object { "$($_.Name)=$((Get-FileHash -LiteralPath $_.FullName).Hash)" }) -join ',' }
  $stateBefore = & $stateHash

  Write-Host '## 0. What link-picker install writes (in a sandbox), and the MSIs of the upgrade tests'
  Expand-Archive -LiteralPath $Zip -DestinationPath (Join-Path $work 'zip')
  $zipExe = Join-Path $work 'zip\link-picker-windows-x64\link-picker.exe'
  $sandbox = Join-Path $work 'sandbox'
  $sbAppData = Join-Path $sandbox 'appdata'
  $sbLocal = Join-Path $sandbox 'localappdata'
  New-Item -ItemType Directory -Force -Path (Join-Path $sbAppData 'link-picker'), $sbLocal | Out-Null
  Set-Content -LiteralPath (Join-Path $sbAppData 'link-picker\settings.json') -Value '{"v":1,"lang":"en"}' -Encoding utf8NoBOM
  $sbRegistry = "Software\link-picker-test\msi-$PID"
  $sbDir = Join-Path $sbLocal 'Programs\link-picker'
  $r = Invoke-Exe $zipExe @('install') -Env @{ APPDATA = $sbAppData; LOCALAPPDATA = $sbLocal; LINK_PICKER_TEST_REGISTRY = $sbRegistry }
  Check 'link-picker install in the sandbox exits 0' ($r.Code -eq 0) "code=$($r.Code) out=$($r.Out)"
  $wantClient = Get-RegValues "HKCU:\$sbRegistry\$clientKey" $sbDir
  $wantClass = Get-RegValues "HKCU:\$sbRegistry\$classKey" $sbDir
  $wantApp = Get-RegValue "HKCU:\$sbRegistry\$appsKey" 'LinkPicker'
  $wantLnk = Get-Lnk (Join-Path $sbAppData 'Microsoft\Windows\Start Menu\Programs\Link Picker.lnk') $sbDir
  Check 'the sandbox has the registration and the shortcut' ($wantClient.Count -gt 0 -and $wantClass.Count -gt 0 -and $wantApp -and $wantLnk -ne '(none)') "lnk=$wantLnk"

  $nextMsi = New-TestMsi (Join-Path $work 'next') $nextVersion
  $rebuildMsi = New-TestMsi (Join-Path $work 'rebuild')
  $rebuildCode = [LinkPickerMsiTest]::GetProperty($rebuildMsi, 'ProductCode')
  Check 'the rebuild has the same version and another ProductCode' (
    [LinkPickerMsiTest]::GetProperty($rebuildMsi, 'ProductVersion') -eq $version -and
    $rebuildCode -ne [LinkPickerMsiTest]::GetProperty($Msi, 'ProductCode')
  ) "rebuild=$rebuildCode"

  Write-Host '## 1. Default install (/qn), over an older copy of link-picker install'
  # install を 2 度打った写しの形: 版の resource の無い exe で、更新日時が作成日時より後 (Windows Installer は、利用者の
  # 直したファイルとみなす)。中身は MSI の exe と違えておく
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  Copy-Item -LiteralPath $zipExe -Destination $exe
  $stream = [IO.File]::Open($exe, [IO.FileMode]::Append)
  try { $stream.WriteByte(0) } finally { $stream.Dispose() }
  (Get-Item -LiteralPath $exe).CreationTime = (Get-Date).AddDays(-2)
  (Get-Item -LiteralPath $exe).LastWriteTime = (Get-Date).AddDays(-1)
  $rc = Invoke-Msi "/i `"$Msi`" /qn" '1-install'
  Check 'msiexec /i /qn exits 0' ($rc -eq 0) "exit=$rc"
  $exeHash = if (Test-Path -LiteralPath $exe) { (Get-FileHash -LiteralPath $exe).Hash } else { '(none)' }
  Check 'the MSI replaced the older copy of link-picker.exe' ($exeHash -eq (Get-FileHash -LiteralPath $zipExe).Hash) "hash=$exeHash"
  $files = @(Get-ChildItem -LiteralPath $dir -File -ErrorAction SilentlyContinue | ForEach-Object Name)
  Check 'the four files are in %LOCALAPPDATA%\Programs\link-picker' (Test-SameItems $files @('link-picker.exe', 'README.md', 'README.ja.md', 'LICENSE')) "files=$($files -join ', ')"
  $products = Get-Products
  Check 'one product of the UpgradeCode, with its version and name' (
    $products.Count -eq 1 -and (Get-ProductVersion $products[0]) -eq $version -and
    [LinkPickerMsiTest]::ProductInfo($products[0], 'InstalledProductName') -eq 'Link Picker'
  ) "products=$($products -join ', ')"
  Check 'the marker values: InstallDir, Registration, StartMenuShortcut' (Test-SameItems (Get-RegNames $marker) @('InstallDir', 'Registration', 'StartMenuShortcut')) "names=$((Get-RegNames $marker) -join ', ')"
  Check 'InstallDir is the folder' ((Get-RegValue $marker 'InstallDir') -eq "$dir\") "InstallDir=$(Get-RegValue $marker 'InstallDir')"
  $gotClient = Get-RegValues "HKCU:\$clientKey" $dir
  $gotClass = Get-RegValues "HKCU:\$classKey" $dir
  Check "HKCU\$clientKey holds what link-picker install writes" (Test-SameItems $gotClient $wantClient) "want:`n$($wantClient -join "`n")`ngot:`n$($gotClient -join "`n")"
  Check "HKCU\$classKey holds what link-picker install writes" (Test-SameItems $gotClass $wantClass) "want:`n$($wantClass -join "`n")`ngot:`n$($gotClass -join "`n")"
  Check "HKCU\$appsKey\LinkPicker is what link-picker install writes" ((Get-RegValue "HKCU:\$appsKey" 'LinkPicker') -eq $wantApp) "got=$(Get-RegValue "HKCU:\$appsKey" 'LinkPicker')"
  $r = Invoke-Exe $exe @('--settings', 'check', 'registered=on', 'start-menu=on')
  Check 'the installed exe: --settings check registered=on start-menu=on' ($r.Code -eq 0) "code=$($r.Code) out=$($r.Out)"
  $gotLnk = Get-Lnk $startLnk $dir
  Check 'the Start menu shortcut is the one link-picker install places' ($gotLnk -eq $wantLnk) "want=$wantLnk`ngot=$gotLnk"
  Check 'no desktop shortcut' (-not (Test-Path -LiteralPath $desktopLnk)) $desktopLnk
  Check 'the folder is not in PATH' ((Get-PathCount $dir) -eq 0) "PATH=$(Get-UserPathRaw)"
  $r = Invoke-Exe $exe @('--version')
  Check 'the installed exe is of the version' ($r.Out -eq "link-picker $version") "out=$($r.Out)"

  Write-Host '## 2. The same MSI again (/qn)'
  $rc = Invoke-Msi "/i `"$Msi`" /qn" '2-again'
  Check 'msiexec /i /qn of the installed MSI exits 0' ($rc -eq 0) "exit=$rc"
  Check 'still one product' ((Get-Products).Count -eq 1) "products=$((Get-Products) -join ', ')"

  Write-Host '## 3. install and uninstall leave the MSI alone'
  foreach ($case in @(@($exe, 'the installed exe'), @($zipExe, 'the zip''s exe'))) {
    foreach ($command in @('install', 'uninstall')) {
      $r = Invoke-Exe $case[0] @($command)
      Check "$command from $($case[1]) refuses and names the MSI and its folder" ($r.Code -eq 1 -and $r.Out -match 'MSI' -and $r.Out.IndexOf($dir, [StringComparison]::OrdinalIgnoreCase) -ge 0) "code=$($r.Code) out=$($r.Out)"
    }
  }
  $r = Invoke-Exe $exe @('--settings', 'check', 'registered=on', 'start-menu=on')
  Check 'nothing changed: the files, the registration and the shortcut' ((Test-Path -LiteralPath $exe) -and $r.Code -eq 0) "code=$($r.Code) out=$($r.Out)"
  Check 'nothing changed: the settings and the saved choice' ((& $stateHash) -eq $stateBefore) (& $stateHash)

  Write-Host '## 4. Modify: add the desktop shortcut and PATH, remove the Start menu shortcut and the registration'
  $rc = Invoke-Msi "/i `"$Msi`" /qn ADDLOCAL=DesktopShortcut,UserPath REMOVE=StartMenuShortcut,Registration" '4-modify'
  Check 'msiexec /i ADDLOCAL REMOVE exits 0' ($rc -eq 0) "exit=$rc"
  $gotDesktop = Get-Lnk $desktopLnk $dir
  Check 'the desktop shortcut is the same shortcut' ($gotDesktop -eq $wantLnk) "want=$wantLnk`ngot=$gotDesktop"
  Check 'the Start menu shortcut is gone' (-not (Test-Path -LiteralPath $startLnk)) $startLnk
  Check 'the registration is gone (both keys and the value)' (-not (Test-Registered)) ''
  Check 'the folder is in PATH once' ((Get-PathCount $dir) -eq 1) "PATH=$(Get-UserPathRaw)"
  $w = Invoke-Exe 'where.exe' @('link-picker') -Env @{ PATH = (Get-FreshPath) }
  $first = ($w.Out -split "`r?`n")[0].Trim()
  Check 'a new process finds link-picker on PATH' ($w.Code -eq 0 -and $first -and ([IO.Path]::GetFullPath($first) -eq [IO.Path]::GetFullPath($exe))) "code=$($w.Code) out=$($w.Out)"
  $r = Invoke-Exe $exe @('--settings', 'check', 'registered=off', 'start-menu=off')
  Check 'the installed exe: --settings check registered=off start-menu=off' ($r.Code -eq 0) "code=$($r.Code) out=$($r.Out)"
  Check 'the marker values: InstallDir, DesktopShortcut, UserPath' (Test-SameItems (Get-RegNames $marker) @('InstallDir', 'DesktopShortcut', 'UserPath')) "names=$((Get-RegNames $marker) -join ', ')"

  Write-Host "## 5. Upgrade to $nextVersion"
  $rc = Invoke-Msi "/i `"$nextMsi`" /qn" '5-upgrade'
  Check 'msiexec /i of the next version exits 0' ($rc -eq 0) "exit=$rc"
  $products = Get-Products
  Check 'one product, of the next version' ($products.Count -eq 1 -and (Get-ProductVersion $products[0]) -eq $nextVersion) "products=$($products -join ', ')"
  Check 'the folder stays' (Test-Path -LiteralPath $exe) $exe
  Check 'the parts stay: the desktop shortcut and PATH, without the Start menu shortcut and the registration' (
    (Test-Path -LiteralPath $desktopLnk) -and -not (Test-Path -LiteralPath $startLnk) -and -not (Test-Registered)
  ) ''
  Check 'the folder is in PATH once' ((Get-PathCount $dir) -eq 1) "PATH=$(Get-UserPathRaw)"

  Write-Host "## 6. Downgrade to $version"
  $rc = Invoke-Msi "/i `"$Msi`" /qn" '6-downgrade'
  Check 'msiexec /i of the older version fails' ($rc -ne 0 -and $rc -ne 3010) "exit=$rc"
  $products = Get-Products
  Check 'the next version stays' ($products.Count -eq 1 -and (Get-ProductVersion $products[0]) -eq $nextVersion) "products=$($products -join ', ')"

  Write-Host '## 7. Uninstall (/x)'
  $rc = Invoke-Msi "/x `"$nextMsi`" /qn" '7-uninstall'
  Check 'msiexec /x exits 0' ($rc -eq 0) "exit=$rc"
  Check 'no product' ((Get-Products).Count -eq 0) "products=$((Get-Products) -join ', ')"
  Check 'the folder is gone' (-not (Test-Path -LiteralPath $dir)) $dir
  Check 'the shortcuts are gone' (-not (Test-Path -LiteralPath $startLnk) -and -not (Test-Path -LiteralPath $desktopLnk)) ''
  Check 'the registration is gone' (-not (Test-Registered)) ''
  Check 'the marker key is gone' (-not (Test-Path -LiteralPath $marker)) $marker
  Check 'the folder is out of PATH, and the entry from before stays' ((Get-PathCount $dir) -eq 0 -and (Get-PathCount $sentinel) -eq 1) "PATH=$(Get-UserPathRaw)"
  Check 'the settings and the saved choice stay' ((& $stateHash) -eq $stateBefore) (& $stateHash)

  Write-Host '## 8. A folder with a space (INSTALLFOLDER, ADDLOCAL), upgraded by another build of the same version'
  $rc = Invoke-Msi "/i `"$Msi`" /qn INSTALLFOLDER=`"$customDir`" ADDLOCAL=Core,Registration,UserPath" '8-install-custom'
  Check 'msiexec /i INSTALLFOLDER ADDLOCAL exits 0' ($rc -eq 0) "exit=$rc"
  Check 'link-picker.exe is in the folder with a space' (Test-Path -LiteralPath $customExe) $customExe
  Check 'the default folder is not made' (-not (Test-Path -LiteralPath $dir)) $dir
  Check 'InstallDir is the folder with a space' ((Get-RegValue $marker 'InstallDir') -eq "$customDir\") "InstallDir=$(Get-RegValue $marker 'InstallDir')"
  $r = Invoke-Exe $customExe @('--settings', 'check', 'registered=on', 'start-menu=off')
  Check 'registered with the exe in the folder with a space, without a Start menu shortcut' ($r.Code -eq 0) "code=$($r.Code) out=$($r.Out)"
  Check 'the folder with a space is in PATH once' ((Get-PathCount $customDir) -eq 1) "PATH=$(Get-UserPathRaw)"
  $r = Invoke-Exe $customExe @('uninstall')
  Check 'uninstall refuses and names the folder with a space' ($r.Code -eq 1 -and $r.Out.IndexOf($customDir, [StringComparison]::OrdinalIgnoreCase) -ge 0) "code=$($r.Code) out=$($r.Out)"
  # 変えるときも、覚えた置き場所に部品を足す
  $rc = Invoke-Msi "/i `"$Msi`" /qn ADDLOCAL=DesktopShortcut" '8-modify-custom'
  Check 'msiexec /i ADDLOCAL=DesktopShortcut at the folder with a space exits 0' ($rc -eq 0) "exit=$rc"
  $gotDesktop = Get-Lnk $desktopLnk $customDir
  Check 'the desktop shortcut starts the exe in the folder with a space' ($gotDesktop -eq $wantLnk) "want=$wantLnk`ngot=$gotDesktop"
  $rc = Invoke-Msi "/i `"$rebuildMsi`" /qn" '8-rebuild'
  Check 'msiexec /i of another build of the same version exits 0' ($rc -eq 0) "exit=$rc"
  $products = Get-Products
  Check 'one product: the rebuild' ($products.Count -eq 1 -and $products[0] -eq $rebuildCode) "products=$($products -join ', ') rebuild=$rebuildCode"
  $r = Invoke-Exe $customExe @('--settings', 'check', 'registered=on', 'start-menu=off')
  Check 'the folder and the parts stay' ($r.Code -eq 0 -and (Get-PathCount $customDir) -eq 1) "code=$($r.Code) out=$($r.Out) PATH=$(Get-UserPathRaw)"
  $rc = Invoke-Msi "/x `"$rebuildMsi`" /qn" '8-uninstall'
  Check 'msiexec /x exits 0' ($rc -eq 0) "exit=$rc"
  Check 'the folder with a space is gone' (-not (Test-Path -LiteralPath $customDir)) $customDir
  Check 'the desktop shortcut is gone' (-not (Test-Path -LiteralPath $desktopLnk)) $desktopLnk
  Check 'the registration, the PATH entry and the marker key are gone' (
    -not (Test-Registered) -and (Get-PathCount $customDir) -eq 0 -and -not (Test-Path -LiteralPath $marker)
  ) "PATH=$(Get-UserPathRaw)"
  Check 'no product' ((Get-Products).Count -eq 0) "products=$((Get-Products) -join ', ')"
} finally {
  # 途中で落ちても、入れたものを外し、PATH と置いたものを戻す
  foreach ($product in (Get-Products)) {
    Start-Process -FilePath 'msiexec.exe' -ArgumentList "/x $product /qn /norestart" -Wait -NoNewWindow
  }
  Set-UserPathRaw $origUserPath
  if (Test-Path -LiteralPath $dir) { Remove-Item -Recurse -Force -LiteralPath $dir }
  if (Test-Path -LiteralPath $stateDir) { Remove-Item -Recurse -Force -LiteralPath $stateDir }
  Remove-Item -Recurse -Force -LiteralPath "HKCU:\Software\link-picker-test\msi-$PID" -ErrorAction SilentlyContinue
  $logsInside = $LogDir.StartsWith($work, [StringComparison]::OrdinalIgnoreCase)
  if (-not $logsInside -and (Test-Path -LiteralPath $work)) { Remove-Item -Recurse -Force -LiteralPath $work }
}

Complete-Tests
