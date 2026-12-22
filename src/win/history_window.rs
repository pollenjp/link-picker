//! 履歴ウィンドウ (`link-picker --history`)。
//!
//! 素の Win32 API (PerMonitorV2 DPI・日英対応・単一インスタンス)。
//! - `Enter` / ダブルクリック: 選んで開き直す (`--single-argument <URL>`)
//! - `Shift+Enter`: 元の profile のまま今の仮想デスクトップで開く (見当たらなければ選ぶ窓へフォールバック)
//! - `Ctrl+C`: URL をクリップボードへコピー
//! - `Ctrl+F` / `/`: 絞り込み欄へフォーカス
//! - `Delete`: 選択行を履歴から削除
//! - `Esc`: 絞り込み欄が空でなければクリア、空なら閉じる

use std::cell::{Cell, RefCell};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    GlobalFree, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, CreateFontIndirectW, DEFAULT_GUI_FONT, DeleteObject, GetDC, GetMonitorInfoW,
    GetStockObject, GetTextMetricsW, HBRUSH, HFONT, HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, ReleaseDC, SelectObject, TEXTMETRICW,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::UI::Controls::{
    ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
    LIST_VIEW_ITEM_STATE_FLAGS, LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVIS_FOCUSED,
    LVIS_SELECTED, LVITEMW, LVM_DELETEALLITEMS, LVM_ENSUREVISIBLE, LVM_GETNEXTITEM,
    LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETCOLUMNW, LVM_SETCOLUMNWIDTH,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVM_SETITEMTEXTW, LVN_ITEMCHANGED,
    LVNI_SELECTED, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_REPORT, LVS_SHOWSELALWAYS,
    LVS_SINGLESEL, NM_DBLCLK, NMHDR, WC_LISTVIEWW,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForWindow, SystemParametersInfoForDpi,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, GetKeyState, SetFocus, VK_CONTROL, VK_DELETE, VK_DOWN, VK_ESCAPE,
    VK_MENU, VK_OEM_2, VK_RETURN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BN_CLICKED, BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW,
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EN_CHANGE, ES_AUTOHSCROLL,
    FindWindowW, GWLP_USERDATA, GetCursorPos, GetMessageW, GetParent, GetWindowLongPtrW,
    GetWindowRect, GetWindowTextLengthW, GetWindowTextW, HMENU, HWND_NOTOPMOST, HWND_TOPMOST,
    IDC_ARROW, IDYES, IsDialogMessageW, IsIconic, IsWindowVisible, LoadCursorW, MB_ICONQUESTION,
    MB_YESNO, MSG, MessageBoxW, MoveWindow, NONCLIENTMETRICSW, PostMessageW, PostQuitMessage,
    RegisterClassExW, RegisterWindowMessageW, SPI_GETNONCLIENTMETRICS, SW_HIDE, SW_RESTORE,
    SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    TranslateMessage, WA_INACTIVE, WINDOW_EX_STYLE, WINDOW_STYLE, WM_ACTIVATE, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_DPICHANGED, WM_KEYDOWN, WM_NCCREATE, WM_NEXTDLGCTL, WM_NOTIFY,
    WM_SETFONT, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_EX_CLIENTEDGE,
    WS_EX_CONTROLPARENT, WS_EX_TOPMOST, WS_GROUP, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use super::icon::load_app_icons;
use super::open::{self, force_foreground};
use super::vdesk::{Com, Vdm};
use super::{console, history_store, inventory, mutex, reg};
use crate::cli::SINGLE_ARGUMENT;
use crate::history::{HistoryEntry, HistoryFile, find_browser_for_entry};
use crate::model::row_id;
use crate::text::Lang;
use crate::text::history as text;

/// 単一インスタンスの mutex。
const ONE_WINDOW: &str = r"Local\link-picker-history-window";
/// 窓の class 名。
const CLASS_NAME: PCWSTR = w!("LinkPickerHistory");
/// 既存の履歴ウィンドウへ「最新を読み直して今の desktop の手前へ」を頼むメッセージ名。
const RELOAD_MSG_NAME: PCWSTR = w!("LinkPickerHistoryReload");

const CF_UNICODETEXT: u32 = 13;
const EM_SETSEL: u32 = 0x00B1;
const EM_SETCUEBANNER: u32 = 0x1501;

// STATIC の style。
const SS_NOPREFIX: u32 = 0x0080;
const SS_ENDELLIPSIS: u32 = 0x4000;

const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_CLIPCHILDREN.0);
const EX_STYLE: WINDOW_EX_STYLE = WINDOW_EX_STYLE(WS_EX_TOPMOST.0 | WS_EX_CONTROLPARENT.0);

