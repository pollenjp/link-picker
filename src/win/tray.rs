//! システムトレイ常駐 (`link-picker --tray`)・グローバルショートカット・安全な終了 (`--tray-quit`)。
//!
//! 案 A (トレイ分離型): 隠しトップレベル窓 `LinkPickerTray` を 1 つだけ持ち、トレイアイコンの左クリック・
//! 右クリックメニュー・`RegisterHotKey` の押下で履歴ウィンドウ (`--history`) や設定の窓 (`--settings`) を
//! 別プロセスで起こす。設定変更時は `LinkPickerTrayReload` メッセージで設定とホットキーを読み直す。

use std::cell::Cell;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CREATESTRUCTW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, FindWindowW, GWLP_USERDATA, GetCursorPos, GetMessageW,
    GetWindowLongPtrW, HICON, MF_SEPARATOR, MF_STRING, MSG, PostMessageW, PostQuitMessage,
    RegisterClassExW, RegisterWindowMessageW, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
    SetForegroundWindow, SetMenuDefaultItem, SetWindowLongPtrW, TPM_BOTTOMALIGN, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WINDOW_EX_STYLE, WM_APP, WM_CLOSE, WM_COMMAND,
    WM_CONTEXTMENU, WM_DESTROY, WM_ENDSESSION, WM_HOTKEY, WM_LBUTTONDBLCLK, WM_LBUTTONUP,
    WM_NCCREATE, WM_NULL, WM_RBUTTONUP, WNDCLASSEXW, WS_OVERLAPPED,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::icon::load_tray_icon;
use super::inventory;
use super::mutex;
use crate::cli::{HISTORY, SETTINGS, TRAY};
use crate::hotkey::HotkeySetting;
use crate::text::Lang;
use crate::text::history as text;

/// トレイ常駐の単一インスタンス mutex。
const TRAY_MUTEX: &str = r"Local\link-picker-tray";
/// 隠しトップレベル窓の class 名。
const CLASS_NAME: PCWSTR = w!("LinkPickerTray");
/// 設定変更を知らせるカスタムメッセージ名。
const RELOAD_MSG_NAME: PCWSTR = w!("LinkPickerTrayReload");
/// ホットキー登録状態を問い合わせるカスタムメッセージ名。
const STATUS_MSG_NAME: PCWSTR = w!("LinkPickerTrayStatus");
/// Explorer 再起動時にシェルから飛んでくるメッセージ名。
const TASKBAR_CREATED_NAME: PCWSTR = w!("TaskbarCreated");

/// トレイアイコンのコールバックメッセージ。
const WM_TRAYICON: u32 = WM_APP + 10;
const TRAY_ICON_ID: u32 = 1;
const HOTKEY_ID: i32 = 1;

const IDM_OPEN_HISTORY: usize = 1001;
const IDM_SETTINGS: usize = 1002;
const IDM_QUIT: usize = 1003;

/// ホットキーの登録状態 (トレイ窓と設定窓の間の問い合わせにも使う)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyStatus {
    /// トレイが動いていない、またはホットキーが無効。
    OffOrNotRunning = 0,
    /// ホットキー登録済み。
    Active = 1,
    /// 他アプリと衝突して登録に失敗した。
    Conflict = 2,
}

struct TrayApp {
    hwnd: Cell<HWND>,
    icon: HICON,
    taskbar_created: u32,
    reload_msg: u32,
    status_msg: u32,
    lang: Cell<Lang>,
    hotkey: Cell<HotkeySetting>,
    hotkey_registered: Cell<bool>,
    hotkey_conflict: Cell<bool>,
}

/// 動いているトレイの隠し窓を探す。
pub fn find_tray_window() -> Option<HWND> {
    // SAFETY: 決まった名前の class の窓を探すだけ。
    unsafe { FindWindowW(CLASS_NAME, PCWSTR::null()) }
        .ok()
        .filter(|h| !h.is_invalid())
}

/// トレイが常駐しているか。
pub fn is_running() -> bool {
    find_tray_window().is_some()
}

/// 動いているトレイに設定の再読み込みを知らせる。
pub fn notify_reload() {
    let Some(hwnd) = find_tray_window() else {
        return;
    };
    // SAFETY: 自分のトレイ窓へカスタムメッセージを置くだけ。
    unsafe {
        let msg = RegisterWindowMessageW(RELOAD_MSG_NAME);
        if msg != 0 {
            let _ = PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(0));
        }
    }
}

