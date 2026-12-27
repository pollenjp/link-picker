//! build した exe を起こす試験の共通の部品: 一時のフォルダと一時のキーに向けて起こす口と、待ち方。

// 試験の file ごとに、使う部品が違う
#![allow(dead_code)]

use std::ffi::OsString;
use std::io::Read;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use windows::Win32::Storage::FileSystem::GetLongPathNameW;
use windows::core::HSTRING;
use windows_registry::CURRENT_USER;

/// build した exe。
pub const EXE: &str = env!("CARGO_BIN_EXE_link-picker");
/// 登録の読み書きを一時のキーへ向ける口。
pub const TEST_REGISTRY: &str = "LINK_PICKER_TEST_REGISTRY";

/// exe を待つ長さの上限 (止まった exe が CI の job を止めないように)。
pub const EXE_TIMEOUT: Duration = Duration::from_secs(60);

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
pub struct Running(pub Child);

impl Drop for Running {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// 一時フォルダと一時のキー。落とすと消す。
pub struct Sandbox {
    pub dir: PathBuf,
    pub registry: String,
}

impl Sandbox {
    pub fn new(name: &str) -> Sandbox {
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

    pub fn appdata(&self) -> PathBuf {
        self.dir.join("appdata")
    }

    pub fn localappdata(&self) -> PathBuf {
        self.dir.join("localappdata")
    }

    pub fn settings_path(&self) -> PathBuf {
        self.appdata().join("link-picker").join("settings.json")
    }

    pub fn state_path(&self) -> PathBuf {
        self.appdata().join("link-picker").join("state.json")
    }

    pub fn history_path(&self) -> PathBuf {
        self.appdata().join("link-picker").join("history.json")
    }

    pub fn shortcut_path(&self) -> PathBuf {
        self.appdata()
            .join(r"Microsoft\Windows\Start Menu\Programs")
            .join("Link Picker.lnk")
    }

    pub fn command(&self, exe: &Path) -> Command {
        let mut cmd = Command::new(exe);
        cmd.env("APPDATA", self.appdata())
            .env("LOCALAPPDATA", self.localappdata())
            .env(TEST_REGISTRY, &self.registry);
        cmd
    }

    /// 標準の入出力を持たない子を起こす (落ちたときに残った子が、step の出力を開いたままにしないように)。
    pub fn spawn_quiet(&self, args: &[&str]) -> Running {
        Running(
            self.command(Path::new(EXE))
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("the exe starts"),
        )
    }

    pub fn run_exe(&self, exe: &Path, args: &[&str]) -> (i32, String) {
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

    pub fn run(&self, args: &[&str]) -> (i32, String) {
        self.run_exe(Path::new(EXE), args)
    }

    pub fn settings(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.settings_path()).unwrap()).unwrap()
    }

    pub fn reg_value(&self, key: &str, name: &str) -> Option<String> {
        CURRENT_USER
            .open(format!(r"{}\{key}", self.registry))
            .and_then(|k| k.get_string(name))
            .ok()
    }

    pub fn set_user_choice(&self, scheme: &str, progid: &str) {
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

/// `done` が true になるまで、`limit` まで待つ。
pub fn wait_for(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    done()
}

/// 終わるまで待って、終了コードを返す。
pub fn exit_code(child: &mut Running, limit: Duration) -> Option<i32> {
    let mut status = None;
    wait_for(limit, || {
        status = child.0.try_wait().unwrap();
        status.is_some()
    });
    status.and_then(|s| s.code())
}

/// 窓やマウスを使う試験を流してよいか (`CI` があるときだけ。机の上で流すと、利用者の窓とマウスを奪う)。
pub fn may_use_the_screen() -> bool {
    let ci = std::env::var_os("CI").is_some();
    if !ci {
        eprintln!("skipped: runs only where CI is set (it uses the screen and the mouse)");
    }
    ci
}
