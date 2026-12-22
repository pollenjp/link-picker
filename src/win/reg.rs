//! レジストリの読み書き。

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_NO_ASSOCIATION};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    AL_EFFECTIVE, AT_URLPROTOCOL, ApplicationAssociationRegistration,
    IApplicationAssociationRegistration,
};
use windows::core::{Error, HRESULT, HSTRING};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::wide::expand_env;
use crate::browser::RegisteredBrowser;
use crate::desktop::{Desktop, Guid, desktops_from, parse_desktop_ids};
use crate::register::{
    APP_KEY, CLASS_KEY, CLIENT_KEY, REGISTERED_APPS_KEY, RUN_KEY, RUN_VALUE, RegValue, tray_command,
};
use crate::text::Lang;
use crate::text::cli as text;

const START_MENU_INTERNET: &str = r"SOFTWARE\Clients\StartMenuInternet";
const VIRTUAL_DESKTOPS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

fn read_clients(root: &Key, wow64_32: bool, out: &mut Vec<RegisteredBrowser>) {
    let mut options = root.options();
    options.read();
    if wow64_32 {
        options.wow64_32();
    }
    let Ok(clients) = options.open(START_MENU_INTERNET) else {
        return;
    };
    let Ok(names) = clients.keys() else {
        return;
    };
    for key in names {
        let Ok(client) = clients.open(&key) else {
            continue;
        };
        let name = client.get_string("").ok();
        let command = client
            .open(r"shell\open\command")
            .and_then(|c| c.get_string(""))
            .map(|c| expand_env(&c))
            .unwrap_or_default();
        out.push(RegisteredBrowser { key, name, command });
    }
}

/// StartMenuInternet に載ったブラウザ (HKCU・HKLM・HKLM の 32 bit の view の順)。
pub fn registered_browsers() -> Vec<RegisteredBrowser> {
    let mut out = Vec::new();
    read_clients(CURRENT_USER, false, &mut out);
    read_clients(LOCAL_MACHINE, false, &mut out);
    read_clients(LOCAL_MACHINE, true, &mut out);
    out
}

/// desktop の並び (Task View の順)。
pub fn desktops() -> Vec<Desktop> {
    let Ok(key) = CURRENT_USER.open(VIRTUAL_DESKTOPS) else {
        return Vec::new();
    };
    let ids = key
        .get_bytes("VirtualDesktopIDs")
        .map(|bytes| parse_desktop_ids(&bytes))
        .unwrap_or_default();
    desktops_from(&ids, |id| {
        key.open(format!(r"Desktops\{id}"))
            .and_then(|k| k.get_string("Name"))
            .ok()
    })
}

/// 今の desktop (レジストリの `CurrentVirtualDesktop`)。
pub fn current_desktop() -> Option<Guid> {
    let key = CURRENT_USER.open(VIRTUAL_DESKTOPS).ok()?;
    let bytes = key.get_bytes("CurrentVirtualDesktop").ok()?;
    let id: [u8; 16] = bytes.get(..16)?.try_into().ok()?;
    Some(Guid::from_bytes_le(id)).filter(|g| !g.is_nil())
}

/// 試験の口: あれば、登録のキーの読み書きと既定のブラウザの読みを `HKCU\<この値>` の下でする (設計 §13)。
pub const TEST_REGISTRY: &str = "LINK_PICKER_TEST_REGISTRY";

/// 試験の口のキー (前後の `\` を除く)。口が無ければ None。
///
/// 口があるのに使えない (空・空白と `\` だけ・Unicode でない) ときは誤りにする。本物のレジストリへ戻らない。
pub fn test_root() -> Result<Option<String>, String> {
    let Some(raw) = std::env::var_os(TEST_REGISTRY) else {
        return Ok(None);
    };
    raw.to_str()
        .map(|v| v.trim().trim_matches('\\').to_string())
        .filter(|root| !root.is_empty())
        .map(Some)
        .ok_or_else(|| {
            format!("{TEST_REGISTRY} is set, but it is not the name of a key under HKCU: the real registry is left alone")
        })
}

/// 登録のキーの HKCU からのパス (試験の口があれば、その下)。口が使えなければ誤り。
pub fn hkcu_path(key: &str) -> Result<String, String> {
    Ok(match test_root()? {
        Some(root) => format!(r"{root}\{key}"),
        None => key.to_string(),
    })
}

/// HKCU に値を書く。
pub fn write_values(values: &[RegValue], lang: Lang) -> Result<(), String> {
    for v in values {
        let path = hkcu_path(&v.key)?;
        let key = CURRENT_USER
            .create(&path)
            .map_err(|e| text::reg_cannot_create(lang, &path, &e.to_string()))?;
        key.set_string(&v.name, &v.data)
            .map_err(|e| text::reg_cannot_write(lang, &path, &v.name, &e.to_string()))?;
    }
    Ok(())
}

/// 登録の値を読む (試験の口があれば、その下)。無い・口が使えなければ None。
pub fn read_value(key: &str, name: &str) -> Option<String> {
    CURRENT_USER
        .open(hkcu_path(key).ok()?)
        .and_then(|k| k.get_string(name))
        .ok()
}

