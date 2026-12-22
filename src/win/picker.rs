//! 選ぶ窓。左にブラウザと profile、右に desktop の ListBox を置く。
//!
//! キー: ↑↓ で選ぶ、Tab・←→ で列を移る、数字で行を選ぶ (ブラウザの列は並びの番号、desktop の列は
//! desktop の番号)、Enter・ダブルクリックで開く、Esc でやめる。

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, CreateFontIndirectW, DEFAULT_GUI_FONT, DeleteObject, GetDC, GetMonitorInfoW,
    GetStockObject, GetTextMetricsW, HBRUSH, HFONT, HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, ReleaseDC, SelectObject, TEXTMETRICW,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForWindow, SystemParametersInfoForDpi,
};
use windows::Win32::UI::Input::Ime::{HIMC, IACE_CHILDREN, ImmAssociateContextEx};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, SetFocus, VK_CONTROL, VK_LEFT, VK_MENU, VK_NUMPAD1, VK_NUMPAD9, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreateWindowExW,
    DC_HASDEFID, DM_GETDEFID, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetCursorPos, GetMessageW, GetWindowLongPtrW, HMENU, HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW,
    IsDialogMessageW, IsIconic, IsWindowVisible, LB_ADDSTRING, LB_GETCURSEL, LB_RESETCONTENT,
    LB_SETCURSEL, LB_SETITEMHEIGHT, LBN_DBLCLK, LBN_SETFOCUS, LBS_NOINTEGRALHEIGHT, LBS_NOTIFY,
    LoadCursorW, MSG, MoveWindow, NONCLIENTMETRICSW, PostQuitMessage, RegisterClassExW,
    SPI_GETNONCLIENTMETRICS, SW_RESTORE, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SendMessageW, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    TranslateMessage, UIS_CLEAR, UISF_HIDEFOCUS, WA_INACTIVE, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_ACTIVATE, WM_CHANGEUISTATE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_DPICHANGED, WM_KEYDOWN,
    WM_NCCREATE, WM_SETFONT, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_EX_CLIENTEDGE,
    WS_EX_CONTROLPARENT, WS_EX_TOPMOST, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
    WS_VSCROLL,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::console;
use super::history_store;
use super::icon::load_app_icons;
use super::inventory;
use super::open::{self, Request, force_foreground};
use super::reg;
use super::vdesk::{Com, Vdm};
use crate::browser::Browser;
use crate::desktop::{Desktop, Guid};
use crate::history::HistoryEntry;
use crate::model::{
    BrowserRow, DesktopRow, browser_rows, choice_for, desktop_row_for_digit, desktop_rows,
    initial_row, row_for_digit,
};
use crate::settings::file::Prefs;
use crate::text::Lang;
use crate::text::picker::{self as text, FOCUS_MARK};

const ID_OK: i32 = 1;
const ID_CANCEL: i32 = 2;
const ID_URL: i32 = 100;
const ID_HEAD_BROWSER: i32 = 101;
const ID_HEAD_DESKTOP: i32 = 102;
const ID_LIST_BROWSER: i32 = 110;
const ID_LIST_DESKTOP: i32 = 111;
const ID_HINT: i32 = 120;

// STATIC の style (Win32_System_SystemServices の feature を入れずに済ませる)。
const SS_NOPREFIX: u32 = 0x0080;
const SS_ENDELLIPSIS: u32 = 0x4000;

const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_CLIPCHILDREN.0);
const EX_STYLE: WINDOW_EX_STYLE = WINDOW_EX_STYLE(WS_EX_TOPMOST.0 | WS_EX_CONTROLPARENT.0);

#[derive(Clone, Copy, Default)]
struct Controls {
    url: HWND,
    head_browser: HWND,
    head_desktop: HWND,
    list_browser: HWND,
    list_desktop: HWND,
    hint: HWND,
    ok: HWND,
    cancel: HWND,
}

