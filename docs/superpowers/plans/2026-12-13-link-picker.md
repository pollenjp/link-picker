# link-picker Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** リンクを受けて、開くブラウザ・profile と desktop を選ぶ窓を出し、選んだ desktop の窓で開く Windows の exe を作る。

**Architecture:**

- 1 つの crate (lib と bin) にする
- `src/*.rs` は Windows に依らない芯で、Linux の `cargo test` で確かめる
- `src/win/` は Win32 の呼び出しを薄く包み、芯の関数に値を渡すだけにする

**Tech Stack:** Rust 1.100.1 (edition 2024)・`windows` 0.101・`windows-registry` 0.101・`serde_json` 1.0.154・`winquote` 0.1.1・`embed-manifest` 1.5.1 (build)・nix flake (rust-overlay と mingw-w64)・GitHub Actions

**Spec:** `docs/superpowers/specs/2026-12-13-link-picker-design.md`

## Global Constraints

- 依存の crate は公開から 7 日を過ぎた版だけを Cargo.lock に置く (`cargo update --precise` で下げる)
- Rust は 1.100.1 (`rust-toolchain.toml` と `nix/flake.nix`)
- 非公開の API (IVirtualDesktopManagerInternal など) を使わない
- URL は http・https だけを受け、ブラウザには `--` の後ろに渡す
- 登録は HKCU だけに書き、名前は `LinkPicker`・ProgID は `LinkPickerURL`・見せる名前は `Link Picker`
- 窓の言葉は日本語、字は `lfMessageFont`、manifest は PerMonitorV2 と Common Controls v6
- 手元の確かめで interop から動かすのは `--list` だけ

## Review Focus

- `"` や空白を含む URL が `--single-argument` の後ろに来る: 生のコマンドラインの残りを 1 つの URL として読み、引数を割らない (Task 2 の `single_argument_keeps_quotes_and_spaces`)
- `-` で始まる字や `file:`・`javascript:` の URL: 開かずに断る (Task 2 の `rejects_other_schemes`)
- PWA の窓 (AUMID に `_crx_`) と profile の窓が並ぶ: PWA の窓を profile の窓に数えない (Task 4 の `pwa_window_is_not_a_profile_window`)
- Chrome の安定版と Beta が同じ PC にある: exe のパスで取り違えない (Task 4 の `beta_is_not_stable`)
- desktop が 1 つだけでレジストリに `VirtualDesktopIDs` が無い: 「この desktop」だけの列で開ける (Task 5 の `no_desktops_gives_single_row`)

---

### Task 1: 骨組みと作る道具

**Files:**
- Create: `Cargo.toml`・`Cargo.lock`・`rust-toolchain.toml`・`build.rs`・`src/lib.rs`・`src/main.rs`・`nix/flake.nix`・`nix/flake.lock`

**Interfaces:**
- Produces: `link_picker::run() -> i32` (Windows では `win::main()`、ほかでは「Windows 専用」と出して 1)

- [ ] **Step 1:** `rust-toolchain.toml` に `channel = "1.100.1"`・`components = ["clippy", "rustfmt"]`・`profile = "minimal"` を書く
- [ ] **Step 2:** `build.rs` で `CARGO_CFG_WINDOWS` があるときだけ `embed_manifest(new_manifest("pollenjp.LinkPicker"))` を呼ぶ
- [ ] **Step 3:** `src/main.rs` に `#![windows_subsystem = "windows"]` と `std::process::exit(link_picker::run())` を書く
- [ ] **Step 4:** 確かめる

Run: `nix develop path:$PWD/nix --command cargo test` と `nix develop path:$PWD/nix --command cargo build --release --target x86_64-pc-windows-gnu`
Expected: どちらも通る

- [ ] **Step 5:** Commit (`chore: Rust の crate と nix の devShell を置く`)

### Task 2: URL と引数

**Files:**
- Create: `src/url.rs`・`src/cli.rs`

**Interfaces:**
- Produces: `url::validate_url(raw: &str) -> Result<String, UrlError>`・`enum UrlError { Empty, NotHttp(String), ControlChar }`・`cli::parse(args: &[String], raw_command_line: Option<&str>) -> Result<Command, CliError>`・`enum Command { Pick(String), List, Install, Uninstall, Help, Version, NoArgs }`・`enum CliError { Url(UrlError), Unknown(String), TooMany }`・`cli::single_argument_rest(raw: &str) -> Option<&str>`

- [ ] **Step 1: 試験を書く**