const ID_CLOSE: i32 = 2;
const ID_FILTER: i32 = 100;
const ID_LIST: i32 = 101;
const ID_URL: i32 = 102;
const ID_HINT: i32 = 103;
const ID_PICK: i32 = 104;
const ID_SAME: i32 = 105;
const ID_COPY: i32 = 106;
const ID_DELETE: i32 = 107;
const ID_CLEAR: i32 = 108;

#[derive(Clone, Copy, Default)]
struct Controls {
    filter: HWND,
    list: HWND,
    url: HWND,
    hint: HWND,
    pick: HWND,
    same: HWND,
    copy: HWND,
    delete: HWND,
    clear: HWND,
    close: HWND,
}

impl Controls {
    fn all(&self) -> [HWND; 10] {
        [
            self.filter,
            self.list,
            self.url,
            self.hint,
            self.pick,
            self.same,
            self.copy,
            self.delete,
            self.clear,
            self.close,
        ]
    }
}

struct App {
    lang: Cell<Lang>,
    history_enabled: Cell<bool>,
    history_limit: Cell<usize>,
    reload_msg: u32,
    vdm: Option<Vdm>,
    hwnd: Cell<HWND>,
    controls: Cell<Controls>,
    font: Cell<HFONT>,
    last_focus: Cell<HWND>,
    history: RefCell<HistoryFile>,
    filtered: RefCell<Vec<usize>>,
    filling: Cell<bool>,
    busy: Cell<bool>,
}

fn send(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT {
    // SAFETY: 自分の窓と子の窓にメッセージを送るだけ。
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }
}

fn set_text(hwnd: HWND, text: &str) {
    // SAFETY: 自分の窓・子の窓の文を替えるだけ。
    let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(text)) };
}

fn window_text(hwnd: HWND) -> String {
    // SAFETY: 長さを聞いてから buffer に読むだけ。
    unsafe {
        let len = GetWindowTextLengthW(hwnd).max(0) as usize;
        let mut buf = vec![0u16; len + 1];
        let n = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
        String::from_utf16_lossy(&buf[..n])
    }
}

fn enable(hwnd: HWND, on: bool) {
    // SAFETY: 押せなくする部品にフォーカスがあれば先に次の部品へ移す。
    unsafe {
        if !on
            && GetFocus() == hwnd
            && let Ok(parent) = GetParent(hwnd)
        {
            SendMessageW(parent, WM_NEXTDLGCTL, Some(WPARAM(0)), Some(LPARAM(0)));
        }
        let _ = EnableWindow(hwnd, on);
    }
}

fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

fn dpi_of(hwnd: HWND) -> u32 {
    // SAFETY: 自分の窓の DPI を読むだけ。
    unsafe { GetDpiForWindow(hwnd) }.max(96)
}

fn text_height(hwnd: HWND, font: HFONT) -> i32 {
    let mut tm = TEXTMETRICW::default();
    // SAFETY: DC を借りてすぐ返すだけ。
    unsafe {
        let dc = GetDC(Some(hwnd));
        let old = SelectObject(dc, HGDIOBJ(font.0));
        let _ = GetTextMetricsW(dc, &mut tm);
        SelectObject(dc, old);
        ReleaseDC(Some(hwnd), dc);
    }
    tm.tmHeight
}

fn apply_font(app: &App, dpi: u32) {
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SAFETY: metrics は呼んでいる間だけ生きていればよい。古い字は付け替えた後に消す。
    unsafe {
        let font = if SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            metrics.cbSize,
            Some(&mut metrics as *mut NONCLIENTMETRICSW as *mut core::ffi::c_void),
            0,
            dpi,
        )
        .is_ok()
        {
            CreateFontIndirectW(&metrics.lfMessageFont)
        } else {
            HFONT(GetStockObject(DEFAULT_GUI_FONT).0)
        };
        for control in app.controls.get().all() {
            send(control, WM_SETFONT, font.0 as usize, 1);
        }
        let old = app.font.replace(font);
        if !old.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(old.0));
        }
    }
}

fn set_column_header(list: HWND, index: usize, label: &str) {
    let mut wide: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
    let col = LVCOLUMNW {
        mask: LVCF_TEXT,
        pszText: PWSTR(wide.as_mut_ptr()),
        ..Default::default()
    };
    send(
        list,
        LVM_SETCOLUMNW,
        index,
        &col as *const LVCOLUMNW as isize,
    );
}