impl Controls {
    fn all(&self) -> [HWND; 8] {
        [
            self.url,
            self.head_browser,
            self.head_desktop,
            self.list_browser,
            self.list_desktop,
            self.hint,
            self.ok,
            self.cancel,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Open,
    Cancel,
}

struct App {
    lang: Lang,
    remember_last: bool,
    history_enabled: bool,
    history_limit: usize,
    url: String,
    browsers: Vec<Browser>,
    rows: Vec<BrowserRow>,
    initial_row: usize,
    desktops: Vec<Desktop>,
    desktop_rows: RefCell<Vec<DesktopRow>>,
    start: Cell<Option<Guid>>,
    hwnd: Cell<HWND>,
    controls: Cell<Controls>,
    font: Cell<HFONT>,
    last_focus: Cell<HWND>,
    outcome: Cell<Option<Outcome>>,
    busy: Cell<bool>,
}

fn send(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT {
    // SAFETY: 自分の窓と子の窓にメッセージを送るだけ。
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }
}

fn current_selection(list: HWND) -> Option<usize> {
    usize::try_from(send(list, LB_GETCURSEL, 0, 0).0).ok()
}

fn fill_list<'a>(list: HWND, labels: impl Iterator<Item = &'a str>, selected: usize) {
    send(list, LB_RESETCONTENT, 0, 0);
    for label in labels {
        let text = HSTRING::from(label);
        send(list, LB_ADDSTRING, 0, text.as_ptr() as isize);
    }
    send(list, LB_SETCURSEL, selected, 0);
}

fn fill_desktops(app: &App) {
    let rows = app.desktop_rows.borrow();
    fill_list(
        app.controls.get().list_desktop,
        rows.iter().map(|r| r.label.as_str()),
        0,
    );
}

fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

/// 窓の字 (Windows の UI の字体) を DPI に合わせて作り、子の窓に付ける。
fn apply_font(app: &App, dpi: u32) {
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SAFETY: metrics は呼んでいる間だけ生きていればよい。古い字は付け替えた後で消す。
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

fn text_height(hwnd: HWND, font: HFONT) -> i32 {
    let mut tm = TEXTMETRICW::default();
    // SAFETY: DC は借りてすぐ返し、選んだ字も戻す。
    unsafe {
        let dc = GetDC(Some(hwnd));
        let old = SelectObject(dc, HGDIOBJ(font.0));
        let _ = GetTextMetricsW(dc, &mut tm);
        SelectObject(dc, old);
        ReleaseDC(Some(hwnd), dc);
    }
    tm.tmHeight
}

/// 子の窓を並べ、その DPI での窓の大きさを返す。
fn layout(app: &App, dpi: u32) -> (i32, i32) {
    let c = app.controls.get();
    let s = |v: i32| scale(v, dpi);
    let line = text_height(app.hwnd.get(), app.font.get()).max(s(16));
    let item = line + s(6);
    send(c.list_browser, LB_SETITEMHEIGHT, 0, item as isize);
    send(c.list_desktop, LB_SETITEMHEIGHT, 0, item as isize);

    let rows = app
        .rows
        .len()
        .max(app.desktop_rows.borrow().len())
        .clamp(4, 12) as i32;
    let margin = s(12);
    let gap = s(8);
    let client_w = s(760);
    let inner_w = client_w - 2 * margin;
    let right_w = (inner_w - gap) * 34 / 100;
    let left_w = inner_w - gap - right_w;
    let y_url = margin;
    let y_head = y_url + line + gap;
    let y_list = y_head + line + s(4);
    let list_h = rows * item + s(4);
    let y_hint = y_list + list_h + gap;
    let button_h = s(28);
    let button_w = s(96);
    let y_button = y_hint + line + gap;
    let client_h = y_button + button_h + margin;

    let place = |hwnd: HWND, x: i32, y: i32, w: i32, h: i32| {
        // SAFETY: 自分の子の窓を動かすだけ。
        let _ = unsafe { MoveWindow(hwnd, x, y, w, h, true) };
    };
    place(c.url, margin, y_url, inner_w, line);
    place(c.head_browser, margin, y_head, left_w, line);
    place(c.head_desktop, margin + left_w + gap, y_head, right_w, line);
    place(c.list_browser, margin, y_list, left_w, list_h);
    place(
        c.list_desktop,
        margin + left_w + gap,
        y_list,
        right_w,
        list_h,
    );
    place(c.hint, margin, y_hint, inner_w, line);
    place(
        c.ok,
        client_w - margin - 2 * button_w - gap,
        y_button,
        button_w,
        button_h,
    );
    place(
        c.cancel,
        client_w - margin - button_w,
        y_button,
        button_w,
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

/// カーソルのある画面の作業領域の中で、カーソルを中心に置く。
fn place_at_cursor(hwnd: HWND, width: i32, height: i32) {
    // SAFETY: カーソルと画面の大きさを読み、自分の窓を動かすだけ。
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

fn create_child(
    parent: HWND,
    instance: HINSTANCE,
    class: PCWSTR,
    text: &str,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    id: i32,
) -> windows::core::Result<HWND> {
    // SAFETY: 自分の窓の子を作るだけ。
    unsafe {
        CreateWindowExW(
            ex_style,
            class,
            &HSTRING::from(text),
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

fn create_window(app: &App) -> windows::core::Result<HWND> {
    // SAFETY: 窓の class を登録して窓を作る。App は窓より長く生きる (run の中で持つ)。
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let controls_init = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES,
        };
        let _ = InitCommonControlsEx(&controls_init);
        let (h_icon, h_icon_sm) = load_app_icons(instance);
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hIcon: h_icon,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as usize as *mut core::ffi::c_void),
            lpszClassName: w!("LinkPickerWindow"),
            hIconSm: h_icon_sm,
            ..Default::default()
        };
        RegisterClassExW(&class);

        // カーソルのある画面に作る (窓の DPI は作った所の画面で決まる)。
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let t = text::texts(app.lang);
        let hwnd = CreateWindowExW(
            EX_STYLE,
            w!("LinkPickerWindow"),
            &HSTRING::from(t.title),
            STYLE,
            point.x,
            point.y,
            1,
            1,
            None,
            None,
            Some(instance),
            Some(app as *const App as *const core::ffi::c_void),
        )?;
        app.hwnd.set(hwnd);

        let list_style =
            WINDOW_STYLE(LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32) | WS_VSCROLL | WS_TABSTOP;
        let label_style = WINDOW_STYLE(SS_NOPREFIX);
        let none = WINDOW_EX_STYLE(0);
        let controls = Controls {
            url: create_child(
                hwnd,
                instance,
                w!("STATIC"),
                &app.url,
                WINDOW_STYLE(SS_NOPREFIX | SS_ENDELLIPSIS),
                none,
                ID_URL,
            )?,
            head_browser: create_child(
                hwnd,
                instance,
                w!("STATIC"),
                t.head_browser,
                label_style,
                none,
                ID_HEAD_BROWSER,
            )?,
            head_desktop: create_child(
                hwnd,
                instance,
                w!("STATIC"),
                t.head_desktop,
                label_style,
                none,
                ID_HEAD_DESKTOP,
            )?,
            list_browser: create_child(
                hwnd,
                instance,
                w!("LISTBOX"),
                "",
                list_style,
                WS_EX_CLIENTEDGE,
                ID_LIST_BROWSER,
            )?,
            list_desktop: create_child(
                hwnd,
                instance,
                w!("LISTBOX"),
                "",
                list_style,
                WS_EX_CLIENTEDGE,
                ID_LIST_DESKTOP,
            )?,
            hint: create_child(
                hwnd,
                instance,
                w!("STATIC"),
                t.hint,
                label_style,
                none,
                ID_HINT,
            )?,
            ok: create_child(
                hwnd,
                instance,
                w!("BUTTON"),
                t.ok,
                WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                none,
                ID_OK,
            )?,
            cancel: create_child(
                hwnd,
                instance,
                w!("BUTTON"),
                t.cancel,
                WINDOW_STYLE(BS_PUSHBUTTON as u32),
                none,
                ID_CANCEL,
            )?,
        };
        app.controls.set(controls);
        app.last_focus.set(controls.list_browser);
        // 文字を打つ所が無いので IME を切る (数字のキーを IME に取られないように)。
        let _ = ImmAssociateContextEx(hwnd, HIMC::default(), IACE_CHILDREN);

        let dpi = GetDpiForWindow(hwnd).max(96);
        apply_font(app, dpi);
        fill_list(
            controls.list_browser,
            app.rows.iter().map(|r| r.label.as_str()),
            app.initial_row,
        );
        fill_desktops(app);
        let (width, height) = layout(app, dpi);
        place_at_cursor(hwnd, width, height);
        Ok(hwnd)
    }
}

fn finish(app: &App, outcome: Outcome) {
    app.outcome.set(Some(outcome));
    // SAFETY: この thread のメッセージの loop を抜けさせるだけ。
    unsafe { PostQuitMessage(0) };
}

/// フォーカスのある列の見出しに印を付ける (↑↓ と数字がどちらの列に効くかを見せる)。
fn mark_focused_column(app: &App, browser_column: bool) {
    let c = app.controls.get();
    let t = text::texts(app.lang);
    let (browser, desktop) = if browser_column {
        (
            format!("{FOCUS_MARK}{}", t.head_browser),
            t.head_desktop.to_string(),
        )
    } else {
        (
            t.head_browser.to_string(),
            format!("{FOCUS_MARK}{}", t.head_desktop),
        )
    };
    // SAFETY: 自分の子の窓の文を替えるだけ。
    unsafe {
        let _ = SetWindowTextW(c.head_browser, &HSTRING::from(browser));
        let _ = SetWindowTextW(c.head_desktop, &HSTRING::from(desktop));
    }
}

fn on_command(app: &App, wparam: WPARAM) {
    if app.busy.get() {
        return;
    }
    let id = (wparam.0 & 0xffff) as i32;
    let code = ((wparam.0 >> 16) & 0xffff) as u32;
    match id {
        ID_OK => finish(app, Outcome::Open),
        ID_CANCEL => finish(app, Outcome::Cancel),
        ID_LIST_BROWSER | ID_LIST_DESKTOP if code == LBN_DBLCLK => finish(app, Outcome::Open),
        ID_LIST_BROWSER | ID_LIST_DESKTOP if code == LBN_SETFOCUS => {
            mark_focused_column(app, id == ID_LIST_BROWSER);
        }
        _ => {}
    }
}

fn on_activate(app: &App, wparam: WPARAM) {
    let hwnd = app.hwnd.get();
    // SAFETY: 自分の窓の z 順とフォーカスを変えるだけ。
    unsafe {
        if (wparam.0 & 0xffff) as u32 == WA_INACTIVE {
            let focus = GetFocus();
            if !focus.is_invalid() {
                app.last_focus.set(focus);
            }
            // ほかの窓へ移ったら、手前に居座らない。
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
            let _ = SetFocus(Some(app.last_focus.get()));
        }
    }
}

fn on_dpi_changed(app: &App, wparam: WPARAM, lparam: LPARAM) {
    let dpi = (wparam.0 & 0xffff) as u32;
    // SAFETY: lparam は WM_DPICHANGED が渡す、勧める窓の位置。
    let suggested = unsafe { *(lparam.0 as *const RECT) };
    apply_font(app, dpi);
    layout(app, dpi);
    // 勧められた位置と大きさをそのまま使う (画面の境で行ったり来たりしないように)。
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
        match msg {
            WM_COMMAND => {
                on_command(app, wparam);
                LRESULT(0)
            }
            DM_GETDEFID => LRESULT(((DC_HASDEFID as isize) << 16) | ID_OK as isize),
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
                    finish(app, Outcome::Cancel);
                }
                LRESULT(0)
            }
            WM_DESTROY => LRESULT(0),
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// 数字と ←→ を見る。扱ったら true。
fn handle_key(app: &App, msg: &MSG) -> bool {
    let c = app.controls.get();
    // SAFETY: フォーカスとキーの状態を読むだけ。
    let (focus, modified) = unsafe {
        (
            GetFocus(),
            GetKeyState(VK_CONTROL.0 as i32) < 0 || GetKeyState(VK_MENU.0 as i32) < 0,
        )
    };
    let in_browsers = focus == c.list_browser;
    let in_desktops = focus == c.list_desktop;
    if !(in_browsers || in_desktops) || modified {
        return false;
    }
    let vk = msg.wParam.0 as u16;
    let digit = match vk {
        0x31..=0x39 => Some(u32::from(vk - 0x30)),
        v if (VK_NUMPAD1.0..=VK_NUMPAD9.0).contains(&v) => Some(u32::from(v - VK_NUMPAD1.0 + 1)),
        _ => None,
    };
    if let Some(digit) = digit {
        let index = if in_browsers {
            row_for_digit(app.rows.len(), digit)
        } else {
            desktop_row_for_digit(&app.desktop_rows.borrow(), &app.desktops, digit)
        };
        if let Some(index) = index {
            send(focus, LB_SETCURSEL, index, 0);
        }
        return true;
    }
    let target = if vk == VK_LEFT.0 {
        c.list_browser
    } else if vk == VK_RIGHT.0 {
        c.list_desktop
    } else {
        return false;
    };
    // SAFETY: 自分の子の窓にフォーカスを移すだけ。
    let _ = unsafe { SetFocus(Some(target)) };
    true
}

fn message_loop(app: &App) {
    let mut msg = MSG::default();
    // SAFETY: この thread のメッセージを取り出して配るだけ。
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if msg.message == WM_KEYDOWN && handle_key(app, &msg) {
                continue;
            }
            if IsDialogMessageW(app.hwnd.get(), &msg).as_bool() {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn open_selected(app: &App, vdm: Option<&Vdm>) -> Result<(), String> {
    let c = app.controls.get();
    let row_index = current_selection(c.list_browser).unwrap_or(app.initial_row);
    let desktop_index = current_selection(c.list_desktop).unwrap_or(0);
    let row = &app.rows[row_index];
    let browser = &app.browsers[row.browser];
    let profile = row.profile.map(|i| &browser.profiles[i]);
    let desktop_row = app.desktop_rows.borrow()[desktop_index].clone();
    let target = if desktop_row.is_current {
        None
    } else {
        desktop_row.desktop.map(|i| &app.desktops[i])
    };
    open::open(&Request {
        lang: app.lang,
        picker: app.hwnd.get(),
        url: &app.url,
        browser,
        profile,
        target,
        desktops: &app.desktops,
        start: app.start.get(),
        vdm,
    })?;
    if app.remember_last {
        inventory::save_state(&choice_for(row, &app.browsers));
    }
    if app.history_enabled {
        let desktop_name = target.map(|d| d.label(app.lang)).or_else(|| {
            app.start
                .get()
                .and_then(|id| app.desktops.iter().find(|d| d.id == id))
                .map(|d| d.label(app.lang))
        });
        let browser_label = match profile {
            Some(p) => format!("{} · {}", browser.name, p.name),
            None => browser.name.clone(),
        };
        history_store::record_entry(
            HistoryEntry {
                opened_at: history_store::now_utc_rfc3339(),
                url: app.url.clone(),
                browser_id: row.id.clone(),
                browser_exe: browser.exe.clone(),
                profile: profile.map(|p| p.dir.clone()),
                browser_label,
                desktop_name,
            },
            app.history_limit,
        );
    }
    Ok(())
}

/// 選ぶ窓を出して開く。終了コードを返す。`prefs` の並び・隠す行・控えを効かせる。
pub fn run(url: String, lang: Lang, prefs: &Prefs) -> i32 {
    let _com = Com::init();
    let browsers = inventory::browsers();
    if browsers.is_empty() {
        console::message_box(None, text::no_browsers(lang), true);
        return 1;
    }
    let rows = browser_rows(&browsers, &prefs.order, &prefs.hidden);
    let last = if prefs.remember_last {
        inventory::load_state()
    } else {
        None
    };
    let initial = initial_row(&rows, &browsers, last.as_ref());
    let desktops = reg::desktops();
    let registry_current = reg::current_desktop();
    let vdm = Vdm::new();
    let app = App {
        lang,
        remember_last: prefs.remember_last,
        history_enabled: prefs.history,
        history_limit: prefs.history_limit,
        url,
        desktop_rows: RefCell::new(desktop_rows(&desktops, registry_current, lang)),
        browsers,
        rows,
        initial_row: initial,
        desktops,
        start: Cell::new(registry_current),
        hwnd: Cell::new(HWND::default()),
        controls: Cell::new(Controls::default()),
        font: Cell::new(HFONT::default()),
        last_focus: Cell::new(HWND::default()),
        outcome: Cell::new(None),
        busy: Cell::new(false),
    };
    let hwnd = match create_window(&app) {
        Ok(hwnd) => hwnd,
        Err(e) => {
            console::message_box(None, &text::window_failed(lang, &e.to_string()), true);
            return 1;
        }
    };
    // SAFETY: 作った自分の窓を見せて前に出すだけ。
    unsafe {
        // プロセスで初めての ShowWindow は、起こした側の STARTUPINFO (最小化・隠すなど) に替えられうるので、
        // 見えていなければもう一度出す。
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
    }
    force_foreground(hwnd);
    // SAFETY: 自分の子の窓にフォーカスを置き、フォーカスの枠を見せるだけ。
    unsafe {
        let _ = SetFocus(Some(app.controls.get().list_browser));
        send(
            hwnd,
            WM_CHANGEUISTATE,
            ((UISF_HIDEFOCUS as usize) << 16) | UIS_CLEAR as usize,
            0,
        );
    }
    mark_focused_column(&app, true);

    // 新しい窓は今の desktop に出るので、選ぶ窓の desktop が今の desktop。
    if let Some(id) = vdm.as_ref().and_then(|v| v.desktop_of(hwnd))
        && Some(id) != registry_current
    {
        app.start.set(Some(id));
        *app.desktop_rows.borrow_mut() = desktop_rows(&app.desktops, Some(id), app.lang);
        fill_desktops(&app);
    }

    loop {
        app.outcome.set(None);
        message_loop(&app);
        if app.outcome.get() != Some(Outcome::Open) {
            break;
        }
        app.busy.set(true);
        let result = open_selected(&app, vdm.as_ref());
        app.busy.set(false);
        match result {
            Ok(()) => break,
            Err(message) => console::message_box(Some(hwnd), &message, true),
        }
    }
    // SAFETY: 自分の窓を閉じる。
    let _ = unsafe { DestroyWindow(hwnd) };
    0
}