```rust
#[test] fn accepts_http_and_https() { assert_eq!(validate_url("HTTPS://example.com/a?b=c"), Ok("HTTPS://example.com/a?b=c".into())); }
#[test] fn trims_surrounding_whitespace() { assert_eq!(validate_url("  https://e.com  "), Ok("https://e.com".into())); }
#[test] fn rejects_other_schemes() { for u in ["file:///C:/x", "javascript:alert(1)", "--new-window", "ftp://x", "https://"] { assert!(matches!(validate_url(u), Err(UrlError::NotHttp(_)))); } }
#[test] fn rejects_control_chars() { assert_eq!(validate_url("https://e.com/\n--x"), Err(UrlError::ControlChar)); }
#[test] fn single_argument_keeps_quotes_and_spaces() {
    let raw = r#""C:\Program Files\lp\link-picker.exe" --single-argument https://e.com/a"b c"#;
    assert_eq!(single_argument_rest(raw), Some(r#"https://e.com/a"b c"#));
}
#[test] fn parse_commands() { /* [] → NoArgs, ["--list"]・["list"] → List, ["install"], ["uninstall"], ["-h"] → Help, ["--version"], ["--bogus"] → Unknown, ["https://a","https://b"] → TooMany */ }
```

- [ ] **Step 2:** `cargo test` で落ちるのを見る
- [ ] **Step 3: 実装する**
  - `single_argument_rest` は program の語を飛ばし、空白の後の `--single-argument` と空白 1 つの後ろを返す
  - `parse` は args の頭が `--single-argument` なら raw の残りを使い、raw が無ければ残りの args を空白でつなぐ
- [ ] **Step 4:** `cargo test` で通るのを見る
- [ ] **Step 5:** Commit

### Task 3: desktop と Local State

**Files:**
- Create: `src/desktop.rs`・`src/profile.rs`

**Interfaces:**
- Produces: `struct Guid(pub u128)` (`windows::core::GUID::to_u128` と同じ並び)・`Guid::from_bytes_le([u8; 16])`・`Guid::parse(&str) -> Option<Guid>`・`Display` (`{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`)・`parse_desktop_ids(&[u8]) -> Vec<Guid>`・`struct Desktop { id: Guid, number: usize, name: Option<String> }`・`Desktop::label() -> String`・`struct Profile { dir: String, name: String, email: Option<String> }`・`parse_local_state(json: &str) -> Result<Vec<Profile>, String>`

- [ ] **Step 1: 試験を書く**

```rust
#[test] fn guid_from_registry_bytes() {
    let g = Guid::from_bytes_le([4,3,2,1, 6,5, 8,7, 9,10,11,12,13,14,15,16]);
    assert_eq!(g.0, 0x01020304_0506_0708_090a_0b0c0d0e0f10);
    assert_eq!(g.to_string(), "{01020304-0506-0708-090A-0B0C0D0E0F10}");
}
#[test] fn desktop_ids_split_into_chunks() { /* 32 バイト → 2 個、33 バイト → 2 個、0 → 空 */ }
#[test] fn label_uses_name_or_number() { /* Some("仕事") → "仕事"、None・空白 → "デスクトップ 2" */ }
#[test] fn reads_info_cache_in_profiles_order() { /* profiles_order ["Profile 2","Default"]、info_cache に Default・Profile 1・Profile 2 → [Profile 2, Default, Profile 1] */ }
#[test] fn orders_unlisted_profiles_naturally() { /* ["Profile 10","Profile 2","Default","Other"] → [Default, Profile 2, Profile 10, Other] */ }
#[test] fn display_name_rules() { /* name → name、is_using_default_name + gaia_name → gaia_name、空 → shortcut_name → dir */ }
#[test] fn skips_ephemeral_and_omitted() {}
```

- [ ] **Step 2〜4:** 落ちるのを見る → 実装 → 通るのを見る
- [ ] **Step 5:** Commit

### Task 4: ブラウザ・AUMID・引数・登録・控え

**Files:**
- Create: `src/browser.rs`・`src/aumid.rs`・`src/launch.rs`・`src/register.rs`・`src/state.rs`

