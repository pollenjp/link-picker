//! レジストリの読み書き。

use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::core::{Error, HRESULT};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::wide::expand_env;
use crate::browser::RegisteredBrowser;
use crate::desktop::{Desktop, Guid, desktops_from, parse_desktop_ids};
use crate::register::{APP_KEY, CLASS_KEY, CLIENT_KEY, REGISTERED_APPS_KEY, RegValue};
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

/// HKCU に値を書く。
pub fn write_values(values: &[RegValue], lang: Lang) -> Result<(), String> {
    for v in values {
        let key = CURRENT_USER
            .create(&v.key)
            .map_err(|e| text::reg_cannot_create(lang, &v.key, &e.to_string()))?;
        key.set_string(&v.name, &v.data)
            .map_err(|e| text::reg_cannot_write(lang, &v.key, &v.name, &e.to_string()))?;
    }
    Ok(())
}

fn is_not_found(e: &Error) -> bool {
    e.code() == HRESULT::from(ERROR_FILE_NOT_FOUND)
}

/// 登録を消す。消したもの・無かったもの・消せなかったものを 1 行ずつ返す。
pub fn remove_registration(lang: Lang) -> Vec<String> {
    let mut log = Vec::new();
    for key in [CLIENT_KEY, CLASS_KEY] {
        let what = format!(r"HKCU\{key}");
        match CURRENT_USER.remove_tree(key) {
            Ok(()) => log.push(text::removed(lang, &what)),
            Err(e) if is_not_found(&e) => log.push(text::not_there(lang, &what)),
            Err(e) => log.push(text::cannot_remove(lang, &what, &e.to_string())),
        }
    }
    let removed = CURRENT_USER
        .options()
        .read()
        .write()
        .open(REGISTERED_APPS_KEY)
        .and_then(|k| k.remove_value(APP_KEY));
    let what = text::reg_value(lang, REGISTERED_APPS_KEY, APP_KEY);
    match removed {
        Ok(()) => log.push(text::removed(lang, &what)),
        Err(e) if is_not_found(&e) => log.push(text::not_there(lang, &what)),
        Err(e) => log.push(text::cannot_remove(lang, &what, &e.to_string())),
    }
    log
}