fn apply_texts(app: &App) {
    let t = text::window(app.lang.get());
    let c = app.controls.get();
    set_text(app.hwnd.get(), t.title);
    let cue = HSTRING::from(t.filter_placeholder);
    send(c.filter, EM_SETCUEBANNER, 1, cue.as_ptr() as isize);
    set_column_header(c.list, 0, t.col_time);
    set_column_header(c.list, 1, t.col_browser);
    set_column_header(c.list, 2, t.col_url);
    set_text(c.hint, t.hint);
    set_text(c.pick, t.reopen_pick);
    set_text(c.same, t.reopen_same);
    set_text(c.copy, t.copy_url);
    set_text(c.delete, t.delete);
    set_text(c.clear, t.clear_all);
    set_text(c.close, t.close);
}

fn layout(app: &App, dpi: u32) -> (i32, i32) {
    let c = app.controls.get();
    let s = |v: i32| scale(v, dpi);
    let line = text_height(app.hwnd.get(), app.font.get()).max(s(16));
    let margin = s(12);
    let gap = s(8);
    let client_w = s(860);
    let inner_w = client_w - 2 * margin;
    let edit_h = line + s(8);
    let list_h = s(360);
    let button_h = s(28).max(line + s(10));

    let y_filter = margin;
    let y_list = y_filter + edit_h + gap;
    let y_url = y_list + list_h + gap;
    let y_hint = y_url + line + s(4);
    let y_button = y_hint + line + gap;
    let client_h = y_button + button_h + margin;

    let place = |hwnd: HWND, x: i32, y: i32, w: i32, h: i32| {
        // SAFETY: 自分の子の窓を動かすだけ。
        let _ = unsafe { MoveWindow(hwnd, x, y, w, h, true) };
    };
    place(c.filter, margin, y_filter, inner_w, edit_h);
    place(c.list, margin, y_list, inner_w, list_h);
    let col_time = s(105);
    let col_browser = s(225);
    let col_url = (inner_w - col_time - col_browser - s(24)).max(s(220));
    send(c.list, LVM_SETCOLUMNWIDTH, 0, col_time as isize);
    send(c.list, LVM_SETCOLUMNWIDTH, 1, col_browser as isize);
    send(c.list, LVM_SETCOLUMNWIDTH, 2, col_url as isize);

    place(c.url, margin, y_url, inner_w, line);
    place(c.hint, margin, y_hint, inner_w, line);

    let left_buttons = [
        (c.pick, s(132)),
        (c.same, s(148)),
        (c.copy, s(108)),
        (c.delete, s(82)),
        (c.clear, s(104)),
    ];
    let mut x = margin;
    for (btn, w) in left_buttons {
        place(btn, x, y_button, w, button_h);
        x += w + gap;
    }
    let close_w = s(88);
    place(
        c.close,
        client_w - margin - close_w,
        y_button,
        close_w,
        button_h,
    );

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: client_w,
        bottom: client_h,
    };
    // SAFETY: rect は呼んでいる間だけ生きていればよい。
    let _ = unsafe { AdjustWindowRectExForDpi(&mut rect, STYLE, false, EX_STYLE, dpi) };
    (rect.right - rect.left, rect.bottom - rect.top)
}

fn place_at_cursor(hwnd: HWND, width: i32, height: i32) {
    // SAFETY: カーソルのある画面の作業領域内に自分の窓を置くだけ。
    unsafe {
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(monitor, &mut info).as_bool() {
            info.rcWork
        } else {
            RECT {
                left: point.x - width,
                top: point.y - height,
                right: point.x + width,
                bottom: point.y + height,
            }
        };
        let x = (point.x - width / 2).clamp(work.left, (work.right - width).max(work.left));
        let y = (point.y - height / 2).clamp(work.top, (work.bottom - height).max(work.top));
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE,
        );
    }
}

fn selected_list_index(list: HWND) -> Option<usize> {
    usize::try_from(send(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize).0).ok()
}

fn select_list_row(list: HWND, index: usize) {
    let both = LVIS_SELECTED.0 | LVIS_FOCUSED.0;
    let item = LVITEMW {
        state: LIST_VIEW_ITEM_STATE_FLAGS(both),
        stateMask: LIST_VIEW_ITEM_STATE_FLAGS(both),
        ..Default::default()
    };
    send(
        list,
        LVM_SETITEMSTATE,
        index,
        &item as *const LVITEMW as isize,
    );
    send(list, LVM_ENSUREVISIBLE, index, 0);
}

