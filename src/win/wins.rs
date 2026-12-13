//! ブラウザの窓を並べる (EnumWindows・プロセスの exe・窓の AUMID)。

use std::collections::HashMap;

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, PROPERTYKEY};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, GUID, PWSTR};

use super::vdesk::Vdm;
use crate::browser::{Browser, same_path};
use crate::listing::WindowInfo;

/// PKEY_AppUserModel_ID ({9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3}, 5)。
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

/// ブラウザの窓 1 つ。
pub struct BrowserWindow {
    /// 窓。
    pub hwnd: HWND,
    /// 窓のプロセス。
    pub pid: u32,
    /// 一覧に出す中身。
    pub info: WindowInfo,
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: lparam は top_level_windows が渡した Vec への pointer。
    let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    list.push(hwnd);
    BOOL(1)
}

/// 手前から順に、すべての top-level の窓。
fn top_level_windows() -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    // SAFETY: collect は EnumWindows の間だけ list を使う。
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut Vec<HWND> as isize));
    }
    list
}

/// 見える・持ち主の無い・tool window でない窓か。
fn is_app_window(hwnd: HWND) -> bool {
    // SAFETY: 窓の状態を読むだけ。
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        if GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| !owner.is_invalid()) {
            return false;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        ex & (WS_EX_TOOLWINDOW.0 as isize) == 0
    }
}

/// プロセスの exe のパス。
pub fn process_exe(pid: u32) -> Option<String> {
    // SAFETY: 開いたハンドルは必ず閉じる。
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        result.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// 窓の AppUserModelID。
pub fn aumid(hwnd: HWND) -> Option<String> {
    // SAFETY: PROPVARIANT と CoTaskMemFree の領域は、ここで必ず放す。
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd).ok()?;
        let mut value = store.GetValue(&PKEY_APP_USER_MODEL_ID).ok()?;
        let text = PropVariantToStringAlloc(&value).ok();
        let _ = PropVariantClear(&mut value);
        let text = text?;
        let result = text.to_string().ok();
        CoTaskMemFree(Some(text.0 as *const core::ffi::c_void));
        result.filter(|s| !s.is_empty())
    }
}

/// `browsers` のどれかの exe の窓を、手前から順に並べる。
pub fn browser_windows(browsers: &[Browser], vdm: Option<&Vdm>) -> Vec<BrowserWindow> {
    let mut exe_of: HashMap<u32, Option<String>> = HashMap::new();
    let mut out = Vec::new();
    for hwnd in top_level_windows() {
        if !is_app_window(hwnd) {
            continue;
        }
        let mut pid = 0u32;
        // SAFETY: 窓のプロセスの id を読むだけ。
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        let exe = exe_of
            .entry(pid)
            .or_insert_with(|| process_exe(pid))
            .clone();
        let Some(exe) = exe else {
            continue;
        };
        if !browsers.iter().any(|b| same_path(&b.exe, &exe)) {
            continue;
        }
        // SAFETY: 窓の状態を読むだけ。
        let minimized = unsafe { IsIconic(hwnd) }.as_bool();
        out.push(BrowserWindow {
            hwnd,
            pid,
            info: WindowInfo {
                hwnd: hwnd.0 as isize,
                exe,
                aumid: aumid(hwnd),
                desktop: vdm.and_then(|v| v.desktop_of(hwnd)),
                minimized,
            },
        });
    }
    out
}
