//! `link-picker --settings …` (設計 `docs/superpowers/specs/2026-12-14-settings-design.md`)。芯の決めごとの
//! [`System`] を Windows で作り ([`WinSystem`])、コマンドをその上で動かす。後ろが無ければ設定の窓 ([`window`]) を開く。

pub mod window;

use std::cell::Cell;
use std::path::Path;
use std::process::{Command as ProcessCommand, Stdio};
use std::time::Duration;

use super::inventory::{self, settings_path, state_path};
use super::vdesk::Com;
use super::{console, history_store, mutex, reg, shell, shortcut, tray};
use crate::browser::Browser;
use crate::cli::HISTORY;
use crate::register::{CLIENT_KEY, RUN_KEY, RUN_VALUE, registration, settings_uri, tray_reg_state};
use crate::settings::cli::{self, Command};
use crate::settings::engine::{Ctx, ShortcutNow, System, TrayRunNow};
use crate::state::Choice;
use crate::text::Lang;
use crate::text::cli as cli_text;
use crate::text::settings as text;

/// settings.json の書き手の mutex (設計 §5)。
const SETTINGS_LOCK: &str = r"Local\link-picker-settings";

/// link-picker の版。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `link-picker --settings <args>`。終了コードを返す。
pub fn run(args: &[String], lang: Lang) -> i32 {
    let cmd = match cli::parse(args) {
        Ok(cmd) => cmd,
        Err(usage) => {
            console::emit(
                &format!(
                    "{}\n{}",
                    text::usage_error(lang, &usage),
                    text::see_help(lang)
                ),
                true,
            );
            return 2;
        }
    };
    if cmd == Command::Window {
        return window::run(lang);
    }
    let _com = Com::init();
    let sys = WinSystem::new(lang);
    let ctx = Ctx {
        sys: &sys,
        version: VERSION,
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = cli::run(cmd, &ctx, lang, &mut out, &mut err);
    let mut text = String::from_utf8_lossy(&out).into_owned();
    text.push_str(&String::from_utf8_lossy(&err));
    let text = text.trim_end();
    if !text.is_empty() {
        console::emit(text, code != 0);
    }
    code
}

/// Windows の `System`。
pub struct WinSystem {
    lang: Cell<Lang>,
}

impl WinSystem {
    /// 作る (誤りの文は `lang` で出す)。
    pub fn new(lang: Lang) -> WinSystem {
        WinSystem {
            lang: Cell::new(lang),
        }
    }

    /// 言語を替える (設定の窓で言語を変えたとき)。
    pub fn set_lang(&self, lang: Lang) {
        self.lang.set(lang);
    }

    fn lang(&self) -> Lang {
        self.lang.get()
    }

    fn shortcut_path(&self) -> Result<std::path::PathBuf, String> {
        shortcut::path().map_err(|e| e.message(self.lang()))
    }
}

fn display(path: &Path) -> String {
    path.display().to_string()
}

impl System for WinSystem {
    fn settings_where(&self) -> String {
        settings_path()
            .map(|p| display(&p))
            .unwrap_or_else(|e| e.message(self.lang()))
    }

    fn read_settings(&self) -> Result<Option<String>, String> {
        let path = settings_path().map_err(|e| e.message(self.lang()))?;
        match inventory::read_settings_text(&path) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    fn write_settings(&self, text: &str) -> Result<(), String> {
        let path = settings_path().map_err(|e| e.message(self.lang()))?;
        let dir = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        // mutex を待ちきれずに 2 つの書き手が並んでも、一時ファイルを分け合わない
        let tmp = dir.join(format!("settings.json.{}.tmp", std::process::id()));
        std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn with_settings_lock(&self, f: &mut dyn FnMut()) {
        mutex::with_lock(SETTINGS_LOCK, Duration::from_secs(5), f);
    }

    fn exe(&self) -> String {
        inventory::self_exe()
    }

    fn reg_where(&self) -> String {
        match reg::hkcu_path(CLIENT_KEY) {
            Ok(path) => format!(r"HKCU\{path}"),
            Err(e) => e,
        }
    }

    fn read_reg(&self, key: &str, name: &str) -> Option<String> {
        reg::read_value(key, name)
    }

    fn register(&self, exe: &str) -> Result<(), String> {
        let values = registration(exe).map_err(|e| cli_text::exe_not_quotable(self.lang(), &e))?;
        let result = reg::write_values(&values, self.lang());
        shell::notify_assoc_changed();
        result
    }

    fn unregister(&self) -> Result<(), String> {
        let failed: Vec<String> = reg::unregister(self.lang())
            .into_iter()
            .filter_map(|(what, removed)| match removed {
                reg::Removal::Failed(e) => Some(cli_text::cannot_remove(self.lang(), &what, &e)),
                _ => None,
            })
            .collect();
        shell::notify_assoc_changed();
        if failed.is_empty() {
            Ok(())
        } else {
            Err(failed.join("; "))
        }
    }

    fn default_progid(&self, scheme: &str) -> Result<Option<String>, String> {
        reg::default_progid(scheme)
    }

    fn shortcut(&self) -> Result<ShortcutNow, String> {
        let path = self.shortcut_path()?;
        Ok(ShortcutNow {
            state: shortcut::look(&path, &self.exe()),
            path: display(&path),
        })
    }

    fn place_shortcut(&self, exe: &str) -> Result<(), String> {
        shortcut::place(&self.shortcut_path()?, exe)
    }

    fn remove_shortcut(&self) -> Result<(), String> {
        shortcut::remove(&self.shortcut_path()?)
    }

    fn browsers(&self) -> Vec<Browser> {
        inventory::browsers()
    }

    fn last_choice(&self) -> Option<Choice> {
        inventory::load_state()
    }

    fn state_where(&self) -> String {
        state_path().map(|p| display(&p)).unwrap_or_default()
    }

    fn forget_last(&self) -> Result<bool, String> {
        let Some(path) = state_path() else {
            return Ok(false);
        };
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    fn open_default_apps(&self) -> Result<(), String> {
        shell::open(&settings_uri())
    }

    fn open_folder(&self) -> Result<(), String> {
        let exe = self.exe();
        let dir = Path::new(&exe)
            .parent()
            .ok_or_else(|| cli_text::no_exe_path(self.lang(), &exe))?;
        shell::open(&display(dir))
    }

    fn tray_run(&self) -> Result<TrayRunNow, String> {
        let where_ = format!(r"HKCU\{}\{RUN_VALUE}", reg::hkcu_path(RUN_KEY)?);
        let value = reg::read_run_value()?;
        Ok(TrayRunNow {
            state: tray_reg_state(&self.exe(), value.as_deref()),
            where_,
        })
    }

    fn set_tray_on(&self, exe: &str) -> Result<(), String> {
        reg::write_run_value(exe, self.lang())?;
        // 試験時は実トレイプロセスを起こさない
        if std::env::var_os(reg::TEST_REGISTRY).is_none() && !tray::is_running() {
            tray::spawn_tray(exe)?;
        }
        Ok(())
    }

    fn set_tray_off(&self) -> Result<(), String> {
        let current = reg::read_run_value()?;
        if !matches!(
            tray_reg_state(&self.exe(), current.as_deref()),
            crate::register::TrayRegState::Foreign(_)
        ) && let reg::Removal::Failed(e) = reg::remove_run_value()
        {
            return Err(e);
        }
        if std::env::var_os(reg::TEST_REGISTRY).is_none() {
            let _ = tray::quit_running();
        }
        Ok(())
    }

    fn notify_tray_reload(&self) {
        if std::env::var_os(reg::TEST_REGISTRY).is_none() {
            tray::notify_reload();
        }
    }

    fn history_count(&self) -> usize {
        history_store::count_entries()
    }

    fn history_where(&self) -> String {
        history_store::history_path()
            .map(|p| display(&p))
            .unwrap_or_else(|e| e.message(self.lang()))
    }

    fn open_history(&self) -> Result<(), String> {
        let exe = self.exe();
        ProcessCommand::new(&exe)
            .arg(HISTORY)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("{exe}: {e}"))
    }

    fn clear_history(&self) -> Result<bool, String> {
        history_store::clear_history()
    }

    fn ui_lang(&self) -> Lang {
        super::lang::ui_lang()
    }
}
