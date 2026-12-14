//! 置く (`install`) と外す (`uninstall`)。書くのは HKCU と自分のフォルダだけ。

use std::path::{Path, PathBuf};

use windows::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

use super::inventory::{DIR_NAME, env_dir, state_dir};
use super::reg;
use crate::browser::same_path;
use crate::register::{CLASS_KEY, CLIENT_KEY, REGISTERED_APPS_KEY, registration, settings_uri};

const EXE_NAME: &str = "link-picker.exe";

/// 置き場所 (`%LOCALAPPDATA%\Programs\link-picker`)。
fn install_dir() -> Result<PathBuf, String> {
    Ok(env_dir("LOCALAPPDATA")?.join("Programs").join(DIR_NAME))
}

fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("この exe の場所が分かりません: {e}"))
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
pub fn install() -> Result<String, String> {
    let dir = install_dir()?;
    let target = dir.join(EXE_NAME);
    let current = current_exe()?;
    let mut log = Vec::new();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{} を作れません: {e}", dir.display()))?;
    if is_same_file(&current, &target) {
        log.push(format!(
            "この exe が置き場所にあるので写さない: {}",
            target.display()
        ));
    } else {
        std::fs::copy(&current, &target).map_err(|e| {
            format!(
                "{} に写せません: {e}\n選ぶ窓が開いていれば閉じてから打ち直す",
                target.display()
            )
        })?;
        log.push(format!("写した: {}", target.display()));
    }
    let exe = target.to_string_lossy().into_owned();
    reg::write_values(&registration(&exe)?)?;
    notify_assoc_changed();
    log.push(format!(
        r"登録した: HKCU\{CLIENT_KEY}・HKCU\{CLASS_KEY}・HKCU\{REGISTERED_APPS_KEY} の LinkPicker"
    ));
    if open_settings() {
        log.push(
            "既定のアプリの設定を開いた。Link Picker を選び、http と https の既定にする (既定にするのはユーザー)"
                .to_string(),
        );
    } else {
        log.push(format!(
            "既定のアプリの設定を開けなかった。設定 → アプリ → 既定のアプリ で Link Picker を選ぶ ({})",
            settings_uri()
        ));
    }
    Ok(log.join("\n"))
}

/// 登録を消し、控えと置いた exe を消す。
pub fn uninstall() -> Result<String, String> {
    let mut log = reg::remove_registration();
    notify_assoc_changed();

    if let Some(state) = state_dir() {
        if state.exists() {
            match std::fs::remove_dir_all(&state) {
                Ok(()) => log.push(format!("消した: {}", state.display())),
                Err(e) => log.push(format!("消せない: {} ({e})", state.display())),
            }
        } else {
            log.push(format!("無い: {}", state.display()));
        }
    }

    match install_dir() {
        Ok(dir) => remove_install_dir(&dir, &mut log)?,
        Err(e) => log.push(format!("置き場所が分からないので飛ばした: {e}")),
    }
    log.push(
        "既定のブラウザ (http・https) は、設定 → アプリ → 既定のアプリ で元のブラウザに戻す"
            .to_string(),
    );
    Ok(log.join("\n"))
}

/// 置き場所を消す。動いている exe がその中なら、先に %TEMP% へ動かす。
fn remove_install_dir(dir: &Path, log: &mut Vec<String>) -> Result<(), String> {
    if !dir.exists() {
        log.push(format!("無い: {}", dir.display()));
        return Ok(());
    }
    let current = current_exe()?;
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
                "{}\n動いている exe を {} へ動かせません: {e}\n{} は手で消す",
                log.join("\n"),
                aside.display(),
                dir.display()
            )
        })?;
        log.push(format!("動いている exe を動かした: {}", aside.display()));
    }
    match std::fs::remove_dir_all(dir) {
        Ok(()) => log.push(format!("消した: {}", dir.display())),
        Err(e) => log.push(format!("消せない: {} ({e})", dir.display())),
    }
    Ok(())
}