/// 動いているトレイのホットキー登録状態を問い合わせる (応答待ちは最大 500ms)。
pub fn query_hotkey_status() -> HotkeyStatus {
    let Some(hwnd) = find_tray_window() else {
        return HotkeyStatus::OffOrNotRunning;
    };
    // SAFETY: タイムアウト付きでトレイ窓へ問い合わせるだけ。
    unsafe {
        let msg = RegisterWindowMessageW(STATUS_MSG_NAME);
        if msg == 0 {
            return HotkeyStatus::OffOrNotRunning;
        }
        let mut out = 0usize;
        let ok = SendMessageTimeoutW(
            hwnd,
            msg,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            500,
            Some(&mut out),
        );
        if ok.0 == 0 {
            return HotkeyStatus::OffOrNotRunning;
        }
        match out {
            1 => HotkeyStatus::Active,
            2 => HotkeyStatus::Conflict,
            _ => HotkeyStatus::OffOrNotRunning,
        }
    }
}

/// 動いているトレイへ `WM_CLOSE` を送り、終了するまで最大 3 秒待つ。止める相手がいれば true。
pub fn quit_running() -> bool {
    let Some(hwnd) = find_tray_window() else {
        return false;
    };
    // SAFETY: 自分のトレイ窓へ WM_CLOSE を送るだけ。
    let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if find_tray_window().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

/// 指定した exe でトレイ常駐プロセスを裏で起こす。
pub fn spawn_tray(exe: &str) -> Result<(), String> {
    Command::new(exe)
        .arg(TRAY)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{exe}: {e}"))
}

fn spawn_self(arg: &str) {
    let exe = inventory::self_exe();
    if exe.is_empty() {
        return;
    }
    let _ = Command::new(exe)
        .arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn fill_tip(buf: &mut [u16; 128], tip: &str) {
    buf.fill(0);
    for (slot, unit) in buf.iter_mut().take(127).zip(tip.encode_utf16()) {
        *slot = unit;
    }
}

fn notify_data(app: &TrayApp) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: app.hwnd.get(),
        uID: TRAY_ICON_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: app.icon,
        ..Default::default()
    };
    let tip = text::tray_tooltip(app.lang.get(), app.hotkey.get(), app.hotkey_conflict.get());
    fill_tip(&mut nid.szTip, &tip);
    nid
}

fn add_tray_icon(app: &TrayApp) {
    let nid = notify_data(app);
    // SAFETY: 自分の窓のトレイアイコンを登録するだけ。
    let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
}

fn update_tray_icon(app: &TrayApp) {
    let nid = notify_data(app);
    // SAFETY: 自分の窓のトレイアイコンのツールチップを更新するだけ。
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
}

fn remove_tray_icon(app: &TrayApp) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: app.hwnd.get(),
        uID: TRAY_ICON_ID,
        ..Default::default()
    };
    // SAFETY: 自分の窓のトレイアイコンを消すだけ。
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &nid) };
}

fn apply_hotkey(app: &TrayApp, setting: HotkeySetting) {
    let hwnd = app.hwnd.get();
    if app.hotkey_registered.replace(false) {
        // SAFETY: 自分で登録したホットキーを外すだけ。
        let _ = unsafe { UnregisterHotKey(Some(hwnd), HOTKEY_ID) };
    }
    app.hotkey.set(setting);
    app.hotkey_conflict.set(false);
    if let HotkeySetting::Key(hk) = setting {
        let mods = HOT_KEY_MODIFIERS(hk.win_modifiers()) | MOD_NOREPEAT;
        // SAFETY: 自分の窓へグローバルショートカットを登録するだけ。
        let ok = unsafe { RegisterHotKey(Some(hwnd), HOTKEY_ID, mods, hk.vk_code()) }.is_ok();
        app.hotkey_registered.set(ok);
        app.hotkey_conflict.set(!ok);
    }
}

fn reload_settings(app: &TrayApp) {
    let prefs = inventory::load_prefs();
    let lang = inventory::resolve_lang(&prefs);
    app.lang.set(lang);
    apply_hotkey(app, prefs.history_hotkey);
    update_tray_icon(app);
}

