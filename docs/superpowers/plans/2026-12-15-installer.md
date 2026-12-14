# link-picker インストーラーと Release Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** ユーザーごとの MSI (WiX v3) と zip を作り、PR ごとの CI で入れる・変える・上げる・外すを試し、tag から下書きの Release を作る。

**Architecture:**

- `installer/windows/link-picker.wxs` が MSI の形を持ち、`.github/scripts/windows-dist.ps1` が zip を、`.github/scripts/windows-msi.ps1` がその zip から MSI を作る
- アプリの側は、MSI の印 (`HKCU\Software\pollenjp\link-picker` の `InstallDir`) があれば `install`・`uninstall` を断る
- wxs の形と値は Linux でも流れる `tests/installer.rs` が突き合わせ、入れる・外すは GitHub の Windows の runner で `tests/windows/msi-install.test.ps1` が確かめる
- `.github/workflows/release.yml` が tag から下書きの Release を作り、本文は `.github/scripts/release-notes.sh` が CHANGELOG.md の節から作る

**Tech Stack:** Rust 1.100.1 (edition 2024)・`windows` 0.101・`windows-registry` 0.101・WiX Toolset v3.14 (GitHub の `windows-2025` の runner)・PowerShell 7・bash と awk・GitHub Actions・nix flake (Linux の試験)

**Spec:** `docs/superpowers/specs/2026-12-15-installer-design.md` (設定の設計 `docs/superpowers/specs/2026-12-14-settings-design.md` の §15 の上に足す)

## Global Constraints

- UpgradeCode は `DFF64A84-6A35-4FC2-9346-A654E5EF2BAC` で、変えない
- 部品の ID は `Core`・`Registration`・`StartMenuShortcut`・`DesktopShortcut`・`UserPath`
- 印のキーは `HKCU\Software\pollenjp\link-picker`、値は `InstallDir` (文字列) と部品ごとの DWORD 1
- 成果物は `link-picker-windows-x64.zip`・`link-picker-windows-x64.msi` と、それぞれの `.sha256` (`<小文字の 16 進>  <名前>` と LF)
- zip と MSI の中身は `link-picker.exe`・`README.md`・`README.ja.md`・`LICENSE` の 4 つ
- custom action は property を置くもの (type 51) だけ
- `light` は `-wx` で、外す ICE は ICE61 と ICE91 だけ
- 依存の crate を足さない
- 利用者の PC (この WSL と、その下の Windows) では msiexec を打たず、WiX を入れず、本物の置き場所に向けて `install`・`uninstall`・`--settings set` を打たない
- commit の message と PR は英語、docs (spec と plan) は日本語、README は英語と日本語の両方を直す、コードのコメントは日本語

## Review Focus

- 空白を含む置き場所 (`C:\Users\a b\…`): 登録のコマンドと PATH の項目が割れない (Task 5 の置き場所を替える試験で、空白を含むフォルダに入れる)
- 同じ MSI をもう一度 `/qn` で入れる: 0 で終わり、product は 1 つのまま (Task 5 の `reinstall the same msi`)
- CHANGELOG の節に日本語や記号がある: 本文に字のまま出る (Task 1 の `notes keep non-ASCII text`)
- 違う版の tag (`v0.2.0` を `0.1.0` の版で打った): 下書きを作らずに落ちる (Task 1 の `tag of another version fails`)
- 試験の口と印の両方があるとき: 印は試験の口の下でだけ読み、本物の印を見ない (Task 2 の `msi_install_is_left_to_the_msi`)

---

### Task 1: Release の本文と CHANGELOG

**Files:**
- Create: `.github/scripts/release-notes.sh`・`tests/release-notes.test.sh`・`CHANGELOG.md`・`.github/workflows/release-notes.yml`

**Interfaces:**
- Produces: `bash .github/scripts/release-notes.sh [<tag>]` が本文を stdout に出す (そろわなければ終了コード 1 と stderr の理由、stdout は空)

- [ ] **Step 1:** `tests/release-notes.test.sh` を書く: 一時フォルダに `Cargo.toml`・`CHANGELOG.md`・script の写しを置いて流し、`v0.1.0` と `v0.1.0-rc.1` が通る・`v0.2.0` と `0.1.0` (v なし) が落ちる・節が無い・節が空なら落ちる・`## Changes` の後に節、`## Assets` の後に成果物の説明が出る・折り返しの行がつながる・code block の中は変わらない・日本語の字がそのまま出る、を確かめる
- [ ] **Step 2:** 試験が落ちることを確かめる (`bash tests/release-notes.test.sh`)
- [ ] **Step 3:** `release-notes.sh` を書く (op-reason の script を、`Cargo.toml` の `[package]` の `version` だけを読む形にする)
- [ ] **Step 4:** `CHANGELOG.md` に `## 0.1.0 — 2026-12-15` の節を書き、`bash .github/scripts/release-notes.sh v0.1.0` と試験が通ることを確かめる
- [ ] **Step 5:** `release-notes.yml` (CHANGELOG.md・`Cargo.toml`・2 つの script・この workflow を変えた PR と main への push で、script と試験を流す) を書く
- [ ] **Step 6:** commit

