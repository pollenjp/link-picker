//! この PC のブラウザ・profile の読み取りと、控えの読み書き。

use std::path::PathBuf;

use super::lang::ui_lang;
use super::reg;
use super::vdesk::Vdm;
use super::wins;
use crate::browser::{Browser, collect_browsers};
use crate::listing::{WindowInfo, format_listing};
use crate::profile::parse_local_state;
use crate::register::APP_KEY;
use crate::settings::file::{self, Prefs};
use crate::state::{Choice, parse_state, state_json};
use crate::text::Lang;
use crate::text::cli as text;

/// 控えや置き場所のフォルダの名前。
pub const DIR_NAME: &str = "link-picker";

/// 環境変数のフォルダを使えないわけ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvDirError {
    /// 無い。
    Missing(String),
    /// 絶対パスでない (名前と値)。
    NotAbsolute(String, String),
}

impl EnvDirError {
    /// わけの文。
    pub fn message(&self, lang: Lang) -> String {
        match self {
            EnvDirError::Missing(name) => text::env_missing(lang, name),
            EnvDirError::NotAbsolute(name, value) => text::env_not_absolute(lang, name, value),
        }
    }
}

/// 環境変数の値のフォルダ。無い・絶対パスでなければ Err (空の値から相対パスを作って、今のフォルダの
/// 下を消したり読んだりしないように)。
pub fn env_dir(name: &str) -> Result<PathBuf, EnvDirError> {
    let value = std::env::var_os(name).ok_or_else(|| EnvDirError::Missing(name.to_string()))?;
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err(EnvDirError::NotAbsolute(
            name.to_string(),
            path.display().to_string(),
        ));
    }
    Ok(path)
}

/// 動いている exe のパス。
pub fn self_exe() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// 選べるブラウザと、その profile。
pub fn browsers() -> Vec<Browser> {
    let local = env_dir("LOCALAPPDATA").ok();
    collect_browsers(reg::registered_browsers(), APP_KEY, &self_exe(), |known| {
        let Some(local) = &local else {
            return Vec::new();
        };
        let user_data = local.join(known.user_data);
        let Ok(text) = std::fs::read_to_string(user_data.join("Local State")) else {
            return Vec::new();
        };
        let mut profiles = parse_local_state(&text).unwrap_or_default();
        profiles.retain(|p| user_data.join(&p.dir).is_dir());
        profiles
    })
}

/// `--list` の文。
pub fn listing(lang: Lang) -> String {
    let browsers = browsers();
    let desktops = reg::desktops();
    let current = reg::current_desktop();
    let vdm = Vdm::new();
    let windows: Vec<WindowInfo> = wins::browser_windows(&browsers, vdm.as_ref())
        .into_iter()
        .map(|w| w.info)
        .collect();
    format_listing(
        lang,
        env!("CARGO_PKG_VERSION"),
        &browsers,
        &desktops,
        current,
        &windows,
    )
}

/// 控えと設定のフォルダ (`%APPDATA%\link-picker`)。
pub fn state_dir() -> Option<PathBuf> {
    env_dir("APPDATA")
        .ok()
        .map(|appdata| appdata.join(DIR_NAME))
}

/// 控えのファイル (`%APPDATA%\link-picker\state.json`)。
pub fn state_path() -> Option<PathBuf> {
    state_dir().map(|dir| dir.join("state.json"))
}

/// 設定のファイル (`%APPDATA%\link-picker\settings.json`)。
pub fn settings_path() -> Result<PathBuf, EnvDirError> {
    Ok(env_dir("APPDATA")?.join(DIR_NAME).join("settings.json"))
}

/// 設定の値 (読めなければ既定)。
pub fn load_prefs() -> Prefs {
    let text = settings_path()
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok());
    file::parse(text.as_deref()).prefs
}

/// 言語 (設定の `lang`、`default` なら Windows の表示言語)。
pub fn resolve_lang(prefs: &Prefs) -> Lang {
    file::resolve_lang(prefs.lang, ui_lang())
}

/// 前に選んだもの。
pub fn load_state() -> Option<Choice> {
    let text = std::fs::read_to_string(state_path()?).ok()?;
    parse_state(&text)
}

/// 選んだものを控えに書く (書けなくても止めない)。
pub fn save_state(choice: &Choice) {
    let Some(dir) = state_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let tmp = dir.join("state.json.tmp");
    if std::fs::write(&tmp, state_json(choice)).is_ok() {
        let _ = std::fs::rename(&tmp, dir.join("state.json"));
    }
}
