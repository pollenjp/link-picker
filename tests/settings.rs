//! Windows で、build した exe の `--settings`・`install`・`uninstall`・設定の窓を確かめる (設計 §12)。
//!
//! どの試験も、`APPDATA`・`LOCALAPPDATA` を一時フォルダに、`LINK_PICKER_TEST_REGISTRY` を HKCU の下の一時のキーに
//! 向けて exe を起こす。本物の登録・設定・控え・スタートメニューには触れない。設定の窓の試験は、ログオンごとに 1 つの
//! 窓を使うので、`CI` があるときだけ流す (机の上で流すと、利用者の窓を前に出して閉じてしまう)。
#![cfg(windows)]

mod common;

use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use common::{EXE, Running, Sandbox, TEST_REGISTRY, exit_code, may_use_the_screen, wait_for};
use serde_json::Value;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontIndirectW, DT_CALCRECT, DT_NOPREFIX, DT_SINGLELINE, DT_WORDBREAK, DeleteObject,
    DrawTextW, GetDC, HFONT, HGDIOBJ, ReleaseDC, SelectObject,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
    SystemParametersInfoForDpi,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_GROUPBOX, EnumWindows, FindWindowW, GW_CHILD,
    GW_HWNDNEXT, GWL_STYLE, GetClassNameW, GetDlgItem, GetWindow, GetWindowLongW, GetWindowRect,
    IsWindowVisible, NONCLIENTMETRICSW, PostMessageW, SMTO_ABORTIFHUNG, SPI_GETNONCLIENTMETRICS,
    SendMessageTimeoutW, WM_CLOSE, WM_COMMAND, WM_GETTEXT,
};
use windows::core::{BOOL, PCWSTR, w};
use windows_registry::CURRENT_USER;

const CLASS_KEY: &str = r"Software\Classes\LinkPickerURL";
const CLIENT_KEY: &str = r"Software\Clients\StartMenuInternet\LinkPicker";

/// 設定の窓を待つ長さの上限。
const WINDOW_TIMEOUT: Duration = Duration::from_secs(15);
/// 設定の窓はログオンごとに 1 つなので、窓を使う試験は 1 つずつ流す。
static ONE_WINDOW: Mutex<()> = Mutex::new(());

fn get(sandbox: &Sandbox, name: &str) -> String {
    let (code, out) = sandbox.run(&["--settings", "get", name]);
    assert_eq!(code, 0, "get {name}: {out}");
    out.trim().to_string()
}