### Task 2: MSI で入れたときの install・uninstall

**Files:**
- Create: `src/shortcut.rs`
- Modify: `src/lib.rs`・`src/register.rs`・`src/win/shortcut.rs`・`src/win/install.rs`・`src/text/cli.rs`・`tests/settings.rs`

**Interfaces:**
- Produces:
  - `link_picker::shortcut::{NAME, ARGS, DESCRIPTION}` (`"Link Picker.lnk"`・`"--settings"`・`"Link Picker settings"`)
  - `link_picker::register::{MSI_KEY, MSI_INSTALL_DIR}` (`r"Software\pollenjp\link-picker"`・`"InstallDir"`)
  - `text::cli::install_left_to_msi(lang, dir: &str) -> String`・`text::cli::uninstall_left_to_msi(lang, dir: &str) -> String`

- [ ] **Step 1:** `tests/settings.rs` に `msi_install_is_left_to_the_msi` を書く: 試験の口の下の `Software\pollenjp\link-picker` に `InstallDir` を置くと、`install` が 1 で終わり `MSI` を含む文を出し、置き場所の exe も登録も作らない、`uninstall` も 1 で終わり settings.json を消さない
- [ ] **Step 2:** 芯の試験 `text::cli` に、2 つの文が置き場所を含むことを足し、落ちることを確かめる (`nix develop "path:$PWD/nix" --command cargo test`)
- [ ] **Step 3:** ショートカットの 3 つの定数を `src/shortcut.rs` に移し、`register.rs` に印の 2 つの定数を足し、`install`・`uninstall` の頭で `reg::read_value(MSI_KEY, MSI_INSTALL_DIR)` を読んで、あれば `Err` を返す (使い方の文にも MSI のときの 1 行を足す)
- [ ] **Step 4:** Linux の試験・clippy (host と `x86_64-pc-windows-gnu`)・fmt を通す
- [ ] **Step 5:** commit

### Task 3: wxs と静的な確かめ

**Files:**
- Create: `installer/windows/link-picker.wxs`・`tests/installer.rs`

**Interfaces:**
- Consumes: Task 2 の `shortcut::*`・`register::{registration, MSI_KEY, MSI_INSTALL_DIR, CLIENT_KEY, CLASS_KEY, REGISTERED_APPS_KEY, APP_KEY, DISPLAY_NAME}`
- Produces: wxs が受ける変数 `ProductVersion`・`StageDir` (zip を開いたフォルダ)・`LicenseRtf`

- [ ] **Step 1:** `tests/installer.rs` を書く (wxs を `include_str!` で読み、コメントを除いて要素と属性を拾う小さな読み手を持つ): `product_identity`・`per_user_package_and_upgrades`・`only_the_user_s_registry_and_folders`・`features_and_levels`・`registration_matches_install`・`shortcuts_match_the_app`・`key_paths_are_markers` (exe の File の `DefaultVersion` と `DefaultLanguage` も)・`only_property_custom_actions`・`path_entry`・`files_match_the_zip_script` (`windows-dist.ps1` の `$files`)・`exit_text_and_well_formed` (ASCII と、コメントの中の `--`)
- [ ] **Step 2:** 試験が落ちる (wxs が無い) ことを確かめる
- [ ] **Step 3:** wxs を書く (spec §5・§6・§7。Remember Property の 3 つの custom action・`WixUI_FeatureTree`・`WIXUI_EXITDIALOGOPTIONALTEXT`・`MajorUpgrade AllowSameVersionUpgrades="yes"`・登録の部品の `RemoveRegistryKey` 2 つ・`Core` の印のキーの `RemoveRegistryKey`・exe の File の `DefaultVersion="$(var.ProductVersion).0"` と `DefaultLanguage="1033"`)
- [ ] **Step 4:** 試験を通す
- [ ] **Step 5:** commit

### Task 4: zip と MSI の script、C runtime

**Files:**
- Create: `.github/scripts/windows-dist.ps1`・`.github/scripts/windows-msi.ps1`・`.cargo/config.toml`
- Modify: `.gitignore` (`/dist/`)

**Interfaces:**
- Produces:
  - `windows-dist.ps1 -Exe <exe> -Out <dir>` → `<dir>\link-picker-windows-x64.zip` と `.sha256`
  - `windows-msi.ps1 -Zip <zip> -Out <dir> [-ProductVersion <X.Y.Z>] [-WixBin <dir>]` → `<dir>\link-picker-windows-x64.msi` と `.sha256` (`-ProductVersion` は試験だけが使い、exe の版と違う版の MSI を作る)