**Interfaces:**
- Consumes: `Profile` (Task 3)
- Produces: `struct KnownBrowser { name, exe_suffix, user_data }`・`KNOWN_BROWSERS`・`identify(exe: &str) -> Option<&'static KnownBrowser>`・`exe_from_command(&str) -> Option<String>`・`same_path(a, b) -> bool`・`struct RegisteredBrowser { key: String, name: Option<String>, command: String }`・`struct Browser { name: String, exe: String, known: Option<&'static KnownBrowser>, profiles: Vec<Profile> }`・`collect_browsers(entries: Vec<RegisteredBrowser>, self_exe: &str, load_profiles: impl Fn(&'static KnownBrowser) -> Vec<Profile>) -> Vec<Browser>`・`aumid::profile_id(dir) -> String`・`aumid::profile_dir_for<'a>(aumid: &str, profiles: &'a [Profile]) -> Option<&'a str>`・`launch::chromium_args(profile_dir: &str, new_window: bool, url: &str) -> Vec<String>`・`launch::plain_args(url) -> Vec<String>`・`register::{APP_KEY, PROG_ID, DISPLAY_NAME, CLIENT_KEY, CLASS_KEY, REGISTERED_APPS_KEY}`・`struct RegValue { key, name, data }`・`register::open_command(exe) -> Result<String, String>`・`register::registration(exe) -> Result<Vec<RegValue>, String>`・`register::settings_uri() -> String`・`struct Choice { browser_exe: String, profile: Option<String> }`・`state::parse_state(&str) -> Option<Choice>`・`state::state_json(&Choice) -> String`

- [ ] **Step 1: 試験を書く**

```rust
#[test] fn identify_known_paths() { /* HKLM と per-user の chrome.exe → Google Chrome、(x86) の msedge.exe → Microsoft Edge、firefox.exe → None */ }
#[test] fn beta_is_not_stable() { assert_eq!(identify(r"C:\Program Files\Google\Chrome Beta\Application\chrome.exe").unwrap().name, "Google Chrome Beta"); }
#[test] fn collect_skips_self_ie_and_duplicates() { /* Chrome 2 つ (大文字小文字違い)・IEXPLORE.EXE・自分・Firefox・Edge → [Google Chrome, Microsoft Edge, Mozilla Firefox] */ }
#[test] fn chrome_profile_window() { assert_eq!(profile_dir_for("Chrome.UserData.Profile1", &ps), Some("Profile 1")); }
#[test] fn default_window() { assert_eq!(profile_dir_for("MSEdge", &ps), Some("Default")); }
#[test] fn pwa_window_is_not_a_profile_window() { assert_eq!(profile_dir_for("Chrome._crx_abc.UserData.Profile1", &ps), None); }
#[test] fn existing_window_args() { assert_eq!(chromium_args("Profile 1", false, "https://e.com"), ["--profile-directory=Profile 1", "--", "https://e.com"]); }
#[test] fn new_window_args() { assert_eq!(chromium_args("Default", true, "https://e.com"), ["--profile-directory=Default", "--new-window", "--", "https://e.com"]); }
#[test] fn open_command_quotes_exe_and_uses_single_argument() {
    assert_eq!(open_command(r"C:\Users\a b\x.exe").unwrap(), r#""C:\Users\a b\x.exe" --single-argument %1"#);
}
#[test] fn registration_has_url_associations() { /* http・https → LinkPickerURL、RegisteredApplications の LinkPicker → CLIENT_KEY\Capabilities */ }
#[test] fn settings_uri_names_app() { assert_eq!(settings_uri(), "ms-settings:defaultapps?registeredAppUser=LinkPicker"); }
#[test] fn state_roundtrip() {}
```

- [ ] **Step 2〜4:** 落ちるのを見る → 実装 → 通るのを見る
- [ ] **Step 5:** Commit

### Task 5: 選ぶ窓の行と一覧の文

**Files:**
- Create: `src/model.rs`・`src/listing.rs`

**Interfaces:**
- Consumes: `Browser`・`Desktop`・`Guid`・`Choice`
- Produces: `struct BrowserRow { label, browser: usize, profile: Option<usize> }`・`browser_rows(&[Browser]) -> Vec<BrowserRow>`・`row_for_digit(len: usize, digit: u32) -> Option<usize>`・`initial_row(&[BrowserRow], &[Browser], Option<&Choice>) -> usize`・`choice_for(&BrowserRow, &[Browser]) -> Choice`・`struct DesktopRow { label, desktop: Option<usize>, is_current: bool }`・`desktop_rows(&[Desktop], Option<Guid>) -> Vec<DesktopRow>`・`desktop_row_for_digit(&[DesktopRow], &[Desktop], digit: u32) -> Option<usize>`・`struct WindowInfo { hwnd: isize, exe: String, aumid: Option<String>, desktop: Option<Guid>, minimized: bool }`・`format_listing(version: &str, &[Browser], &[Desktop], Option<Guid>, &[WindowInfo]) -> String`

- [ ] **Step 1: 試験を書く**