fn selected_entry(app: &App) -> Option<HistoryEntry> {
    let row = selected_list_index(app.controls.get().list)?;
    let entry_index = *app.filtered.borrow().get(row)?;
    app.history.borrow().entries.get(entry_index).cloned()
}

fn update_selection_ui(app: &App) {
    let c = app.controls.get();
    let t = text::window(app.lang.get());
    let has_any = !app.history.borrow().entries.is_empty();
    let selected = selected_entry(app);
    match &selected {
        Some(entry) => set_text(c.url, &entry.url),
        None if has_any => set_text(c.url, t.no_matches),
        None => set_text(c.url, t.empty),
    }
    let has_sel = selected.is_some();
    enable(c.pick, has_sel);
    enable(c.same, has_sel);
    enable(c.copy, has_sel);
    enable(c.delete, has_sel);
    enable(c.clear, has_any);
}

fn populate_list(app: &App, keep_row: usize) {
    let c = app.controls.get();
    let query = window_text(c.filter);
    let indices = app.history.borrow().filter_indices(&query);
    app.filling.set(true);
    send(c.list, LVM_DELETEALLITEMS, 0, 0);
    {
        let history = app.history.borrow();
        for (row, &entry_idx) in indices.iter().enumerate() {
            let entry = &history.entries[entry_idx];
            let time_text = history_store::format_local_time(&entry.opened_at);
            let mut w_time: Vec<u16> = time_text.encode_utf16().chain(std::iter::once(0)).collect();
            let item = LVITEMW {
                mask: LVIF_TEXT,
                iItem: row as i32,
                iSubItem: 0,
                pszText: PWSTR(w_time.as_mut_ptr()),
                ..Default::default()
            };
            send(c.list, LVM_INSERTITEMW, 0, &item as *const LVITEMW as isize);

            let mut w_browser: Vec<u16> = entry
                .browser_label
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let sub1 = LVITEMW {
                iSubItem: 1,
                pszText: PWSTR(w_browser.as_mut_ptr()),
                ..Default::default()
            };
            send(
                c.list,
                LVM_SETITEMTEXTW,
                row,
                &sub1 as *const LVITEMW as isize,
            );

            let mut w_url: Vec<u16> = entry.url.encode_utf16().chain(std::iter::once(0)).collect();
            let sub2 = LVITEMW {
                iSubItem: 2,
                pszText: PWSTR(w_url.as_mut_ptr()),
                ..Default::default()
            };
            send(
                c.list,
                LVM_SETITEMTEXTW,
                row,
                &sub2 as *const LVITEMW as isize,
            );
        }
    }
    let count = indices.len();
    *app.filtered.borrow_mut() = indices;
    if count > 0 {
        select_list_row(c.list, keep_row.min(count - 1));
    }
    app.filling.set(false);
    update_selection_ui(app);
}

fn reload_from_disk(app: &App, keep_row: usize) {
    let prefs = inventory::load_prefs();
    let new_lang = inventory::resolve_lang(&prefs);
    app.history_enabled.set(prefs.history);
    app.history_limit.set(prefs.history_limit);
    if new_lang != app.lang.get() {
        app.lang.set(new_lang);
        apply_texts(app);
    }
    *app.history.borrow_mut() = history_store::load_history();
    populate_list(app, keep_row);
}

/// 別の仮想デスクトップに残っていれば今の仮想デスクトップへ移してカーソル付近・手前へ出す。
fn bring_to_current_desktop(app: &App) {
    let hwnd = app.hwnd.get();
    let on_other_desktop = app.vdm.as_ref().and_then(|v| v.is_on_current(hwnd)) == Some(false);
    if on_other_desktop {
        let moved = app
            .vdm
            .as_ref()
            .zip(reg::current_desktop())
            .is_some_and(|(vdm, cur)| vdm.move_to(hwnd, cur).is_ok());
        if !moved {
            // SAFETY: 自分の窓を隠してから出し直すと、今の仮想デスクトップに現れる。
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
    // SAFETY: 自分の窓の大きさを読んでカーソル付近へ出し、手前へ持ってくる。
    unsafe {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_ok() {
            place_at_cursor(hwnd, rect.right - rect.left, rect.bottom - rect.top);
        }
        if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        }
    }
    force_foreground(hwnd);
    // SAFETY: 一覧へフォーカスを戻す。
    let _ = unsafe { SetFocus(Some(app.controls.get().list)) };
}

fn copy_to_clipboard(hwnd: HWND, text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * std::mem::size_of::<u16>();
    // SAFETY: Win32 クリップボードの手順 (Open → Empty → GlobalAlloc/Lock/Copy/Unlock → SetClipboardData → Close)。
    // SetClipboardData が成功したらメモリの所有権は OS に移るため、失敗時だけ GlobalFree する。
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
            let _ = CloseClipboard();
            return false;
        };
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            let _ = GlobalFree(Some(hmem));
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(hmem);
        let ok = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(hmem.0))).is_ok();
        if !ok {
            let _ = GlobalFree(Some(hmem));
        }
        let _ = CloseClipboard();
        ok
    }
}