- [ ] **Step 1:** `windows-dist.ps1` を書く: 4 つを stage に写し、exe の `--version` が `Cargo.toml` の版か確かめ、zip にして中身が 4 つだけか確かめ、`.sha256` を書く
- [ ] **Step 2:** `windows-msi.ps1` を書く: zip を開き、stage のファイルが wxs の `File` と同じか確かめ、exe の `--version` から版を取り、`LICENSE` を RTF にし、`candle -wx -arch x64` と `light -wx -ext WixUIExtension -sice:ICE61 -sice:ICE91` を流し、msi.dll で ProductVersion・ProductName・UpgradeCode・`ALLUSERS` が無いこと・Summary Information の Word Count の bit 8・Registry の表の Root が HKCU だけであることを確かめ、`.sha256` を書く
- [ ] **Step 3:** `.cargo/config.toml` に `[target.x86_64-pc-windows-msvc] rustflags = ["-C", "target-feature=+crt-static"]` を書く
- [ ] **Step 4:** PowerShell の構文を、利用者の PC の `pwsh.exe` か `powershell.exe` の parser で確かめる (`[System.Management.Automation.Language.Parser]::ParseFile`。流さない)
- [ ] **Step 5:** commit

### Task 5: MSI の試験

**Files:**
- Create: `tests/windows/lib.ps1`・`tests/windows/msi-install.test.ps1`

**Interfaces:**
- Consumes: Task 4 の 2 つの script
- Produces: `msi-install.test.ps1 -Msi <msi> -Zip <zip>` (`CI` が無ければ断る。次の版と同じ版の別の build の MSI を、一時のフォルダに `windows-msi.ps1` で作る)

- [ ] **Step 1:** `lib.ps1` に `Check`・`Complete-Tests`・msi.dll の読み手 (`GetProperty`・`RelatedProducts`・`ProductInfo`)・`Invoke-MsiExec` (`/norestart` を付ける)・`Invoke-Exe` (環境変数を足して起こし、終了コードと出力を返す。60 秒で打ち切る)・`Get-RegValues` (キーの木の値を `<exe>` に置き換えて並べる)・`Get-Lnk` を書く
- [ ] **Step 2:** `msi-install.test.ps1` を spec §12 の順で書く (`install` の古い写しの上に既定で入れる・同じ MSI をもう一度・混ぜる・変える・上げる・下げる・外す・空白を含む置き場所に入れて部品を足し、同じ版の別の build で上げて外す)。関数から並びを返すときは `,` で包む (1 つだけのとき文字列にほどけない)。`finally` で、残った product を外し、ユーザーの PATH を戻し、置いたファイルを消す
- [ ] **Step 3:** PowerShell の parser で構文を確かめる (流さない)
- [ ] **Step 4:** commit

### Task 6: CI と release の workflow

**Files:**
- Modify: `.github/workflows/ci.yml`
- Create: `.github/workflows/release.yml`

- [ ] **Step 1:** `ci.yml` の windows の job を `windows-2025` にし、release build の後に C runtime の確かめ (`dumpbin /dependents`)・zip・MSI・`sha256sum -c`・MSI の試験・artifact (zip・MSI・2 つの `.sha256`) を足す
- [ ] **Step 2:** `release.yml` を書く: `notes` (Linux、本文を artifact に)・`windows` (`windows-2025`、`ci.yml` と同じ build と試験、4 つのファイルを artifact に)・`release` (`contents: write`、`gh release create "$GITHUB_REF_NAME" … --draft --verify-tag`、tag に `-` があれば `--prerelease`)
- [ ] **Step 3:** action は今の `ci.yml` と同じ commit で固定し、download-artifact も commit で固定する
- [ ] **Step 4:** commit

### Task 7: README と spec の残り

**Files:**
- Modify: `README.md`・`README.ja.md`

- [ ] **Step 1:** 入れ方を Release の MSI と zip にし (落とし方・SHA-256・部品の表・黙って入れる・上げる・変える・既定のブラウザにする・署名が無いこと)、外し方・コマンドの表・作り方・試験・CI を直し、Release の出し方の節を足す (spec §13)
- [ ] **Step 2:** 英語版と日本語版の節の並びがそろっているかを見る
- [ ] **Step 3:** `python3 docs/images/make_readme_svgs.py --check` が通る (README の図の alt を変えていない) ことを確かめる
- [ ] **Step 4:** commit

### Task 8: 仕上げ

- [ ] **Step 1:** Linux の `cargo test`・clippy (host と `x86_64-pc-windows-gnu`、`-D warnings`)・`cargo fmt --check`・README の図の `--check`・`bash tests/release-notes.test.sh`・cross の release build を通す
- [ ] **Step 2:** 枝全体を、新しい reviewer の subagent に見てもらい、直す
- [ ] **Step 3:** public 語彙の検査をしてから push し、PR を出す (merge しない・tag を打たない)
