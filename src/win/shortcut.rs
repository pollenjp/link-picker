//! スタートメニューのショートカット (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk`)。
//! exe を `--settings` で起こし、設定の窓を開く (設計 §15)。COM を初期化した thread で呼ぶ。

use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, SLGP_RAWPATH, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, Interface};

use super::inventory::{EnvDirError, env_dir};
use crate::settings::engine::ShortcutState;

/// ショートカットの名前。
pub const NAME: &str = "Link Picker.lnk";
/// 起こす引数 (設定の窓)。
pub const ARGS: &str = "--settings";
/// 説明。英語の 1 つに決める (MSI の置くショートカットとそろえる)。
pub const DESCRIPTION: &str = "Link Picker settings";

/// ショートカットの置き場所。
pub fn path() -> Result<PathBuf, EnvDirError> {
    Ok(env_dir("APPDATA")?
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join(NAME))
}

fn text(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn shell_link() -> Result<IShellLinkW, String> {
    // SAFETY: COM を初期化した thread で呼ぶ。
    unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
        .map_err(|e| format!("ShellLink: {}", e.message()))
}

/// ショートカットの対象と引数。
fn read(path: &Path) -> Result<(String, String), String> {
    let link = shell_link()?;
    // SAFETY: 呼んでいる間だけ生きている buffer と文字列を渡す。
    unsafe {
        let file: IPersistFile = link.cast().map_err(|e| e.message())?;
        file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)
            .map_err(|e| e.message())?;
        let mut target = vec![0u16; 1024];
        link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
            .map_err(|e| e.message())?;
        let mut args = vec![0u16; 1024];
        link.GetArguments(&mut args).map_err(|e| e.message())?;
        Ok((text(&target), text(&args)))
    }
}

/// 今のようす。link-picker のものは `link-picker.exe` を `--settings` で起こすもの。
pub fn look(path: &Path) -> ShortcutState {
    if !path.exists() {
        return ShortcutState::Missing;
    }
    let Ok((target, args)) = read(path) else {
        return ShortcutState::Foreign(path.display().to_string());
    };
    let file = Path::new(&target)
        .file_name()
        .map(|f| f.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if file == "link-picker.exe" && args.trim() == ARGS {
        ShortcutState::Ours { exe: target }
    } else {
        ShortcutState::Foreign(format!("{target} {args}").trim().to_string())
    }
}

/// `exe` を `--settings` で起こすショートカットを置く (表示はふつう: GUI の exe を最小化で起こすと、設定の窓が
/// 最小化で開く)。
pub fn place(path: &Path, exe: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let link = shell_link()?;
    let exe_path = Path::new(exe);
    // SAFETY: 呼んでいる間だけ生きている文字列を渡す。
    unsafe {
        link.SetPath(&HSTRING::from(exe)).map_err(|e| e.message())?;
        link.SetArguments(&HSTRING::from(ARGS))
            .map_err(|e| e.message())?;
        if let Some(dir) = exe_path.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))
                .map_err(|e| e.message())?;
        }
        link.SetDescription(&HSTRING::from(DESCRIPTION))
            .map_err(|e| e.message())?;
        link.SetShowCmd(SW_SHOWNORMAL).map_err(|e| e.message())?;
        let file: IPersistFile = link.cast().map_err(|e| e.message())?;
        file.Save(&HSTRING::from(path.as_os_str()), true)
            .map_err(|e| format!("{}: {}", path.display(), e.message()))
    }
}

/// ショートカットを消す。
pub fn remove(path: &Path) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))
}