fn spawn_picker_for_url(url: &str) -> Result<(), String> {
    let exe = inventory::self_exe();
    // Windows の shell\open\command と同じ生コマンドライン (`--single-argument <URL>`) で渡し、
    // URL 内の `"` が MSVCRT のエスケープ (`\"`) に化けるのを防ぐ。
    Command::new(&exe)
        .raw_arg(format!("{SINGLE_ARGUMENT} {url}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{exe}: {e}"))
}

fn action_reopen_pick(app: &App) {
    let Some(entry) = selected_entry(app) else {
        return;
    };
    if let Err(e) = spawn_picker_for_url(&entry.url) {
        console::message_box(Some(app.hwnd.get()), &e, true);
        return;
    }
    // SAFETY: 自分の窓を閉じる。
    let _ = unsafe { DestroyWindow(app.hwnd.get()) };
}

fn action_reopen_same(app: &App) {
    let Some(entry) = selected_entry(app) else {
        return;
    };
    let browsers = inventory::browsers();
    let Some((browser, profile)) = find_browser_for_entry(&entry, &browsers) else {
        // 元のブラウザ・profile が見当たらないときは選ぶ窓へフォールバックする。
        action_reopen_pick(app);
        return;
    };
    app.busy.set(true);
    let result = open::open_in_current_desktop(
        app.lang.get(),
        app.hwnd.get(),
        &entry.url,
        browser,
        profile,
        app.vdm.as_ref(),
    );
    app.busy.set(false);
    match result {
        Ok(()) => {
            if app.history_enabled.get() {
                let desktops = reg::desktops();
                let current_id = app
                    .vdm
                    .as_ref()
                    .and_then(|v| v.desktop_of(app.hwnd.get()))
                    .or_else(reg::current_desktop);
                let desktop_name = current_id
                    .and_then(|id| desktops.iter().find(|d| d.id == id))
                    .map(|d| d.label(app.lang.get()));
                let browser_label = match profile {
                    Some(p) => format!("{} · {}", browser.name, p.name),
                    None => browser.name.clone(),
                };
                let new_entry = HistoryEntry {
                    opened_at: history_store::now_utc_rfc3339(),
                    url: entry.url,
                    browser_id: row_id(browser, profile),
                    browser_exe: browser.exe.clone(),
                    profile: profile.map(|p| p.dir.clone()),
                    browser_label,
                    desktop_name,
                };
                history_store::record_entry(new_entry, app.history_limit.get());
            }
            // SAFETY: 自分の窓を閉じる。
            let _ = unsafe { DestroyWindow(app.hwnd.get()) };
        }
        Err(message) => {
            console::message_box(Some(app.hwnd.get()), &message, true);
        }
    }
}

fn action_copy(app: &App) {
    let Some(entry) = selected_entry(app) else {
        return;
    };
    if copy_to_clipboard(app.hwnd.get(), &entry.url) {
        set_text(app.controls.get().url, text::window(app.lang.get()).copied);
    }
}

fn action_delete(app: &App) {
    let c = app.controls.get();
    let keep_row = selected_list_index(c.list).unwrap_or(0);
    let Some(entry) = selected_entry(app) else {
        return;
    };
    match history_store::delete_entry(&entry.opened_at, &entry.url) {
        Ok(_) => reload_from_disk(app, keep_row),
        Err(e) => console::message_box(Some(app.hwnd.get()), &e, true),
    }
}