fn show_context_menu(app: &TrayApp) {
    let hwnd = app.hwnd.get();
    let lang = app.lang.get();
    let t = text::tray_menu(lang);
    let open_label = text::tray_open_history(lang, app.hotkey.get());
    // SAFETY: ポップアップメニューを作って表示し、すぐ破棄する。
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            IDM_OPEN_HISTORY,
            &HSTRING::from(open_label),
        );
        let _ = SetMenuDefaultItem(menu, IDM_OPEN_HISTORY as u32, 0);
        let _ = AppendMenuW(menu, MF_STRING, IDM_SETTINGS, &HSTRING::from(t.settings));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, IDM_QUIT, &HSTRING::from(t.quit));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        // シェルの仕様: TrackPopupMenu の前に SetForegroundWindow、後に WM_NULL を送るとメニュー外クリックで閉じる。
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            Some(0),
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }
}

fn cleanup_and_destroy(app: &TrayApp) {
    if app.hotkey_registered.replace(false) {
        // SAFETY: 自分で登録したホットキーを外すだけ。
        let _ = unsafe { UnregisterHotKey(Some(app.hwnd.get()), HOTKEY_ID) };
    }
    remove_tray_icon(app);
    // SAFETY: 自分の窓を閉じる。
    let _ = unsafe { DestroyWindow(app.hwnd.get()) };
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: GWLP_USERDATA には WM_NCCREATE で TrayApp への pointer を入れ、TrayApp は窓より長く生きる。
    unsafe {
        if msg == WM_NCCREATE {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let Some(app) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const TrayApp).as_ref() else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        if app.taskbar_created != 0 && msg == app.taskbar_created {
            add_tray_icon(app);
            return LRESULT(0);
        }
        if app.reload_msg != 0 && msg == app.reload_msg {
            reload_settings(app);
            return LRESULT(0);
        }
        if app.status_msg != 0 && msg == app.status_msg {
            let code = if app.hotkey_conflict.get() {
                HotkeyStatus::Conflict as isize
            } else if app.hotkey_registered.get() {
                HotkeyStatus::Active as isize
            } else {
                HotkeyStatus::OffOrNotRunning as isize
            };
            return LRESULT(code);
        }
        match msg {
            WM_HOTKEY if wparam.0 as i32 == HOTKEY_ID => {
                spawn_self(HISTORY);
                LRESULT(0)
            }
            WM_TRAYICON => {
                let event = (lparam.0 & 0xffff) as u32;
                match event {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => spawn_self(HISTORY),
                    WM_RBUTTONUP | WM_CONTEXTMENU => show_context_menu(app),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                match wparam.0 & 0xffff {
                    IDM_OPEN_HISTORY => spawn_self(HISTORY),
                    IDM_SETTINGS => spawn_self(SETTINGS),
                    IDM_QUIT => {
                        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_CLOSE | WM_ENDSESSION => {
                cleanup_and_destroy(app);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// `link-picker --tray` の入口。すでに常駐していれば何もせず 0 を返す。
pub fn run_tray() -> i32 {
    if !mutex::hold_for_process(TRAY_MUTEX) {
        return 0;
    }
    let prefs = inventory::load_prefs();
    let lang = inventory::resolve_lang(&prefs);
    // SAFETY: 隠しトップレベル窓を登録・作成し、終了までメッセージを回す。
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return 1;
        };
        let instance: HINSTANCE = module.into();
        let icon = load_tray_icon(instance);
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 {
            return 1;
        }
        let app = Box::new(TrayApp {
            hwnd: Cell::new(HWND::default()),
            icon,
            taskbar_created: RegisterWindowMessageW(TASKBAR_CREATED_NAME),
            reload_msg: RegisterWindowMessageW(RELOAD_MSG_NAME),
            status_msg: RegisterWindowMessageW(STATUS_MSG_NAME),
            lang: Cell::new(lang),
            hotkey: Cell::new(prefs.history_hotkey),
            hotkey_registered: Cell::new(false),
            hotkey_conflict: Cell::new(false),
        });
        // TaskbarCreated ブロードキャストと Restart Manager の WM_CLOSE を受けるため、
        // HWND_MESSAGE ではなく通常の非表示トップレベル窓として作る。
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS_NAME,
            w!("Link Picker Tray"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            Some(&*app as *const TrayApp as *const core::ffi::c_void),
        ) else {
            return 1;
        };
        app.hwnd.set(hwnd);
        apply_hotkey(&app, prefs.history_hotkey);
        add_tray_icon(&app);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    0
}

/// `link-picker --tray-quit` の入口。動いているトレイを止める。
pub fn run_tray_quit() -> i32 {
    let _ = quit_running();
    0
}
