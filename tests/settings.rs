//! Windows で、build した exe の `--settings`・`install`・`uninstall`・設定の窓を確かめる (設計 §12)。
//!
//! どの試験も、`APPDATA`・`LOCALAPPDATA` を一時フォルダに、`LINK_PICKER_TEST_REGISTRY` を HKCU の下の一時のキーに
//! 向けて exe を起こす。本物の登録・設定・控え・スタートメニューには触れない。設定の窓の試験は、ログオンごとに 1 つの
//! 窓を使うので、`CI` があるときだけ流す (机の上で流すと、利用者の窓を前に出して閉じてしまう)。
#![cfg(windows)]

use std::ffi::OsString;
use std::io::Read;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Storage::FileSystem::GetLongPathNameW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetClassNameW, PostMessageW, WM_CLOSE,
};
use windows::core::{BOOL, HSTRING, PCWSTR, w};
use windows_registry::CURRENT_USER;

const EXE: &str = env!("CARGO_BIN_EXE_link-picker");
const TEST_REGISTRY: &str = "LINK_PICKER_TEST_REGISTRY";
const CLASS_KEY: &str = r"Software\Classes\LinkPickerURL";
const CLIENT_KEY: &str = r"Software\Clients\StartMenuInternet\LinkPicker";

/// exe を待つ長さの上限 (止まった exe が CI の job を止めないように)。
const EXE_TIMEOUT: Duration = Duration::from_secs(60);

/// パスの長い名前 (GitHub の runner の `%TEMP%` は 8.3 の短い名前になっている)。
fn long_path(path: &Path) -> PathBuf {
    let mut buf = vec![0u16; 1024];
    // SAFETY: buffer の長さを渡すだけ。
    let n = unsafe { GetLongPathNameW(&HSTRING::from(path.as_os_str()), Some(&mut buf)) } as usize;
    if n == 0 || n >= buf.len() {
        return path.to_path_buf();
    }
    PathBuf::from(OsString::from_wide(&buf[..n]))
}

/// 起こした子のプロセス。落とすと、まだ動いていれば止める。
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// 一時フォルダと一時のキー。落とすと消す。
struct Sandbox {
    dir: PathBuf,
    registry: String,
}

impl Sandbox {
    fn new(name: &str) -> Sandbox {
        let id = format!("{name}-{}", std::process::id());
        let dir = long_path(&std::env::temp_dir()).join(format!("link-picker-test-{id}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("appdata").join("link-picker")).unwrap();
        std::fs::create_dir_all(dir.join("localappdata")).unwrap();
        let sandbox = Sandbox {
            dir,
            registry: format!(r"Software\link-picker-test\{id}"),
        };
        // 出力を英語にする (試験の process のコンソールの code page によらず読めるように)
        std::fs::write(sandbox.settings_path(), "{\"v\":1,\"lang\":\"en\"}\n").unwrap();
        sandbox
    }

    fn appdata(&self) -> PathBuf {
        self.dir.join("appdata")
    }

    fn localappdata(&self) -> PathBuf {
        self.dir.join("localappdata")
    }

    fn settings_path(&self) -> PathBuf {
        self.appdata().join("link-picker").join("settings.json")
    }

    fn state_path(&self) -> PathBuf {
        self.appdata().join("link-picker").join("state.json")
    }

    fn history_path(&self) -> PathBuf {
        self.appdata().join("link-picker").join("history.json")
    }

    fn shortcut_path(&self) -> PathBuf {
        self.appdata()
            .join(r"Microsoft\Windows\Start Menu\Programs")
            .join("Link Picker.lnk")
    }

    fn command(&self, exe: &Path) -> Command {
        let mut cmd = Command::new(exe);
        cmd.env("APPDATA", self.appdata())
            .env("LOCALAPPDATA", self.localappdata())
            .env(TEST_REGISTRY, &self.registry);
        cmd
    }

    fn run_exe(&self, exe: &Path, args: &[&str]) -> (i32, String) {
        let mut child = Running(
            self.command(exe)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("the exe starts"),
        );
        let mut stdout = child.0.stdout.take().unwrap();
        let reader = std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = stdout.read_to_end(&mut text);
            String::from_utf8_lossy(&text).into_owned()
        });
        let mut status = None;
        let ended = wait_for(EXE_TIMEOUT, || {
            status = child.0.try_wait().unwrap();
            status.is_some()
        });
        assert!(ended, "{exe:?} {args:?} did not end within {EXE_TIMEOUT:?}");
        let out = reader.join().unwrap();
        (status.unwrap().code().unwrap_or(-1), out)
    }

    fn run(&self, args: &[&str]) -> (i32, String) {
        self.run_exe(Path::new(EXE), args)
    }

    fn settings(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.settings_path()).unwrap()).unwrap()
    }

    fn reg_value(&self, key: &str, name: &str) -> Option<String> {
        CURRENT_USER
            .open(format!(r"{}\{key}", self.registry))
            .and_then(|k| k.get_string(name))
            .ok()
    }

    fn set_user_choice(&self, scheme: &str, progid: &str) {
        let key = format!(
            r"{}\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{scheme}\UserChoice",
            self.registry
        );
        CURRENT_USER
            .create(key)
            .unwrap()
            .set_string("ProgId", progid)
            .unwrap();
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
        let _ = CURRENT_USER.remove_tree(&self.registry);
    }
}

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

fn wait_for(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    done()
}

#[test]
fn settings_window_is_single() {
    if std::env::var_os("CI").is_none() {
        eprintln!("skipped: runs only where CI is set (it opens and closes the settings window)");
        return;
    }
    let s = Sandbox::new("window");
    // 子は標準の入出力を持たない (落ちたときに残った子が、step の出力を開いたままにしないように)。落とすと止める
    let quiet = |args: &[&str]| {
        Running(
            s.command(Path::new(EXE))
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    };
    let mut first = quiet(&[]);
    assert!(
        wait_for(Duration::from_secs(15), || find_window().is_some()),
        "the settings window did not open"
    );
    let mut second = quiet(&["--settings"]);
    let mut second_status = None;
    assert!(
        wait_for(Duration::from_secs(15), || {
            second_status = second.0.try_wait().unwrap();
            second_status.is_some()
        }),
        "the second process did not end"
    );
    assert_eq!(second_status.unwrap().code(), Some(0));
    assert_eq!(count_windows(), 1);
    let hwnd = find_window().unwrap();
    // SAFETY: 設定の窓に閉じる知らせを置くだけ。
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    let mut first_status = None;
    assert!(
        wait_for(Duration::from_secs(15), || {
            first_status = first.0.try_wait().unwrap();
            first_status.is_some()
        }),
        "the settings window did not close"
    );
    assert_eq!(first_status.unwrap().code(), Some(0));
}