fn action_clear_all(app: &App) {
    if app.history.borrow().entries.is_empty() {
        return;
    }
    let t = text::window(app.lang.get());
    // SAFETY: 確認ダイアログを出すだけ。
    let answer = unsafe {
        MessageBoxW(
            Some(app.hwnd.get()),
            &HSTRING::from(t.confirm_clear_body),
            &HSTRING::from(t.confirm_clear_title),
            MB_YESNO | MB_ICONQUESTION,
        )
    };
    if answer != IDYES {
        return;
    }
    match history_store::clear_history() {
        Ok(_) => reload_from_disk(app, 0),
        Err(e) => console::message_box(Some(app.hwnd.get()), &e, true),
    }
}

fn on_command(app: &App, wparam: WPARAM) {
    if app.busy.get() {
        return;
    }
    let id = (wparam.0 & 0xffff) as i32;
    let code = ((wparam.0 >> 16) & 0xffff) as u32;
    if id == ID_FILTER && code == EN_CHANGE {
        populate_list(app, 0);
        return;
    }
    if code != BN_CLICKED {
        return;
    }
    match id {
        ID_PICK => action_reopen_pick(app),
        ID_SAME => action_reopen_same(app),
        ID_COPY => action_copy(app),
        ID_DELETE => action_delete(app),
        ID_CLEAR => action_clear_all(app),
        ID_CLOSE => {
            // SAFETY: 自分の窓を閉じる。
            let _ = unsafe { DestroyWindow(app.hwnd.get()) };
        }
        _ => {}
    }
}

fn on_notify(app: &App, lparam: LPARAM) {
    if app.busy.get() || app.filling.get() {
        return;
    }
    // SAFETY: WM_NOTIFY の lparam は NMHDR を指す。
    let header = unsafe { &*(lparam.0 as *const NMHDR) };
    if header.idFrom != ID_LIST as usize {
        return;
    }
    match header.code {
        LVN_ITEMCHANGED => update_selection_ui(app),
        NM_DBLCLK => action_reopen_pick(app),
        _ => {}
    }
}

fn on_activate(app: &App, wparam: WPARAM) {
    let hwnd = app.hwnd.get();
    // SAFETY: 自分の窓の z 順とフォーカスを扱うだけ。
    unsafe {
        if (wparam.0 & 0xffff) as u32 == WA_INACTIVE {
            let focus = GetFocus();
            if !focus.is_invalid() {
                app.last_focus.set(focus);
            }
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        } else {
            let focus = app.last_focus.get();
            if !focus.is_invalid() {
                let _ = SetFocus(Some(focus));
            }
        }
    }
}