```rust
#[test] fn rows_number_first_nine() { /* 10 行 → 1〜9 は "N  " で始まり、10 行目は空白で始まる */ }
#[test] fn row_label_with_email() { /* "1  Google Chrome · Work  a@example.com" */ }
#[test] fn initial_row_uses_last_choice() { /* exe を大文字小文字を無視して比べ、無ければ 0 */ }
#[test] fn desktop_rows_current_first() { /* 3 つで今が 2 → ["2  この desktop (デスクトップ 2)", "1  デスクトップ 1", "3  デスクトップ 3"] */ }
#[test] fn desktop_digit_maps_to_number() {}
#[test] fn no_desktops_gives_single_row() { /* [] → ["この desktop"] */ }
#[test] fn listing_mentions_profiles_desktops_and_windows() {}
```

- [ ] **Step 2〜4:** 落ちるのを見る → 実装 → 通るのを見る
- [ ] **Step 5:** Commit

### Task 6: Windows の読み取りと `--list`

**Files:**
- Create: `src/win/mod.rs`・`src/win/wide.rs`・`src/win/console.rs`・`src/win/reg.rs`・`src/win/vdesk.rs`・`src/win/wins.rs`・`src/win/inventory.rs`

**Interfaces:**
- Consumes: Task 2〜5 の芯
- Produces: `console::emit(text: &str)`・`console::message_box(text: &str, error: bool)`・`reg::registered_browsers() -> Vec<RegisteredBrowser>`・`reg::desktops() -> Vec<Desktop>`・`reg::current_desktop() -> Option<Guid>`・`vdesk::Vdm::new() -> Option<Vdm>` と `desktop_of(HWND) -> Option<Guid>`・`is_on_current(HWND) -> Option<bool>`・`move_to(HWND, Guid) -> windows::core::Result<()>`・`wins::browser_windows(&[Browser], Option<&Vdm>) -> Vec<(HWND, WindowInfo)>`・`inventory::browsers(self_exe: &str) -> Vec<Browser>`

- [ ] **Step 1: 実装する**
  - StartMenuInternet は HKLM・`SOFTWARE\WOW6432Node`・HKCU を読む
  - 窓は見える・持ち主なし・tool window でない窓で、プロセスの exe をプロセスごとに 1 回だけ引く
- [ ] **Step 2:** cross build して interop で `--list` を動かし、その PC のブラウザ・profile・desktop と、窓ごとの profile と desktop が出るのを見る
- [ ] **Step 3:** Commit

### Task 7: 置く・外す

**Files:**
- Create: `src/win/install.rs`

**Interfaces:**
- Consumes: `register::registration`・`register::settings_uri`・`reg`
- Produces: `install::install() -> Result<String, String>`・`install::uninstall() -> Result<String, String>`

- [ ] **Step 1:** spec の「置く・外す」のとおりに実装し、登録の後と消した後に `SHChangeNotify(SHCNE_ASSOCCHANGED)` を呼ぶ
- [ ] **Step 2:** cross build と clippy が通るのを見る (手元では動かさない)
- [ ] **Step 3:** Commit

### Task 8: 選ぶ窓と開く

**Files:**
- Create: `src/win/picker.rs`・`src/win/open.rs`

**Interfaces:**
- Consumes: `model`・`wins`・`vdesk`・`launch`・`state`
- Produces: `picker::run(url: String) -> i32`・`open::open_on_current(url: &str, browser: &Browser, profile: Option<&Profile>, vdm: Option<&Vdm>) -> Result<std::process::Child, String>`・`open::switch_to(picker: HWND, target: &Desktop, desktops: &[Desktop], vdm: &Vdm) -> Result<(), String>`

- [ ] **Step 1: 選ぶ窓を作る**
  - spec の「選ぶ窓」のとおりに作る
  - キーは message loop で `IsDialogMessageW` の前に数字と ←→ を見る
- [ ] **Step 2:** 開く流れを作る (spec の「開く」)
- [ ] **Step 3:** cross build と clippy が通るのを見る
- [ ] **Step 4:** Commit

### Task 9: CI と README

**Files:**
- Create: `.github/workflows/ci.yml`・`README.md` (書き直す)

- [ ] **Step 1: workflow を書く**
  - `windows-latest` の job (fmt・clippy・test・release build・artifact) と、Linux の job (`flake-lock-age check`・devShell で test と GNU の cross build) を書く
  - action は commit の SHA で固定する
- [ ] **Step 2:** README に使い方・置き方・作り方・確かめ方を書く
- [ ] **Step 3:** push して CI が通るのを見る