#[test]
fn file_settings_roundtrip() {
    let s = Sandbox::new("file");
    let (code, out) = s.run(&["--settings", "set", "lang", "ja"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.settings()["lang"], "ja");
    assert_eq!(get(&s, "lang"), "ja");
    assert_eq!(s.run(&["--settings", "check", "lang=ja"]).0, 0);
    assert_eq!(s.run(&["--settings", "check", "lang=en"]).0, 1);
    let (code, out) = s.run(&["--settings", "set", "lang=en", "remember-last=off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.settings()["rememberLast"], false);
    let (code, out) = s.run(&["--settings", "set", "lang=en", "remember-last=off"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lang: already en"), "{out}");
}

#[test]
fn usage_mistakes_exit_2() {
    let s = Sandbox::new("usage");
    for args in [
        &["--settings", "set", "nope", "on"][..],
        &["--settings", "set", "default-browser", "on"],
        &["--settings", "check"],
        &["--settings", "list", "extra"],
        &["--bogus"],
    ] {
        let (code, out) = s.run(args);
        assert_eq!(code, 2, "{args:?}: {out}");
    }
}

#[test]
fn browser_rows_settings() {
    let s = Sandbox::new("rows");
    let (code, out) = s.run(&["--settings", "set", "browser.edge/Default", "off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.settings()["hidden"][0], "edge/Default");
    assert_eq!(get(&s, "browser.edge/Default"), "off");
    let (code, out) = s.run(&[
        "--settings",
        "set",
        "browser-order",
        "edge/Default, chrome/Default",
    ]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(get(&s, "browser-order"), "edge/Default,chrome/Default");
    assert_eq!(s.run(&["--settings", "set", "browser-order=default"]).0, 0);
    assert!(s.settings().get("order").is_none());
}

#[test]
fn forget_last_removes_state() {
    let s = Sandbox::new("forget");
    std::fs::write(
        s.state_path(),
        r#"{"version":1,"last":{"browser":"C:\\x\\chrome.exe","profile":"Default"}}"#,
    )
    .unwrap();
    let (code, out) = s.run(&["--settings", "forget-last"]);
    assert_eq!(code, 0, "{out}");
    assert!(!s.state_path().exists());
    let (code, out) = s.run(&["--settings", "forget-last"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("no saved choice"), "{out}");
}

#[test]
fn registered_on_off() {
    let s = Sandbox::new("registered");
    assert_eq!(get(&s, "registered"), "off");
    let (code, out) = s.run(&["--settings", "set", "registered", "on"]);
    assert_eq!(code, 0, "{out}");
    let command = s
        .reg_value(&format!(r"{CLASS_KEY}\shell\open\command"), "")
        .expect("the open command under the test key");
    assert!(command.contains("--single-argument %1"), "{command}");
    assert!(
        command
            .to_lowercase()
            .contains(&EXE.to_lowercase().replace('/', r"\")),
        "{command}"
    );
    assert_eq!(s.run(&["--settings", "check", "registered=on"]).0, 0);
    let (code, out) = s.run(&["--settings", "set", "registered", "off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        s.reg_value(&format!(r"{CLASS_KEY}\shell\open\command"), ""),
        None
    );
    assert_eq!(s.run(&["--settings", "check", "registered=off"]).0, 0);
}

#[test]
fn test_registry_keeps_real_keys() {
    let real = || {
        CURRENT_USER
            .open(format!(r"{CLASS_KEY}\shell\open\command"))
            .and_then(|k| k.get_string(""))
            .ok()
    };
    let real_client = || CURRENT_USER.open(CLIENT_KEY).is_ok();
    let before = (real(), real_client());
    let s = Sandbox::new("realkeys");
    assert_eq!(s.run(&["--settings", "set", "registered", "on"]).0, 0);
    assert_eq!((real(), real_client()), before);
    assert_eq!(s.run(&["--settings", "set", "registered", "off"]).0, 0);
    assert_eq!((real(), real_client()), before);
}

#[test]
fn default_browser_reads_user_choice() {
    let s = Sandbox::new("default");
    assert_eq!(get(&s, "default-browser"), "off");
    s.set_user_choice("http", "LinkPickerURL");
    s.set_user_choice("https", "LinkPickerURL");
    assert_eq!(get(&s, "default-browser"), "on");
    s.set_user_choice("https", "ChromeHTML");
    let (code, out) = s.run(&["--settings", "get", "default-browser", "--json"]);
    assert_eq!(code, 0, "{out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["settings"][0]["value"], "off");
    assert_eq!(v["settings"][0]["state"], "not-default");
    assert_eq!(v["settings"][0]["detail"]["https"], "ChromeHTML");
}

#[test]
fn start_menu_on_off() {
    let s = Sandbox::new("startmenu");
    let (code, out) = s.run(&["--settings", "set", "start-menu", "on"]);
    assert_eq!(code, 0, "{out}");
    assert!(s.shortcut_path().exists());
    assert_eq!(s.run(&["--settings", "check", "start-menu=on"]).0, 0);
    let (code, out) = s.run(&["--settings", "set", "start-menu", "off"]);
    assert_eq!(code, 0, "{out}");
    assert!(!s.shortcut_path().exists());
}

#[test]
fn foreign_shortcut_is_untouched() {
    let s = Sandbox::new("foreign");
    let path = s.shortcut_path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"not a shortcut").unwrap();
    let (code, out) = s.run(&["--settings", "set", "start-menu", "on"]);
    assert_eq!(code, 1, "{out}");
    let (code, out) = s.run(&["--settings", "set", "start-menu", "off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(std::fs::read(&path).unwrap(), b"not a shortcut");
    let (code, out) = s.run(&["uninstall"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(std::fs::read(&path).unwrap(), b"not a shortcut");
}

#[test]
fn install_then_uninstall() {
    let s = Sandbox::new("install");
    let (code, out) = s.run(&["install"]);
    assert_eq!(code, 0, "{out}");
    let installed = s
        .localappdata()
        .join(r"Programs\link-picker\link-picker.exe");
    assert!(installed.exists(), "{out}");
    assert!(s.shortcut_path().exists(), "{out}");
    let (code, out) = s.run_exe(
        &installed,
        &["--settings", "check", "registered=on", "start-menu=on"],
    );
    assert_eq!(code, 0, "{out}");
    let (code, out) = s.run_exe(&installed, &["uninstall"]);
    assert_eq!(code, 0, "{out}");
    // 動いていた exe は %TEMP% へ動いて残るので、ここで消す
    if let Some(moved) = out
        .lines()
        .find_map(|l| l.strip_prefix("Moved the running exe: "))
    {
        let _ = std::fs::remove_file(moved.trim());
    }
    assert!(!installed.exists(), "{out}");
    assert!(!s.shortcut_path().exists(), "{out}");
    assert!(!s.settings_path().exists(), "{out}");
    assert_eq!(
        s.reg_value(&format!(r"{CLASS_KEY}\shell\open\command"), ""),
        None
    );
}

#[test]
fn msi_install_is_left_to_the_msi() {
    // MSI の印 (試験の口の下の Software\pollenjp\link-picker の InstallDir) があれば、install も uninstall も断る
    let s = Sandbox::new("msi");
    let msi_dir = s.dir.join(r"msi folder\link-picker");
    CURRENT_USER
        .create(format!(r"{}\Software\pollenjp\link-picker", s.registry))
        .unwrap()
        .set_string("InstallDir", format!(r"{}\", msi_dir.display()))
        .unwrap();
    let installed = s
        .localappdata()
        .join(r"Programs\link-picker\link-picker.exe");

    let (code, out) = s.run(&["install"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("MSI"), "{out}");
    assert!(out.contains(&msi_dir.display().to_string()), "{out}");
    assert!(!installed.exists(), "{out}");
    assert!(!s.shortcut_path().exists(), "{out}");
    assert_eq!(
        s.reg_value(&format!(r"{CLASS_KEY}\shell\open\command"), ""),
        None
    );

    let (code, out) = s.run(&["uninstall"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("MSI"), "{out}");
    assert!(s.settings_path().exists(), "{out}");
}

#[test]
fn renamed_exe_manages_its_shortcut() {
    let s = Sandbox::new("renamed");
    let renamed = s.dir.join("link-picker (1).exe");
    std::fs::copy(EXE, &renamed).unwrap();
    let (code, out) = s.run_exe(&renamed, &["--settings", "set", "start-menu", "on"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        s.run_exe(&renamed, &["--settings", "check", "start-menu=on"])
            .0,
        0
    );
    let (code, out) = s.run_exe(&renamed, &["--settings", "set", "start-menu", "off"]);
    assert_eq!(code, 0, "{out}");
    assert!(!s.shortcut_path().exists());
}

#[test]
fn blank_test_hook_refuses() {
    // 空の口で本物のレジストリに書かないことを確かめる。書いてしまう誤りがあれば本物の登録を替えるので、CI だけで流す
    if std::env::var_os("CI").is_none() {
        eprintln!(
            "skipped: runs only where CI is set (a regression would write the real registration)"
        );
        return;
    }
    let real = || {
        CURRENT_USER
            .open(format!(r"{CLASS_KEY}\shell\open\command"))
            .and_then(|k| k.get_string(""))
            .ok()
    };
    let before = real();
    let s = Sandbox::new("blankhook");
    for blank in ["", "  ", r"\"] {
        let (code, out) = s
            .command(Path::new(EXE))
            .env(TEST_REGISTRY, blank)
            .args(["--settings", "set", "registered", "on"])
            .output()
            .map(|o| {
                (
                    o.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&o.stdout).into_owned(),
                )
            })
            .unwrap();
        assert_eq!(code, 1, "{blank:?}: {out}");
        assert!(out.contains(TEST_REGISTRY), "{blank:?}: {out}");
        assert_eq!(real(), before, "{blank:?}: the real registration changed");
    }
}

#[test]
fn list_json_shape() {
    let s = Sandbox::new("list");
    let (code, out) = s.run(&["--settings", "list", "--json"]);
    assert_eq!(code, 0, "{out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["v"], 1);
    assert_eq!(v["info"]["version"], env!("CARGO_PKG_VERSION"));
    let names: Vec<&str> = v["settings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    for name in [
        "registered",
        "default-browser",
        "lang",
        "remember-last",
        "open-button-at-cursor",
        "history",
        "history-limit",
        "history-hotkey",
        "browser-order",
        "start-menu",
        "tray",
    ] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    assert_eq!(v["info"]["historyCount"], 0);
}

#[test]
fn history_and_hotkey_settings_roundtrip() {
    let s = Sandbox::new("history-settings");
    assert_eq!(get(&s, "history"), "on");
    assert_eq!(get(&s, "history-limit"), "500");
    assert_eq!(get(&s, "history-hotkey"), "Ctrl+Alt+H");

    let (code, out) = s.run(&[
        "--settings",
        "set",
        "history=off",
        "history-limit=200",
        "history-hotkey=win+alt+h",
    ]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.settings()["history"], false);
    assert_eq!(s.settings()["historyLimit"], 200);
    assert_eq!(s.settings()["historyHotkey"], "Alt+Win+H");
    assert_eq!(
        s.run(&[
            "--settings",
            "check",
            "history=off",
            "history-limit=200",
            "history-hotkey=Alt+Win+H",
        ])
        .0,
        0
    );

    let (code, out) = s.run(&[
        "--settings",
        "set",
        "history=default",
        "history-limit=default",
        "history-hotkey=default",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(s.settings().get("history").is_none());
    assert!(s.settings().get("historyLimit").is_none());
    assert!(s.settings().get("historyHotkey").is_none());

    // Invalid values exit 2
    assert_eq!(s.run(&["--settings", "set", "history-limit", "0"]).0, 2);
    assert_eq!(s.run(&["--settings", "set", "history-hotkey", "H"]).0, 2);
}

#[test]
fn open_button_at_cursor_roundtrip() {
    let s = Sandbox::new("open-button");
    assert_eq!(get(&s, "open-button-at-cursor"), "on");
    let (code, out) = s.run(&["--settings", "set", "open-button-at-cursor", "off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.settings()["openButtonAtCursor"], false);
    assert_eq!(get(&s, "open-button-at-cursor"), "off");
    let check = |value: &str| {
        let wanted = format!("open-button-at-cursor={value}");
        s.run(&["--settings", "check", &wanted]).0
    };
    assert_eq!((check("off"), check("on")), (0, 1));
    let (code, out) = s.run(&["--settings", "set", "open-button-at-cursor=on"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        s.settings().get("openButtonAtCursor").is_none(),
        "the default is not written"
    );
    let (code, out) = s.run(&["--settings", "set", "open-button-at-cursor", "yes"]);
    assert_eq!(code, 2, "{out}");
}

#[test]
fn clear_history_removes_file() {
    let s = Sandbox::new("clear-history");
    std::fs::write(
        s.history_path(),
        r#"{"v":1,"entries":[{"openedAt":"2026-12-22T09:50:12Z","url":"https://example.com/","browserId":"chrome/Default","browserExe":"C:\\chrome.exe","profile":"Default","browserLabel":"Google Chrome · Home","desktopName":null}]}"#,
    )
    .unwrap();
    let (code, out) = s.run(&["--settings", "clear-history"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("cleared the link history"), "{out}");
    assert!(!s.history_path().exists());
    let (code, out) = s.run(&["--settings", "clear-history"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("already empty"), "{out}");
}

#[test]
fn tray_run_on_off_and_foreign() {
    let s = Sandbox::new("tray");
    let run_key = r"Software\Microsoft\Windows\CurrentVersion\Run";
    assert_eq!(get(&s, "tray"), "off");
    let (code, out) = s.run(&["--settings", "set", "tray", "on"]);
    assert_eq!(code, 0, "{out}");
    let val = s
        .reg_value(run_key, "LinkPicker")
        .expect("Run value written under test key");
    assert!(val.contains("--tray"), "{val}");
    assert_eq!(s.run(&["--settings", "check", "tray=on"]).0, 0);

    let (code, out) = s.run(&["--settings", "set", "tray", "off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.reg_value(run_key, "LinkPicker"), None);
    assert_eq!(s.run(&["--settings", "check", "tray=off"]).0, 0);

    // Foreign Run value is never overwritten or removed
    CURRENT_USER
        .create(format!(r"{}\{run_key}", s.registry))
        .unwrap()
        .set_string("LinkPicker", r#""C:\other\app.exe" --bg"#)
        .unwrap();
    let (code, out) = s.run(&["--settings", "set", "tray", "on"]);
    assert_eq!(code, 1, "{out}");
    let (code, out) = s.run(&["--settings", "set", "tray", "off"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        s.reg_value(run_key, "LinkPicker").as_deref(),
        Some(r#""C:\other\app.exe" --bg"#)
    );
}

#[test]
fn uninstall_cleans_tray_run_value() {
    let s = Sandbox::new("uninstall-tray");
    let run_key = r"Software\Microsoft\Windows\CurrentVersion\Run";
    assert_eq!(s.run(&["install"]).0, 0);
    let installed = s
        .localappdata()
        .join(r"Programs\link-picker\link-picker.exe");
    assert_eq!(
        s.run_exe(&installed, &["--settings", "set", "tray", "on"])
            .0,
        0
    );
    assert!(s.reg_value(run_key, "LinkPicker").is_some());
    let (code, out) = s.run_exe(&installed, &["uninstall"]);
    assert_eq!(code, 0, "{out}");
    if let Some(moved) = out
        .lines()
        .find_map(|l| l.strip_prefix("Moved the running exe: "))
    {
        let _ = std::fs::remove_file(moved.trim());
    }
    assert_eq!(s.reg_value(run_key, "LinkPicker"), None);
}

fn find_window() -> Option<HWND> {
    // SAFETY: 決まった名前の class の窓を探すだけ。
    unsafe { FindWindowW(w!("LinkPickerSettings"), PCWSTR::null()) }
        .ok()
        .filter(|h| !h.is_invalid())
}

unsafe extern "system" fn count_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut name = [0u16; 64];
    // SAFETY: lparam は count_windows が渡した usize への pointer。
    unsafe {
        let n = GetClassNameW(hwnd, &mut name).max(0) as usize;
        if String::from_utf16_lossy(&name[..n]) == "LinkPickerSettings" {
            *(lparam.0 as *mut usize) += 1;
        }
    }
    BOOL(1)
}

fn count_windows() -> usize {
    let mut count = 0usize;
    // SAFETY: count_window は EnumWindows の間だけ count を使う。
    unsafe {
        let _ = EnumWindows(
            Some(count_window),
            LPARAM(&mut count as *mut usize as isize),
        );
    }
    count
}

/// 設定の窓を開き、見えるまで待つ。
fn open_window(s: &Sandbox) -> (Running, HWND) {
    let child = s.spawn_quiet(&[]);
    // SAFETY: 窓が見えているかを読むだけ。
    let shown = || find_window().filter(|h| unsafe { IsWindowVisible(*h) }.as_bool());
    assert!(
        wait_for(WINDOW_TIMEOUT, || shown().is_some()),
        "the settings window did not open"
    );
    (child, shown().unwrap())
}

fn close_window(mut child: Running, hwnd: HWND) {
    // SAFETY: 設定の窓に閉じる知らせを置くだけ。
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    assert_eq!(
        exit_code(&mut child, WINDOW_TIMEOUT),
        Some(0),
        "the settings window did not close"
    );
}

/// 窓にメッセージを送って、答えを受け取る (固まった窓を待ち続けない)。
fn send(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> usize {
    let mut answer = 0usize;
    // SAFETY: 設定の窓とその部品に送るだけ。pointer を渡すのは text_of だけで、その buffer は答えを受け取るまで生きている。
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            msg,
            WPARAM(wparam),
            LPARAM(lparam),
            SMTO_ABORTIFHUNG,
            10_000,
            Some(&mut answer),
        )
    };
    assert_ne!(sent.0, 0, "no answer to the message {msg:#x}");
    answer
}

#[test]
fn settings_window_is_single() {
    if !may_use_the_screen() {
        return;
    }
    let _one = ONE_WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    let s = Sandbox::new("window");
    let (first, hwnd) = open_window(&s);
    let mut second = s.spawn_quiet(&["--settings"]);
    assert_eq!(
        exit_code(&mut second, WINDOW_TIMEOUT),
        Some(0),
        "the second process did not end"
    );
    assert_eq!(count_windows(), 1);
    close_window(first, hwnd);
}

#[test]
fn settings_window_turns_open_button_at_cursor_off_and_on() {
    if !may_use_the_screen() {
        return;
    }
    let _one = ONE_WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    let s = Sandbox::new("window-open-button");
    let (child, hwnd) = open_window(&s);
    // src/win/settings/window.rs の ID_OPEN_BUTTON
    const ID: usize = 124;
    // SAFETY: 窓の部品を番号で引くだけ。
    let check = unsafe { GetDlgItem(Some(hwnd), ID as i32) }.expect("the check box");
    assert_eq!(send(check, BM_GETCHECK, 0, 0), 1, "on by default");
    let click = |on: bool| {
        send(check, BM_SETCHECK, usize::from(on), 0);
        // 押した知らせ (BN_CLICKED は 0)
        send(hwnd, WM_COMMAND, ID, check.0 as isize);
    };
    click(false);
    assert_eq!(s.settings()["openButtonAtCursor"], false);
    assert_eq!(get(&s, "open-button-at-cursor"), "off");
    click(true);
    assert!(s.settings().get("openButtonAtCursor").is_none());
    assert_eq!(send(check, BM_GETCHECK, 0, 0), 1);
    close_window(child, hwnd);
}

/// 部品の字 (`WM_GETTEXT` は、ほかの process の部品にも buffer を渡せる)。
fn text_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 1024];
    let n = send(hwnd, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as isize);
    String::from_utf16_lossy(&buf[..n])
}

/// 設定の窓の部品 1 つ。
struct Part {
    class: String,
    text: String,
    style: u32,
    rect: RECT,
}

impl Part {
    /// ボタンの種類 (`BS_…`)。ボタンでなければ None。
    fn button(&self) -> Option<i32> {
        (self.class == "Button").then_some((self.style & 0xf) as i32)
    }
}

fn parts(hwnd: HWND) -> Vec<Part> {
    let mut parts = Vec::new();
    // SAFETY: 窓の子を順にたどり、class・style・位置を読むだけ。
    unsafe {
        let mut next = GetWindow(hwnd, GW_CHILD);
        while let Ok(child) = next {
            let mut name = [0u16; 64];
            let n = GetClassNameW(child, &mut name).max(0) as usize;
            let mut rect = RECT::default();
            GetWindowRect(child, &mut rect).unwrap();
            parts.push(Part {
                class: String::from_utf16_lossy(&name[..n]),
                text: text_of(child),
                style: GetWindowLongW(child, GWL_STYLE) as u32,
                rect,
            });
            next = GetWindow(child, GW_HWNDNEXT);
        }
    }
    parts
}

/// 設定の窓と同じ字体 (Windows の UI の字体) で、字の大きさを測る。
struct Ruler(HFONT);

impl Ruler {
    fn new(dpi: u32) -> Ruler {
        let mut metrics = NONCLIENTMETRICSW {
            cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        // SAFETY: metrics は呼んでいる間だけ生きていればよい。字は落とすときに消す。
        unsafe {
            SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS.0,
                metrics.cbSize,
                Some(&mut metrics as *mut NONCLIENTMETRICSW as *mut core::ffi::c_void),
                0,
                dpi,
            )
            .unwrap();
            Ruler(CreateFontIndirectW(&metrics.lfMessageFont))
        }
    }

    /// 字の幅と高さ。`wrap` があれば、その幅で折り返す。
    fn size(&self, text: &str, wrap: Option<i32>) -> (i32, i32) {
        // 長さ 0 でも、DrawTextW は渡した所を読む
        if text.is_empty() {
            return (0, 0);
        }
        let mut buf: Vec<u16> = text.encode_utf16().collect();
        let mut rect = RECT {
            right: wrap.unwrap_or(1),
            ..Default::default()
        };
        let lines = if wrap.is_some() {
            DT_WORDBREAK
        } else {
            DT_SINGLELINE
        };
        // SAFETY: 画面の DC は借りてすぐ返し、選んだ字も戻す。
        unsafe {
            let dc = GetDC(None);
            let old = SelectObject(dc, HGDIOBJ(self.0.0));
            DrawTextW(dc, &mut buf, &mut rect, DT_CALCRECT | DT_NOPREFIX | lines);
            SelectObject(dc, old);
            ReleaseDC(None, dc);
        }
        (rect.right, rect.bottom)
    }
}

impl Drop for Ruler {
    fn drop(&mut self) {
        // SAFETY: 自分で作った字を消すだけ。
        let _ = unsafe { DeleteObject(HGDIOBJ(self.0.0)) };
    }
}

/// 英語でも日本語でも、部品の字が切れず、部品が重ならない。日本語の窓が、英語の窓より下へ伸びない (低い画面では、
/// 窓の下がもう画面の端に届いている)。
#[test]
fn settings_window_texts_fit_in_both_languages() {
    if !may_use_the_screen() {
        return;
    }
    let _one = ONE_WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: この process の座標を物理 px にするだけ。2 度目からは失敗する。
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    // STATIC の style (Win32_System_SystemServices の feature を入れずに済ませる)
    const SS_ENDELLIPSIS: u32 = 0x4000;
    const SS_PATHELLIPSIS: u32 = 0x8000;
    let mut heights = Vec::new();
    for lang in ["en", "ja"] {
        let s = Sandbox::new(&format!("window-texts-{lang}"));
        assert_eq!(s.run(&["--settings", "set", "lang", lang]).0, 0);
        std::fs::write(
            s.state_path(),
            r#"{"version":1,"last":{"browser":"C:\\x\\b.exe","profile":"Default"}}"#,
        )
        .unwrap();
        let (child, hwnd) = open_window(&s);
        // SAFETY: 窓の DPI と位置を読むだけ。
        let (dpi, top) = unsafe {
            let mut rect = RECT::default();
            GetWindowRect(hwnd, &mut rect).unwrap();
            (GetDpiForWindow(hwnd), rect.top)
        };
        let parts = parts(hwnd);
        close_window(child, hwnd);

        let px = |dip: i32| dip * dpi as i32 / 96;
        let ruler = Ruler::new(dpi);
        for p in &parts {
            let (w, h) = (p.rect.right - p.rect.left, p.rect.bottom - p.rect.top);
            let need = ruler.size(&p.text, None).0;
            let fits = match p.button() {
                // 見出しの左右の線、四角とその後ろの空き、ボタンの縁
                Some(BS_GROUPBOX) => need + px(16) <= w,
                Some(BS_AUTOCHECKBOX) => need + px(20) <= w,
                Some(_) => need + px(12) <= w,
                None if p.class != "Static" => true,
                // exe のパスは、途中を省いてよい
                None if p.style & SS_PATHELLIPSIS != 0 => true,
                None if p.style & SS_ENDELLIPSIS != 0 => need <= w,
                None => ruler.size(&p.text, Some(w)).1 <= h,
            };
            assert!(fits, "{lang}: {:?} does not fit in {w} x {h}", p.text);
        }

        let (groups, inner): (Vec<&Part>, Vec<&Part>) =
            parts.iter().partition(|p| p.button() == Some(BS_GROUPBOX));
        assert_eq!(groups.len(), 6, "{lang}: the groups");
        let right = groups.iter().map(|p| p.rect.right).max().unwrap();
        for (i, a) in inner.iter().enumerate() {
            assert!(a.rect.right <= right, "{lang}: {:?} sticks out", a.text);
            for b in &inner[i + 1..] {
                let apart = a.rect.right <= b.rect.left
                    || b.rect.right <= a.rect.left
                    || a.rect.bottom <= b.rect.top
                    || b.rect.bottom <= a.rect.top;
                assert!(apart, "{lang}: {:?} is over {:?}", a.text, b.text);
            }
        }
        // 画面より高い窓は Windows が縮めるので、窓でなく、いちばん下の部品の端を比べる
        heights.push(parts.iter().map(|p| p.rect.bottom - top).max().unwrap());
    }
    assert!(
        heights[1] <= heights[0],
        "the Japanese window ends at {}, the English one at {}",
        heights[1],
        heights[0]
    );
}
