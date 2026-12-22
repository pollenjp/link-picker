//! 置く (`install`) と外す (`uninstall`)。書くのは HKCU と自分のフォルダ、スタートメニューのショートカットだけ。

use std::path::{Path, PathBuf};

use windows::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};
use windows::core::HSTRING;

use super::inventory::{DIR_NAME, env_dir, long_path, self_exe, state_dir};
use super::shell::notify_assoc_changed;
use super::vdesk::Com;
use super::{reg, shell, shortcut, tray};
use crate::browser::same_path;
use crate::register::{
    APP_KEY, CLASS_KEY, CLIENT_KEY, MSI_INSTALL_DIR, MSI_KEY, REGISTERED_APPS_KEY, RUN_KEY,
    RUN_VALUE, TrayRegState, registration, settings_uri, tray_reg_state,
};
use crate::settings::engine::ShortcutState;
use crate::text::Lang;
use crate::text::cli as text;

const EXE_NAME: &str = "link-picker.exe";

/// 置き場所 (`%LOCALAPPDATA%\Programs\link-picker`)。
fn install_dir(lang: Lang) -> Result<PathBuf, String> {
    Ok(env_dir("LOCALAPPDATA")
        .map_err(|e| e.message(lang))?
        .join("Programs")
        .join(DIR_NAME))
}

/// MSI で入れていれば、その置き場所 (印の値 `InstallDir`。試験の口があれば、その下で読む)。
///
/// MSI で入れたものは MSI が上げ・変え・外す (設計 2026-12-15 §8)。`install` と `uninstall` は、そのフォルダと登録に
/// 触れずに断る。
fn msi_install_dir() -> Option<String> {
    reg::read_value(MSI_KEY, MSI_INSTALL_DIR)
        .map(|dir| dir.trim().trim_end_matches('\\').to_string())
        .filter(|dir| !dir.is_empty())
}

fn current_exe(lang: Lang) -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| text::no_exe_path(lang, &e.to_string()))
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => same_path(&a.to_string_lossy(), &b.to_string_lossy()),
        _ => false,
    }
}

/// スタートメニューに、`exe` を `--settings` で起こすショートカットを置く。link-picker のものでない同じ名前の
/// ショートカットがあれば置かない。
fn place_shortcut(exe: &str, log: &mut Vec<String>, lang: Lang) {
    let path = match shortcut::path() {
        Ok(path) => path,
        Err(e) => {
            log.push(text::shortcut_skipped(lang, &e.message(lang)));
            return;
        }
    };
    let what = path.display().to_string();
    if let ShortcutState::Foreign(target) = shortcut::look(&path, exe) {
        log.push(text::shortcut_foreign(lang, &what, &target));
        return;
    }
    match shortcut::place(&path, exe) {
        Ok(()) => log.push(text::shortcut_placed(lang, &what)),
        Err(e) => log.push(text::shortcut_not_placed(lang, &what, &e)),
    }
}

/// link-picker のスタートメニューのショートカットを消す (link-picker のものでなければ残す)。
fn remove_shortcut(log: &mut Vec<String>, lang: Lang) {
    let Ok(path) = shortcut::path() else {
        return;
    };
    let what = path.display().to_string();
    match shortcut::look(&path, &self_exe()) {
        ShortcutState::Missing => log.push(text::not_there(lang, &what)),
        ShortcutState::Foreign(target) => log.push(text::shortcut_foreign(lang, &what, &target)),
        ShortcutState::Ours { .. } => match shortcut::remove(&path) {
            Ok(()) => log.push(text::removed(lang, &what)),
            Err(e) => log.push(text::cannot_remove(lang, &what, &e)),
        },
    }
}

/// exe を置き場所に写し、HKCU に登録し、スタートメニューにショートカットを置いて、既定のアプリの設定を開く。
/// MSI で入れていれば、何もせずに断る。
pub fn install(lang: Lang) -> Result<String, String> {
    if let Some(dir) = msi_install_dir() {
        return Err(text::install_left_to_msi(lang, &dir));
    }
    let _com = Com::init();
    let dir = install_dir(lang)?;
    let target = dir.join(EXE_NAME);
    let current = current_exe(lang)?;
    let mut log = Vec::new();
    let in_test = std::env::var_os(reg::TEST_REGISTRY).is_some();
    // コピー前に動いている常駐トレイを止める (exe のファイルロックを避ける)
    let tray_was_running = if !in_test && tray::quit_running() {
        log.push(text::tray_stopped(lang).to_string());
        true
    } else {
        false
    };
    let tray_run_before = reg::read_run_value()
        .ok()
        .flatten()
        .map(|v| tray_reg_state(&self_exe(), Some(&v)));
    let tray_was_enabled = matches!(
        tray_run_before,
        Some(TrayRegState::Ok | TrayRegState::OtherExe(_))
    );
    std::fs::create_dir_all(&dir)
        .map_err(|e| text::cannot_make_dir(lang, &dir.display().to_string(), &e.to_string()))?;
    let target_text = target.display().to_string();
    if is_same_file(&current, &target) {
        log.push(text::not_copied_same(lang, &target_text));
    } else {
        std::fs::copy(&current, &target)
            .map_err(|e| text::cannot_copy(lang, &target_text, &e.to_string()))?;
        log.push(text::copied(lang, &target_text));
    }
    // 長い名前で登録する (短い名前のパスから起こしても、同じ exe と分かるように)
    let exe = long_path(&target).to_string_lossy().into_owned();
    let values = registration(&exe).map_err(|e| text::exe_not_quotable(lang, &e))?;
    reg::write_values(&values, lang)?;
    notify_assoc_changed();
    let path = |key: &str| reg::hkcu_path(key).unwrap_or_else(|_| key.to_string());
    log.push(text::registered(
        lang,
        &path(CLIENT_KEY),
        &path(CLASS_KEY),
        &path(REGISTERED_APPS_KEY),
        APP_KEY,
    ));
    place_shortcut(&exe, &mut log, lang);
    if tray_was_enabled {
        let _ = reg::write_run_value(&exe, lang);
    }
    if !in_test && (tray_was_running || tray_was_enabled) {
        match tray::spawn_tray(&exe) {
            Ok(()) => log.push(text::tray_restarted(lang).to_string()),
            Err(e) => log.push(text::tray_not_restarted(lang, &e)),
        }
    }
    if in_test {
        // 試験の口があるときは、設定の画面を開かない (設計 §13)
        log.push(text::test_not_opened(lang).to_string());
    } else if shell::open(&settings_uri()).is_ok() {
        log.push(text::opened_default_apps(lang).to_string());
    } else {
        log.push(text::could_not_open_default_apps(lang, &settings_uri()));
    }
    Ok(log.join("\n"))
}