fn on_dpi_changed(app: &App, wparam: WPARAM, lparam: LPARAM) {
    let dpi = (wparam.0 & 0xffff) as u32;
    // SAFETY: lparam は WM_DPICHANGED が渡す矩形。
    let suggested = unsafe { *(lparam.0 as *const RECT) };
    apply_font(app, dpi);
    layout(app, dpi);
    // SAFETY: 自分の窓を動かすだけ。
    let _ = unsafe {
        SetWindowPos(
            app.hwnd.get(),
            None,
            suggested.left,
            suggested.top,
            suggested.right - suggested.left,
            suggested.bottom - suggested.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: GWLP_USERDATA には WM_NCCREATE で App への pointer を入れ、App は窓より長く生きる。
    unsafe {
        if msg == WM_NCCREATE {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let Some(app) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const App).as_ref() else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        if app.controls.get().close.is_invalid() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        if app.reload_msg != 0 && msg == app.reload_msg {
            reload_from_disk(app, 0);
            bring_to_current_desktop(app);
            return LRESULT(0);
        }
        match msg {
            WM_COMMAND => {
                on_command(app, wparam);
                LRESULT(0)
            }
            WM_NOTIFY => {
                on_notify(app, lparam);
                LRESULT(0)
            }
            WM_ACTIVATE => {
                on_activate(app, wparam);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                on_dpi_changed(app, wparam, lparam);
                LRESULT(0)
            }
            WM_CLOSE => {
                if !app.busy.get() {
                    let _ = DestroyWindow(hwnd);
                }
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

/// 履歴ウィンドウのキーボードショートカットを扱う。扱ったら true。
fn handle_key(app: &App, msg: &MSG) -> bool {
    if app.busy.get() {
        return true;
    }
    let c = app.controls.get();
    // SAFETY: フォーカスと修飾キーの状態を読むだけ。
    let (focus, ctrl, shift, alt) = unsafe {
        (
            GetFocus(),
            GetKeyState(VK_CONTROL.0 as i32) < 0,
            GetKeyState(VK_SHIFT.0 as i32) < 0,
            GetKeyState(VK_MENU.0 as i32) < 0,
        )
    };
    let vk = msg.wParam.0 as u16;
    let in_filter = focus == c.filter;
    let in_list = focus == c.list;

    // Ctrl+F または一覧フォーカス時の `/`: 絞り込み欄へフォーカス
    if (ctrl && !alt && vk == b'F' as u16)
        || (!ctrl && !alt && !shift && !in_filter && vk == VK_OEM_2.0)
    {
        // SAFETY: 自分の子の窓へフォーカスを移すだけ。
        let _ = unsafe { SetFocus(Some(c.filter)) };
        send(c.filter, EM_SETSEL, 0, -1);
        return true;
    }

    // 絞り込み欄で ↓: 一覧へ移動
    if in_filter && !ctrl && !alt && vk == VK_DOWN.0 {
        // SAFETY: 自分の子の窓へフォーカスを移すだけ。
        let _ = unsafe { SetFocus(Some(c.list)) };
        if selected_list_index(c.list).is_none() && !app.filtered.borrow().is_empty() {
            select_list_row(c.list, 0);
        }
        return true;
    }

    // Esc: 絞り込み文字があればクリア、無ければ閉じる
    if !ctrl && !alt && vk == VK_ESCAPE.0 {
        if !window_text(c.filter).is_empty() {
            set_text(c.filter, "");
            // SAFETY: 一覧へフォーカスを戻す。
            let _ = unsafe { SetFocus(Some(c.list)) };
        } else {
            // SAFETY: 自分の窓を閉じる。
            let _ = unsafe { DestroyWindow(app.hwnd.get()) };
        }
        return true;
    }

    // Ctrl+C: 絞り込み欄以外では選択 URL をコピー
    if ctrl && !alt && !in_filter && vk == b'C' as u16 {
        action_copy(app);
        return true;
    }

    // Delete: 一覧フォーカス時に選択行を削除
    if in_list && !ctrl && !alt && vk == VK_DELETE.0 {
        action_delete(app);
        return true;
    }

    // Enter / Shift+Enter
    if !ctrl && !alt && vk == VK_RETURN.0 && (in_list || in_filter) {
        if shift {
            action_reopen_same(app);
        } else {
            action_reopen_pick(app);
        }
        return true;
    }

    false
}

fn create_child(
    parent: HWND,
    instance: HINSTANCE,
    class: PCWSTR,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    id: i32,
) -> windows::core::Result<HWND> {
    // SAFETY: 自分の窓の子を作るだけ。
    unsafe {
        CreateWindowExW(
            ex_style,
            class,
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | style,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(HMENU(id as isize as *mut core::ffi::c_void)),
            Some(instance),
            None,
        )
    }
}

fn create_controls(hwnd: HWND, instance: HINSTANCE) -> windows::core::Result<Controls> {
    let none = WINDOW_EX_STYLE(0);
    let button = WINDOW_STYLE(BS_PUSHBUTTON as u32) | WS_TABSTOP;
    let def_button = WINDOW_STYLE(BS_DEFPUSHBUTTON as u32) | WS_TABSTOP | WS_GROUP;
    let c = Controls {
        filter: create_child(
            hwnd,
            instance,
            w!("EDIT"),
            WINDOW_STYLE(ES_AUTOHSCROLL as u32) | WS_TABSTOP | WS_GROUP,
            WS_EX_CLIENTEDGE,
            ID_FILTER,
        )?,
        list: create_child(
            hwnd,
            instance,
            WC_LISTVIEWW,
            WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS) | WS_TABSTOP | WS_GROUP,
            WS_EX_CLIENTEDGE,
            ID_LIST,
        )?,
        url: create_child(
            hwnd,
            instance,
            w!("STATIC"),
            WINDOW_STYLE(SS_NOPREFIX | SS_ENDELLIPSIS),
            none,
            ID_URL,
        )?,
        hint: create_child(
            hwnd,
            instance,
            w!("STATIC"),
            WINDOW_STYLE(SS_NOPREFIX),
            none,
            ID_HINT,
        )?,
        pick: create_child(hwnd, instance, w!("BUTTON"), def_button, none, ID_PICK)?,
        same: create_child(hwnd, instance, w!("BUTTON"), button, none, ID_SAME)?,
        copy: create_child(hwnd, instance, w!("BUTTON"), button, none, ID_COPY)?,
        delete: create_child(hwnd, instance, w!("BUTTON"), button, none, ID_DELETE)?,
        clear: create_child(hwnd, instance, w!("BUTTON"), button, none, ID_CLEAR)?,
        close: create_child(hwnd, instance, w!("BUTTON"), button, none, ID_CLOSE)?,
    };
    let ex = LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER;
    send(
        c.list,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        ex as usize,
        ex as isize,
    );
    for (idx, cx) in [(0, 100), (1, 220), (2, 480)] {
        let col = LVCOLUMNW {
            mask: LVCF_WIDTH,
            cx,
            ..Default::default()
        };
        send(
            c.list,
            LVM_INSERTCOLUMNW,
            idx,
            &col as *const LVCOLUMNW as isize,
        );
    }
    Ok(c)
}

fn find_existing() -> Option<HWND> {
    // SAFETY: 決まった名前の class の窓を探すだけ。
    unsafe { FindWindowW(CLASS_NAME, PCWSTR::null()) }
        .ok()
        .filter(|h| !h.is_invalid())
}

fn notify_existing(hwnd: HWND) {
    // SAFETY: 既存の履歴ウィンドウに最新読み込みと手前表示を依頼するだけ。
    unsafe {
        let msg = RegisterWindowMessageW(RELOAD_MSG_NAME);
        if msg != 0 {
            let _ = PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(0));
        } else {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

fn open(lang: Lang) -> windows::core::Result<()> {
    let prefs = inventory::load_prefs();
    // SAFETY: 窓の class を登録して窓を作り、閉じるまでメッセージを回す。
    unsafe {
        let controls = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_LISTVIEW_CLASSES,
        };
        let _ = InitCommonControlsEx(&controls);
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let (h_icon, h_icon_sm) = load_app_icons(instance);
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hIcon: h_icon,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as usize as *mut core::ffi::c_void),
            lpszClassName: CLASS_NAME,
            hIconSm: h_icon_sm,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 {
            return Err(windows::core::Error::from_thread());
        }

        let app = Box::new(App {
            lang: Cell::new(lang),
            history_enabled: Cell::new(prefs.history),
            history_limit: Cell::new(prefs.history_limit),
            reload_msg: RegisterWindowMessageW(RELOAD_MSG_NAME),
            vdm: Vdm::new(),
            hwnd: Cell::new(HWND::default()),
            controls: Cell::new(Controls::default()),
            font: Cell::new(HFONT::default()),
            last_focus: Cell::new(HWND::default()),
            history: RefCell::new(HistoryFile::default()),
            filtered: RefCell::new(Vec::new()),
            filling: Cell::new(false),
            busy: Cell::new(false),
        });

        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let hwnd = CreateWindowExW(
            EX_STYLE,
            CLASS_NAME,
            &HSTRING::from(text::window(lang).title),
            STYLE,
            point.x,
            point.y,
            1,
            1,
            None,
            None,
            Some(instance),
            Some(&*app as *const App as *const core::ffi::c_void),
        )?;
        app.hwnd.set(hwnd);

        let c = match create_controls(hwnd, instance) {
            Ok(c) => c,
            Err(e) => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(hwnd);
                return Err(e);
            }
        };
        app.controls.set(c);
        app.last_focus.set(c.list);
        let dpi = dpi_of(hwnd);
        apply_font(&app, dpi);
        apply_texts(&app);
        *app.history.borrow_mut() = history_store::load_history();
        populate_list(&app, 0);
        let (width, height) = layout(&app, dpi);
        place_at_cursor(hwnd, width, height);

        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        force_foreground(hwnd);
        let _ = SetFocus(Some(c.list));

        let mut msg = MSG::default();
        loop {
            let got = GetMessageW(&mut msg, None, 0, 0).0;
            if got == 0 || got == -1 {
                break;
            }
            if msg.message == WM_KEYDOWN && handle_key(&app, &msg) {
                continue;
            }
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let font = app.font.get();
        if !font.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(font.0));
        }
    }
    Ok(())
}

/// 履歴ウィンドウを開く (すでに開いていれば最新を読み直して今の desktop の手前へ出す)。
pub fn run(lang: Lang) -> i32 {
    let started = Instant::now();
    while !mutex::hold_for_process(ONE_WINDOW) {
        if let Some(hwnd) = find_existing() {
            notify_existing(hwnd);
            return 0;
        }
        if started.elapsed() >= Duration::from_secs(5) {
            return 0;
        }
        std::thread::sleep(Duration::from_millis(80));
    }
    let _com = Com::init();
    match open(lang) {
        Ok(()) => 0,
        Err(e) => {
            console::message_box(None, &text::window_failed(lang, &e.message()), true);
            1
        }
    }
}
