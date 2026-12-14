//! 置く (`install`) と外す (`uninstall`)。書くのは HKCU と自分のフォルダだけ。

use std::path::{Path, PathBuf};

use windows::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

use super::inventory::{DIR_NAME, env_dir, state_dir};
use super::reg;
use crate::browser::same_path;
use crate::register::{
    APP_KEY, CLASS_KEY, CLIENT_KEY, REGISTERED_APPS_KEY, registration, settings_uri,
};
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

fn current_exe(lang: Lang) -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| text::no_exe_path(lang, &e.to_string()))
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => same_path(&a.to_string_lossy(), &b.to_string_lossy()),
        _ => false,
    }
}

fn notify_assoc_changed() {
    // SAFETY: 関連付けが変わったことを shell に知らせるだけ。
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
}

/// 既定のアプリの設定画面で自分のページを開く。開けたら true。
fn open_settings() -> bool {
    let uri = HSTRING::from(settings_uri());
    // SAFETY: 文字列は呼んでいる間だけ生きていればよい。
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &uri,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    result.0 as isize > 32
}

/// exe を置き場所に写し、HKCU に登録して、既定のアプリの設定を開く。
pub fn install(lang: Lang) -> Result<String, String> {
    let dir = install_dir(lang)?;
    let target = dir.join(EXE_NAME);
    let current = current_exe(lang)?;
    let mut log = Vec::new();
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
    let exe = target.to_string_lossy().into_owned();
    let values = registration(&exe).map_err(|e| text::exe_not_quotable(lang, &e))?;
    reg::write_values(&values, lang)?;
    notify_assoc_changed();
    log.push(text::registered(
        lang,
        CLIENT_KEY,
        CLASS_KEY,
        REGISTERED_APPS_KEY,
        APP_KEY,
    ));
    if open_settings() {
        log.push(text::opened_default_apps(lang).to_string());
    } else {
        log.push(text::could_not_open_default_apps(lang, &settings_uri()));
    }
    Ok(log.join("\n"))
}

/// 登録を消し、控えと置いた exe を消す。
pub fn uninstall(lang: Lang) -> Result<String, String> {
    let mut log = reg::remove_registration(lang);
    notify_assoc_changed();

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