/// 登録を消し、スタートメニューのショートカット・控えと設定・置いた exe を消す。MSI で入れていれば、何もせずに断る。
pub fn uninstall(lang: Lang) -> Result<String, String> {
    if let Some(dir) = msi_install_dir() {
        return Err(text::uninstall_left_to_msi(lang, &dir));
    }
    let _com = Com::init();
    let mut log = Vec::new();
    let in_test = std::env::var_os(reg::TEST_REGISTRY).is_some();
    if !in_test && tray::quit_running() {
        log.push(text::tray_stopped(lang).to_string());
    }
    log.extend(reg::remove_registration(lang));
    notify_assoc_changed();
    // HKCU\...\Run\LinkPicker が link-picker のものなら消す (他アプリの値なら残す)
    let run_path = reg::hkcu_path(RUN_KEY).unwrap_or_else(|_| RUN_KEY.to_string());
    let run_what = text::reg_value(lang, &run_path, RUN_VALUE);
    match reg::read_run_value()
        .ok()
        .flatten()
        .map(|v| tray_reg_state(&self_exe(), Some(&v)))
    {
        Some(TrayRegState::Foreign(target)) => log.push(text::run_foreign(lang, &target)),
        Some(TrayRegState::Ok | TrayRegState::OtherExe(_)) => match reg::remove_run_value() {
            reg::Removal::Done => log.push(text::removed(lang, &run_what)),
            reg::Removal::NotThere => log.push(text::not_there(lang, &run_what)),
            reg::Removal::Failed(e) => log.push(text::cannot_remove(lang, &run_what, &e)),
        },
        _ => {}
    }
    remove_shortcut(&mut log, lang);

    if let Some(state) = state_dir() {
        let what = state.display().to_string();
        if state.exists() {
            match std::fs::remove_dir_all(&state) {
                Ok(()) => log.push(text::removed(lang, &what)),
                Err(e) => log.push(text::cannot_remove(lang, &what, &e.to_string())),
            }
        } else {
            log.push(text::not_there(lang, &what));
        }
    }

    match install_dir(lang) {
        Ok(dir) => remove_install_dir(&dir, &mut log, lang)?,
        Err(e) => log.push(text::skipped_install_dir(lang, &e)),
    }
    log.push(text::choose_default_again(lang).to_string());
    Ok(log.join("\n"))
}

/// 置き場所を消す。動いている exe がその中なら、先に %TEMP% へ動かす。
fn remove_install_dir(dir: &Path, log: &mut Vec<String>, lang: Lang) -> Result<(), String> {
    let what = dir.display().to_string();
    if !dir.exists() {
        log.push(text::not_there(lang, &what));
        return Ok(());
    }
    let current = current_exe(lang)?;
    let running_inside = match (std::fs::canonicalize(&current), std::fs::canonicalize(dir)) {
        (Ok(exe), Ok(dir)) => exe.starts_with(dir),
        _ => false,
    };
    if running_inside {
        // 動いている exe は消せないが、同じドライブの中なら改名はできるので、先に %TEMP% へ動かす。
        let aside = std::env::temp_dir().join(format!(
            "link-picker-uninstalled-{}.exe",
            std::process::id()
        ));
        // SAFETY: 文字列は呼んでいる間だけ生きていればよい。
        unsafe {
            MoveFileExW(
                &HSTRING::from(current.as_path()),
                &HSTRING::from(aside.as_path()),
                MOVEFILE_REPLACE_EXISTING,
            )
        }
        .map_err(|e| {
            format!(
                "{}\n{}",
                log.join("\n"),
                text::cannot_move_running(
                    lang,
                    &aside.display().to_string(),
                    &e.to_string(),
                    &what
                )
            )
        })?;
        log.push(text::moved_running(lang, &aside.display().to_string()));
    }
    match std::fs::remove_dir_all(dir) {
        Ok(()) => log.push(text::removed(lang, &what)),
        Err(e) => log.push(text::cannot_remove(lang, &what, &e.to_string())),
    }
    Ok(())
}