/// `scheme` (`http`・`https`) の今の既定の ProgID。
///
/// シェルの問い合わせ (`IApplicationAssociationRegistration::QueryCurrentDefault`) で読む (COM を初期化した thread で
/// 呼ぶ)。試験の口があれば、その下の `UserChoice` の `ProgId` を読む。
pub fn default_progid(scheme: &str) -> Result<Option<String>, String> {
    if let Some(root) = test_root()? {
        let key = format!(
            r"{root}\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{scheme}\UserChoice"
        );
        return Ok(CURRENT_USER
            .open(&key)
            .and_then(|k| k.get_string("ProgId"))
            .ok());
    }
    // SAFETY: COM を初期化した thread で呼ぶ。返った文字列は CoTaskMemFree で放す。
    unsafe {
        let assoc: IApplicationAssociationRegistration = CoCreateInstance(
            &ApplicationAssociationRegistration,
            None,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|e| e.message())?;
        match assoc.QueryCurrentDefault(&HSTRING::from(scheme), AT_URLPROTOCOL, AL_EFFECTIVE) {
            Ok(progid) => {
                let text = progid.to_string().ok();
                CoTaskMemFree(Some(progid.0 as *const core::ffi::c_void));
                Ok(text.filter(|t| !t.is_empty()))
            }
            Err(e) if e.code() == HRESULT::from(ERROR_NO_ASSOCIATION) => Ok(None),
            Err(e) => Err(e.message()),
        }
    }
}

fn is_not_found(e: &Error) -> bool {
    e.code() == HRESULT::from(ERROR_FILE_NOT_FOUND)
}

/// 消した結果。
pub enum Removal {
    /// 消した。
    Done,
    /// 無かった。
    NotThere,
    /// 消せなかった (わけ)。
    Failed(String),
}

/// 登録を消す。キーと値ごとに、見せる名前と結果を返す。
pub fn unregister(lang: Lang) -> Vec<(String, Removal)> {
    if let Err(e) = test_root() {
        return vec![(TEST_REGISTRY.to_string(), Removal::Failed(e))];
    }
    let mut out = Vec::new();
    let result = |r: windows::core::Result<()>| match r {
        Ok(()) => Removal::Done,
        Err(e) if is_not_found(&e) => Removal::NotThere,
        Err(e) => Removal::Failed(e.to_string()),
    };
    for key in [CLIENT_KEY, CLASS_KEY] {
        let path = hkcu_path(key).unwrap_or_default();
        out.push((
            format!(r"HKCU\{path}"),
            result(CURRENT_USER.remove_tree(&path)),
        ));
    }
    let apps = hkcu_path(REGISTERED_APPS_KEY).unwrap_or_default();
    let removed = CURRENT_USER
        .options()
        .read()
        .write()
        .open(&apps)
        .and_then(|k| k.remove_value(APP_KEY));
    out.push((text::reg_value(lang, &apps, APP_KEY), result(removed)));
    out
}

/// 登録を消す。消したもの・無かったもの・消せなかったものを 1 行ずつ返す。
pub fn remove_registration(lang: Lang) -> Vec<String> {
    unregister(lang)
        .into_iter()
        .map(|(what, removed)| match removed {
            Removal::Done => text::removed(lang, &what),
            Removal::NotThere => text::not_there(lang, &what),
            Removal::Failed(e) => text::cannot_remove(lang, &what, &e),
        })
        .collect()
}

/// `HKCU\...\Run` の `LinkPicker` の値を読む (試験の口があれば、その下)。口が使えなければ Err。
pub fn read_run_value() -> Result<Option<String>, String> {
    let path = hkcu_path(RUN_KEY)?;
    Ok(CURRENT_USER
        .open(&path)
        .and_then(|k| k.get_string(RUN_VALUE))
        .ok())
}

/// `HKCU\...\Run` の `LinkPicker` に `"<exe>" --tray` を書く (試験の口があれば、その下)。
pub fn write_run_value(exe: &str, lang: Lang) -> Result<(), String> {
    let cmd = tray_command(exe).map_err(|e| text::exe_not_quotable(lang, &e))?;
    let path = hkcu_path(RUN_KEY)?;
    let key = CURRENT_USER
        .create(&path)
        .map_err(|e| text::reg_cannot_create(lang, &path, &e.to_string()))?;
    key.set_string(RUN_VALUE, &cmd)
        .map_err(|e| text::reg_cannot_write(lang, &path, RUN_VALUE, &e.to_string()))
}

/// `HKCU\...\Run` の `LinkPicker` の値を消す (試験の口があれば、その下)。
pub fn remove_run_value() -> Removal {
    let path = match hkcu_path(RUN_KEY) {
        Ok(p) => p,
        Err(e) => return Removal::Failed(e),
    };
    let removed = CURRENT_USER
        .options()
        .read()
        .write()
        .open(&path)
        .and_then(|k| k.remove_value(RUN_VALUE));
    match removed {
        Ok(()) => Removal::Done,
        Err(e) if is_not_found(&e) => Removal::NotThere,
        Err(e) => Removal::Failed(e.to_string()),
    }
}
