//! 選ぶ窓。Win32 + Windows 11 DWM + Direct2D / DirectWrite / WIC で描画する。
//!
//! キー: ↑↓・Home/End・PageUp/PageDown で選ぶ、Tab・←→ で列を移る、数字で行を選ぶ
//! (ブラウザの列は並びの番号、desktop の列は desktop の番号)、Enter・ダブルクリックで開く、Esc でやめる。

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, EndPaint, GetMonitorInfoW, HBRUSH, InvalidateRect,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, PAINTSTRUCT, ScreenToClient,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::Ime::{HIMC, IACE_CHILDREN, ImmAssociateContextEx};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetDoubleClickTime, GetKeyState, GetLastInputInfo, LASTINPUTINFO, ReleaseCapture, SetCapture,
    SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_CONTROL, VK_DOWN, VK_END, VK_ESCAPE,
    VK_HOME, VK_LEFT, VK_MENU, VK_NEXT, VK_NUMPAD1, VK_NUMPAD9, VK_PRIOR, VK_RETURN, VK_RIGHT,
    VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW,
    DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetClientRect, GetCursorPos, GetMessageTime,
    GetMessageW, GetWindowLongPtrW, HTCLIENT, HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW, IDC_HAND,
    IsIconic, IsWindowVisible, IsZoomed, LoadCursorW, MSG, PostQuitMessage, RegisterClassExW,
    SW_RESTORE, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetCursor,
    SetCursorPos, SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, WA_INACTIVE,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_ACTIVATE, WM_CAPTURECHANGED, WM_CLOSE, WM_DESTROY,
    WM_DPICHANGED, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCREATE, WM_PAINT, WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE,
    WNDCLASSEXW, WS_CAPTION, WS_CLIPCHILDREN, WS_EX_TOPMOST, WS_OVERLAPPED, WS_SYSMENU,
};
use windows::core::{HSTRING, w};

use super::console;
use super::history_store;
use super::icon::load_app_icons;
use super::inventory;
use super::open::{self, Request, force_foreground};
use super::picker_ui::{
    BROWSER_ROW_H, Column, DESKTOP_ROW_H, HitTarget, Layout, ROW_GAP, Renderer, ViewState,
};
use super::profile_icon::{IconLoader, WM_APP_ICONS_READY};
use super::reg;
use super::theme::{Palette, ThemeMode, apply_dwm_theme, detect_theme, is_theme_change_lparam};
use super::vdesk::{Com, Vdm};
use crate::browser::Browser;
use crate::desktop::{Desktop, Guid};
use crate::history::HistoryEntry;
use crate::model::{
    BrowserRow, DesktopRow, browser_rows, choice_for, desktop_row_for_digit, desktop_rows,
    initial_row, row_for_digit,
};
use crate::picker_fmt::{clamp_scroll, ensure_row_visible, list_content_height};
use crate::placement::{self, Point, PressGuard, Rect};
use crate::settings::file::Prefs;
use crate::text::Lang;
use crate::text::picker as text;

const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_CLIPCHILDREN.0);
const EX_STYLE: WINDOW_EX_STYLE = WINDOW_EX_STYLE(WS_EX_TOPMOST.0);
const WHEEL_STEP_DIP: f32 = 38.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Open,
    Cancel,
}

struct UiState {
    focused: Column,
    selected_browser: usize,
    selected_desktop: usize,
    browser_scroll: f32,
    desktop_scroll: f32,
    hovered: Option<HitTarget>,
    pressed: Option<HitTarget>,
    tracking_mouse: bool,
    theme_mode: ThemeMode,
    palette: Palette,
    layout: Layout,
}

struct App {
    lang: Lang,
    remember_last: bool,
    open_button_at_cursor: bool,
    history_enabled: bool,
    history_limit: usize,
    url: String,
    browsers: Vec<Browser>,
    rows: Vec<BrowserRow>,
    desktops: Vec<Desktop>,
    desktop_rows: RefCell<Vec<DesktopRow>>,
    start: Cell<Option<Guid>>,
    hwnd: Cell<HWND>,
    dpi: Cell<u32>,
    ui: RefCell<UiState>,
    renderer: RefCell<Renderer>,
    icon_loader: RefCell<Option<IconLoader>>,
    outcome: Cell<Option<Outcome>>,
    busy: Cell<bool>,
    /// 出たばかりの窓のボタンの守り (`open_button_at_cursor` のとき、窓を出す直前に入れる)。
    guard: Cell<Option<PressGuard>>,
}

fn invalidate(app: &App) {
    let hwnd = app.hwnd.get();
    if !hwnd.is_invalid() {
        // SAFETY: 自分の窓の再描画を要求するだけ。
        let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
    }
}

fn dip_from_px(px: i32, dpi: u32) -> f32 {
    px as f32 * 96.0 / dpi.max(96) as f32
}

fn px_from_dip(dip: f32, dpi: u32) -> i32 {
    (dip * dpi.max(96) as f32 / 96.0).round() as i32
}

fn unpack_xy(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam.0 & 0xffff) as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
    (x, y)
}

fn cursor_monitor_work_area() -> (Point, Rect) {
    // SAFETY: カーソル位置とモニタの作業領域を読むだけ。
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
                left: 0,
                top: 0,
                right: 1280,
                bottom: 800,
            }
        };
        (
            Point {
                x: point.x,
                y: point.y,
            },
            Rect {
                left: work.left,
                top: work.top,
                right: work.right,
                bottom: work.bottom,
            },
        )
    }
}

/// カーソルのある画面の作業領域 `work` の中に置く。`ok` (窓の左上からの「開く」) があれば「開く」を、無ければ窓の真ん中を、
/// カーソルに合わせる。
fn place_at_cursor(
    hwnd: HWND,
    cursor: Point,
    work: Rect,
    (width, height): (i32, i32),
    ok: Option<Rect>,
) {
    let at = match ok {
        Some(ok) => placement::button_at_cursor(cursor, work, width, height, ok),
        None => placement::centered(cursor, work, width, height),
    };
    // SAFETY: 自分の窓を動かすだけ。
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            at.x,
            at.y,
            width,
            height,
            SWP_NOACTIVATE,
        );
    }
}

/// 「開く」の矩形 (クライアントの左上からの px)。
fn ok_button(app: &App) -> Rect {
    let ok = app.ui.borrow().layout.btn_ok;
    Rect::inside_dip((ok.left, ok.top, ok.right, ok.bottom), app.dpi.get())
}

/// カーソルが「開く」の上に無ければ、上へ動かす (窓が左上へ広がる場所の無い所では、「開く」がカーソルから外れる)。
fn put_cursor_on_ok(app: &App) {
    // 並びのずれた画面の間を越えると 1 度では届かないことがあるので、着いたかを見てもう 1 度だけ動かす。
    for _ in 0..2 {
        let mut client = POINT::default();
        let mut cursor = POINT::default();
        // SAFETY: 自分の窓とカーソルの位置を読むだけ。
        let read = unsafe {
            ClientToScreen(app.hwnd.get(), &mut client).as_bool()
                && GetCursorPos(&mut cursor).is_ok()
        };
        if !read {
            return;
        }
        let ok = ok_button(app).offset(Point {
            x: client.x,
            y: client.y,
        });
        let cursor = Point {
            x: cursor.x,
            y: cursor.y,
        };
        let Some(to) = placement::cursor_to(cursor, ok) else {
            return;
        };
        // SAFETY: カーソルを自分の窓の上へ動かすだけ。
        let _ = unsafe { SetCursorPos(to.x, to.y) };
    }
}

/// クライアントの大きさに合う窓の大きさと、窓の左上から見たクライアントの左上 (px)。
fn window_for_client(client_w_dip: f32, client_h_dip: f32, dpi: u32) -> (i32, i32, Point) {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: px_from_dip(client_w_dip, dpi),
        bottom: px_from_dip(client_h_dip, dpi),
    };
    // SAFETY: rect は呼んでいる間だけ生きていればよい。
    let _ = unsafe { AdjustWindowRectExForDpi(&mut rect, STYLE, false, EX_STYLE, dpi) };
    let client = Point {
        x: -rect.left,
        y: -rect.top,
    };
    (rect.right - rect.left, rect.bottom - rect.top, client)
}

fn create_window(app: &App) -> windows::core::Result<HWND> {
    // SAFETY: 窓の class を登録して窓を作る。App は窓より長く生きる (run の中で持つ)。
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let (h_icon, h_icon_sm) = load_app_icons(instance);
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hIcon: h_icon,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH::default(),
            lpszClassName: w!("LinkPickerWindow"),
            hIconSm: h_icon_sm,
            ..Default::default()
        };
        RegisterClassExW(&class);

        let (cursor, work) = cursor_monitor_work_area();
        let t = text::texts(app.lang);
        // 窓の DPI は、大半が載っている画面のものになる。題のある窓は幅の下限 (96 DPI で 136 px) まで広げられるので、カーソルの所に
        // 作ると、画面の右の端の近くでは隣の画面の DPI になる。作業領域の左上に作れば、カーソルのある画面に収まる。
        let hwnd = CreateWindowExW(
            EX_STYLE,
            w!("LinkPickerWindow"),
            &HSTRING::from(t.title),
            STYLE,
            work.left,
            work.top,
            1,
            1,
            None,
            None,
            Some(instance),
            Some(app as *const App as *const core::ffi::c_void),
        )?;
        app.hwnd.set(hwnd);

        // 文字を打つ所が無いので IME を切る (数字のキーを IME に取られないように)。
        let _ = ImmAssociateContextEx(hwnd, HIMC::default(), IACE_CHILDREN);

        let dpi = GetDpiForWindow(hwnd).max(96);
        app.dpi.set(dpi);

        let work_w_dip = dip_from_px(work.right - work.left, dpi);
        let work_h_dip = dip_from_px(work.bottom - work.top, dpi);
        let (client_w_dip, client_h_dip) = Layout::preferred_client_size(
            app.rows.len(),
            app.desktop_rows.borrow().len(),
            work_w_dip,
            work_h_dip,
        );
        {
            let mut ui = app.ui.borrow_mut();
            ui.layout = Layout::compute(client_w_dip, client_h_dip);
            let viewport_h = ui.layout.left_list.bottom - ui.layout.left_list.top;
            ui.browser_scroll = ensure_row_visible(
                0.0,
                ui.selected_browser,
                BROWSER_ROW_H,
                ROW_GAP,
                viewport_h,
                app.rows.len(),
            );
            apply_dwm_theme(hwnd, ui.theme_mode, &ui.palette);
        }

        let (width, height, client) = window_for_client(client_w_dip, client_h_dip, dpi);
        let ok = app
            .open_button_at_cursor
            .then(|| ok_button(app).offset(client));
        place_at_cursor(hwnd, cursor, work, (width, height), ok);
        if app.open_button_at_cursor {
            put_cursor_on_ok(app);
        }
        Ok(hwnd)
    }
}

fn finish(app: &App, outcome: Outcome) {
    app.outcome.set(Some(outcome));
    // SAFETY: この thread のメッセージの loop を抜けさせるだけ。
    unsafe { PostQuitMessage(0) };
}

fn sync_layout_to_client(app: &App) {
    let hwnd = app.hwnd.get();
    let mut rc = RECT::default();
    // SAFETY: 自分の窓のクライアント領域を読むだけ。
    if unsafe { GetClientRect(hwnd, &mut rc) }.is_err() {
        return;
    }
    let dpi = app.dpi.get().max(96);
    let phys_w = (rc.right - rc.left).max(0) as u32;
    let phys_h = (rc.bottom - rc.top).max(0) as u32;
    let client_w = dip_from_px(phys_w as i32, dpi);
    let client_h = dip_from_px(phys_h as i32, dpi);
    {
        let mut ui = app.ui.borrow_mut();
        ui.layout = Layout::compute(client_w, client_h);
        let b_vh = ui.layout.left_list.bottom - ui.layout.left_list.top;
        let d_vh = ui.layout.right_list.bottom - ui.layout.right_list.top;
        ui.browser_scroll = clamp_scroll(
            ui.browser_scroll,
            list_content_height(app.rows.len(), BROWSER_ROW_H, ROW_GAP),
            b_vh,
        );
        ui.desktop_scroll = clamp_scroll(
            ui.desktop_scroll,
            list_content_height(app.desktop_rows.borrow().len(), DESKTOP_ROW_H, ROW_GAP),
            d_vh,
        );
    }
    app.renderer.borrow_mut().resize(phys_w, phys_h, dpi);
}

fn on_paint(app: &App) {
    let hwnd = app.hwnd.get();
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: BeginPaint と EndPaint を対にして呼び、その間で Direct2D 描画する。
    unsafe {
        let _ = BeginPaint(hwnd, &mut ps);
    }
    let mut rc = RECT::default();
    // SAFETY: 自分の窓のクライアント領域を読むだけ。
    let _ = unsafe { GetClientRect(hwnd, &mut rc) };
    let phys_w = (rc.right - rc.left).max(0) as u32;
    let phys_h = (rc.bottom - rc.top).max(0) as u32;
    let dpi = app.dpi.get().max(96);

    let desktop_rows = app.desktop_rows.borrow();
    let ui = app.ui.borrow();
    let state = ViewState {
        lang: app.lang,
        url: &app.url,
        browsers: &app.browsers,
        rows: &app.rows,
        desktops: &app.desktops,
        desktop_rows: &desktop_rows,
        focused: ui.focused,
        selected_browser: ui.selected_browser,
        selected_desktop: ui.selected_desktop,
        browser_scroll: ui.browser_scroll,
        desktop_scroll: ui.desktop_scroll,
        hovered: ui.hovered,
        pressed: ui.pressed,
        mode: ui.theme_mode,
        palette: ui.palette,
    };
    let need_recreate = app
        .renderer
        .borrow_mut()
        .paint(hwnd, phys_w, phys_h, dpi, &ui.layout, &state)
        .unwrap_or(false);
    drop(ui);
    drop(desktop_rows);

    // SAFETY: BeginPaint と対の EndPaint。
    unsafe {
        let _ = EndPaint(hwnd, &ps);
    }
    if need_recreate {
        invalidate(app);
    }
}

fn on_activate(app: &App, wparam: WPARAM) {
    let hwnd = app.hwnd.get();
    // SAFETY: 自分の窓の z 順とフォーカスを変えるだけ。
    unsafe {
        if (wparam.0 & 0xffff) as u32 == WA_INACTIVE {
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
            let _ = SetFocus(Some(hwnd));
        }
    }
}

fn on_dpi_changed(app: &App, wparam: WPARAM, lparam: LPARAM) {
    let dpi = ((wparam.0 & 0xffff) as u32).max(96);
    app.dpi.set(dpi);
    // SAFETY: lparam は WM_DPICHANGED が渡す、勧める窓の位置。
    let suggested = unsafe { *(lparam.0 as *const RECT) };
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
    sync_layout_to_client(app);
    invalidate(app);
}

fn on_setting_change(app: &App, lparam: LPARAM) {
    if !is_theme_change_lparam(lparam) {
        return;
    }
    let mode = detect_theme();
    let palette = Palette::for_mode(mode);
    let changed = {
        let mut ui = app.ui.borrow_mut();
        if ui.theme_mode == mode {
            false
        } else {
            ui.theme_mode = mode;
            ui.palette = palette;
            true
        }
    };
    if changed {
        apply_dwm_theme(app.hwnd.get(), mode, &palette);
        invalidate(app);
    }
}

fn on_icons_ready(app: &App) {
    let loaded = app.icon_loader.borrow().as_ref().and_then(IconLoader::take);
    if let Some(icons) = loaded {
        app.renderer.borrow_mut().set_decoded_icons(icons);
        invalidate(app);
    }
}

fn hit_at_lparam(app: &App, lparam: LPARAM) -> Option<HitTarget> {
    let (px, py) = unpack_xy(lparam);
    let dpi = app.dpi.get();
    let x = dip_from_px(px, dpi);
    let y = dip_from_px(py, dpi);
    let ui = app.ui.borrow();
    ui.layout.hit_test(
        x,
        y,
        ui.browser_scroll,
        ui.desktop_scroll,
        app.rows.len(),
        app.desktop_rows.borrow().len(),
    )
}

fn on_mouse_move(app: &App, lparam: LPARAM) {
    if app.busy.get() {
        return;
    }
    let hit = hit_at_lparam(app, lparam);
    let need_track = {
        let mut ui = app.ui.borrow_mut();
        let track = !ui.tracking_mouse;
        if track {
            ui.tracking_mouse = true;
        }
        let changed = ui.hovered != hit;
        ui.hovered = hit;
        (track, changed)
    };
    if need_track.0 {
        let mut tme = TRACKMOUSEEVENT {
            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: app.hwnd.get(),
            dwHoverTime: 0,
        };
        // SAFETY: 自分の窓の WM_MOUSELEAVE 通知を登録するだけ。
        let _ = unsafe { TrackMouseEvent(&mut tme) };
    }
    if need_track.1 {
        // WM_SETCURSOR はこのメッセージの前に、前の hover のまま来る。窓がカーソルの下に出たときは、カーソルを動かすまで
        // 次が来ないので、ここでも形を合わせる。
        set_cursor_shape(app);
        invalidate(app);
    }
}

fn on_mouse_leave(app: &App) {
    let changed = {
        let mut ui = app.ui.borrow_mut();
        ui.tracking_mouse = false;
        ui.hovered.take().is_some()
    };
    if changed {
        invalidate(app);
    }
}

fn on_lbutton_down(app: &App, lparam: LPARAM) {
    if app.busy.get() {
        return;
    }
    let Some(hit) = hit_at_lparam(app, lparam) else {
        return;
    };
    match hit {
        HitTarget::OkButton | HitTarget::CancelButton => {
            // 押した時刻はメッセージから取る (窓を出している間に押されて、待っていたものもある)。
            // SAFETY: 今扱っているメッセージの時刻を読むだけ。
            let pressed = unsafe { GetMessageTime() } as u32;
            if app.guard.get().is_some_and(|g| g.ignores(pressed)) {
                return;
            }
            app.ui.borrow_mut().pressed = Some(hit);
            // SAFETY: ボタン押下中のマウスキャプチャを取るだけ。
            unsafe {
                let _ = SetCapture(app.hwnd.get());
            }
            invalidate(app);
        }
        HitTarget::BrowserRow(i) => {
            let mut ui = app.ui.borrow_mut();
            ui.focused = Column::Browser;
            ui.selected_browser = i;
            let vh = ui.layout.left_list.bottom - ui.layout.left_list.top;
            ui.browser_scroll = ensure_row_visible(
                ui.browser_scroll,
                i,
                BROWSER_ROW_H,
                ROW_GAP,
                vh,
                app.rows.len(),
            );
            drop(ui);
            invalidate(app);
        }
        HitTarget::DesktopRow(i) => {
            let mut ui = app.ui.borrow_mut();
            ui.focused = Column::Desktop;
            ui.selected_desktop = i;
            let vh = ui.layout.right_list.bottom - ui.layout.right_list.top;
            ui.desktop_scroll = ensure_row_visible(
                ui.desktop_scroll,
                i,
                DESKTOP_ROW_H,
                ROW_GAP,
                vh,
                app.desktop_rows.borrow().len(),
            );
            drop(ui);
            invalidate(app);
        }
    }
}

fn on_lbutton_up(app: &App, lparam: LPARAM) {
    if app.busy.get() {
        return;
    }
    let pressed = app.ui.borrow_mut().pressed.take();
    if let Some(btn) = pressed {
        // SAFETY: SetCapture で取ったキャプチャを放すだけ。
        let _ = unsafe { ReleaseCapture() };
        let hit = hit_at_lparam(app, lparam);
        invalidate(app);
        if hit == Some(btn) {
            match btn {
                HitTarget::OkButton => finish(app, Outcome::Open),
                HitTarget::CancelButton => finish(app, Outcome::Cancel),
                _ => {}
            }
        }
    }
}

fn on_lbutton_dblclk(app: &App, lparam: LPARAM) {
    if app.busy.get() {
        return;
    }
    match hit_at_lparam(app, lparam) {
        Some(HitTarget::BrowserRow(i)) => {
            {
                let mut ui = app.ui.borrow_mut();
                ui.focused = Column::Browser;
                ui.selected_browser = i;
            }
            invalidate(app);
            finish(app, Outcome::Open);
        }
        Some(HitTarget::DesktopRow(i)) => {
            {
                let mut ui = app.ui.borrow_mut();
                ui.focused = Column::Desktop;
                ui.selected_desktop = i;
            }
            invalidate(app);
            finish(app, Outcome::Open);
        }
        // ボタンでは、続けて押した 2 打目もふつうの押し下げ (1 打目は守りが捨てているかもしれない)。
        Some(HitTarget::OkButton | HitTarget::CancelButton) => on_lbutton_down(app, lparam),
        None => {}
    }
}

fn on_mouse_wheel(app: &App, wparam: WPARAM, lparam: LPARAM) {
    if app.busy.get() {
        return;
    }
    let delta = ((wparam.0 >> 16) as i16) as f32;
    if delta == 0.0 {
        return;
    }
    let (sx, sy) = unpack_xy(lparam);
    let mut pt = POINT { x: sx, y: sy };
    // SAFETY: スクリーン座標を自分の窓のクライアント座標へ変換するだけ。
    let _ = unsafe { ScreenToClient(app.hwnd.get(), &mut pt) };
    let dpi = app.dpi.get();
    let x = dip_from_px(pt.x, dpi);
    let y = dip_from_px(pt.y, dpi);
    let step = -(delta / 120.0) * WHEEL_STEP_DIP;

    let changed = {
        let mut ui = app.ui.borrow_mut();
        let col = ui.layout.column_at(x, y).unwrap_or(ui.focused);
        match col {
            Column::Browser => {
                let vh = ui.layout.left_list.bottom - ui.layout.left_list.top;
                let content_h = list_content_height(app.rows.len(), BROWSER_ROW_H, ROW_GAP);
                let next = clamp_scroll(ui.browser_scroll + step, content_h, vh);
                let diff = (next - ui.browser_scroll).abs() > 0.01;
                ui.browser_scroll = next;
                diff
            }
            Column::Desktop => {
                let vh = ui.layout.right_list.bottom - ui.layout.right_list.top;
                let content_h =
                    list_content_height(app.desktop_rows.borrow().len(), DESKTOP_ROW_H, ROW_GAP);
                let next = clamp_scroll(ui.desktop_scroll + step, content_h, vh);
                let diff = (next - ui.desktop_scroll).abs() > 0.01;
                ui.desktop_scroll = next;
                diff
            }
        }
    };
    if changed {
        invalidate(app);
    }
}

fn on_set_cursor(app: &App, lparam: LPARAM) -> bool {
    (lparam.0 & 0xffff) as u32 == HTCLIENT && set_cursor_shape(app)
}

/// カーソルの形を、下にある物に合わせる (押せる物なら手)。
fn set_cursor_shape(app: &App) -> bool {
    let cursor_id = if app.ui.borrow().hovered.is_some() {
        IDC_HAND
    } else {
        IDC_ARROW
    };
    // SAFETY: システム標準カーソルを設定するだけ。
    if let Ok(cursor) = unsafe { LoadCursorW(None, cursor_id) } {
        unsafe {
            SetCursor(Some(cursor));
        }
        return true;
    }
    false
}

fn move_selection(app: &App, delta: isize) {
    let mut ui = app.ui.borrow_mut();
    match ui.focused {
        Column::Browser => {
            if app.rows.is_empty() {
                return;
            }
            let max = (app.rows.len() - 1) as isize;
            let next = (ui.selected_browser as isize + delta).clamp(0, max) as usize;
            ui.selected_browser = next;
            let vh = ui.layout.left_list.bottom - ui.layout.left_list.top;
            ui.browser_scroll = ensure_row_visible(
                ui.browser_scroll,
                next,
                BROWSER_ROW_H,
                ROW_GAP,
                vh,
                app.rows.len(),
            );
        }
        Column::Desktop => {
            let len = app.desktop_rows.borrow().len();
            if len == 0 {
                return;
            }
            let max = (len - 1) as isize;
            let next = (ui.selected_desktop as isize + delta).clamp(0, max) as usize;
            ui.selected_desktop = next;
            let vh = ui.layout.right_list.bottom - ui.layout.right_list.top;
            ui.desktop_scroll =
                ensure_row_visible(ui.desktop_scroll, next, DESKTOP_ROW_H, ROW_GAP, vh, len);
        }
    }
    drop(ui);
    invalidate(app);
}

fn jump_selection(app: &App, to_end: bool) {
    let mut ui = app.ui.borrow_mut();
    match ui.focused {
        Column::Browser => {
            if app.rows.is_empty() {
                return;
            }
            let next = if to_end { app.rows.len() - 1 } else { 0 };
            ui.selected_browser = next;
            let vh = ui.layout.left_list.bottom - ui.layout.left_list.top;
            ui.browser_scroll = ensure_row_visible(
                ui.browser_scroll,
                next,
                BROWSER_ROW_H,
                ROW_GAP,
                vh,
                app.rows.len(),
            );
        }
        Column::Desktop => {
            let len = app.desktop_rows.borrow().len();
            if len == 0 {
                return;
            }
            let next = if to_end { len - 1 } else { 0 };
            ui.selected_desktop = next;
            let vh = ui.layout.right_list.bottom - ui.layout.right_list.top;
            ui.desktop_scroll =
                ensure_row_visible(ui.desktop_scroll, next, DESKTOP_ROW_H, ROW_GAP, vh, len);
        }
    }
    drop(ui);
    invalidate(app);
}

fn on_key_down(app: &App, wparam: WPARAM) {
    if app.busy.get() {
        return;
    }
    // SAFETY: 修飾キーの状態を読むだけ。
    let modified =
        unsafe { GetKeyState(VK_CONTROL.0 as i32) < 0 || GetKeyState(VK_MENU.0 as i32) < 0 };
    if modified {
        return;
    }
    let vk = wparam.0 as u16;
    match vk {
        v if v == VK_RETURN.0 => finish(app, Outcome::Open),
        v if v == VK_ESCAPE.0 => finish(app, Outcome::Cancel),
        v if v == VK_UP.0 => move_selection(app, -1),
        v if v == VK_DOWN.0 => move_selection(app, 1),
        v if v == VK_PRIOR.0 => move_selection(app, -4),
        v if v == VK_NEXT.0 => move_selection(app, 4),
        v if v == VK_HOME.0 => jump_selection(app, false),
        v if v == VK_END.0 => jump_selection(app, true),
        v if v == VK_TAB.0 => {
            {
                let mut ui = app.ui.borrow_mut();
                ui.focused = match ui.focused {
                    Column::Browser => Column::Desktop,
                    Column::Desktop => Column::Browser,
                };
            }
            invalidate(app);
        }
        v if v == VK_LEFT.0 => {
            app.ui.borrow_mut().focused = Column::Browser;
            invalidate(app);
        }
        v if v == VK_RIGHT.0 => {
            app.ui.borrow_mut().focused = Column::Desktop;
            invalidate(app);
        }
        0x31..=0x39 => select_by_digit(app, u32::from(vk - 0x30)),
        v if (VK_NUMPAD1.0..=VK_NUMPAD9.0).contains(&v) => {
            select_by_digit(app, u32::from(v - VK_NUMPAD1.0 + 1));
        }
        _ => {}
    }
}

fn select_by_digit(app: &App, digit: u32) {
    let focused = app.ui.borrow().focused;
    match focused {
        Column::Browser => {
            if let Some(index) = row_for_digit(app.rows.len(), digit) {
                let mut ui = app.ui.borrow_mut();
                ui.selected_browser = index;
                let vh = ui.layout.left_list.bottom - ui.layout.left_list.top;
                ui.browser_scroll = ensure_row_visible(
                    ui.browser_scroll,
                    index,
                    BROWSER_ROW_H,
                    ROW_GAP,
                    vh,
                    app.rows.len(),
                );
                drop(ui);
                invalidate(app);
            }
        }
        Column::Desktop => {
            let desktop_rows = app.desktop_rows.borrow();
            if let Some(index) = desktop_row_for_digit(&desktop_rows, &app.desktops, digit) {
                let len = desktop_rows.len();
                drop(desktop_rows);
                let mut ui = app.ui.borrow_mut();
                ui.selected_desktop = index;
                let vh = ui.layout.right_list.bottom - ui.layout.right_list.top;
                ui.desktop_scroll =
                    ensure_row_visible(ui.desktop_scroll, index, DESKTOP_ROW_H, ROW_GAP, vh, len);
                drop(ui);
                invalidate(app);
            }
        }
    }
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
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                on_paint(app);
                LRESULT(0)
            }
            WM_SIZE => {
                sync_layout_to_client(app);
                invalidate(app);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                on_dpi_changed(app, wparam, lparam);
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                on_setting_change(app, lparam);
                LRESULT(0)
            }
            WM_APP_ICONS_READY => {
                on_icons_ready(app);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                on_mouse_move(app, lparam);
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                on_mouse_leave(app);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                on_lbutton_down(app, lparam);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                on_lbutton_up(app, lparam);
                LRESULT(0)
            }
            WM_LBUTTONDBLCLK => {
                on_lbutton_dblclk(app, lparam);
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                if app.ui.borrow_mut().pressed.take().is_some() {
                    invalidate(app);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                on_mouse_wheel(app, wparam, lparam);
                LRESULT(0)
            }
            WM_SETCURSOR => {
                if on_set_cursor(app, lparam) {
                    LRESULT(1)
                } else {
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
            }
            WM_KEYDOWN => {
                on_key_down(app, wparam);
                LRESULT(0)
            }
            WM_ACTIVATE => {
                on_activate(app, wparam);
                LRESULT(0)
            }
            WM_CLOSE => {
                if !app.busy.get() {
                    finish(app, Outcome::Cancel);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                if let Some(loader) = app.icon_loader.borrow_mut().take() {
                    loader.cancel();
                }
                app.renderer.borrow_mut().discard_target();
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn message_loop() {
    let mut msg = MSG::default();
    // SAFETY: この thread のメッセージを取り出して配るだけ。
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn open_selected(app: &App, vdm: Option<&Vdm>) -> Result<(), String> {
    let (row_index, desktop_index) = {
        let ui = app.ui.borrow();
        (ui.selected_browser, ui.selected_desktop)
    };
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

/// 最後の入力 (マウスかキー) の時刻。読めなければ今。
fn last_input() -> u32 {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: 大きさを入れた構造体に書かせ、今の時刻を読むだけ。
    unsafe {
        if GetLastInputInfo(&mut info).as_bool() {
            info.dwTime
        } else {
            GetTickCount()
        }
    }
}

/// 選ぶ窓を出して開く。終了コードを返す。`prefs` の並び・隠す行・控え・置き場所を効かせる。
pub fn run(url: String, lang: Lang, prefs: &Prefs) -> i32 {
    // リンクを押した時刻は渡されないので、起きたときの最後の入力で代える (押した時刻か、それより後)。
    let clicked = last_input();
    let _com = Com::init();
    let browsers = inventory::browsers();
    if browsers.is_empty() {
        console::message_box(None, text::no_browsers(lang), true);
        return 1;
    }
    let renderer = match Renderer::new(lang) {
        Ok(r) => r,
        Err(e) => {
            console::message_box(None, &text::window_failed(lang, &e.to_string()), true);
            return 1;
        }
    };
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
    let theme_mode = detect_theme();
    let palette = Palette::for_mode(theme_mode);
    let icon_requests = IconLoader::build_requests(&browsers, &rows);

    let app = App {
        lang,
        remember_last: prefs.remember_last,
        open_button_at_cursor: prefs.open_button_at_cursor,
        history_enabled: prefs.history,
        history_limit: prefs.history_limit,
        url,
        desktop_rows: RefCell::new(desktop_rows(&desktops, registry_current, lang)),
        browsers,
        rows,
        desktops,
        start: Cell::new(registry_current),
        hwnd: Cell::new(HWND::default()),
        dpi: Cell::new(96),
        ui: RefCell::new(UiState {
            focused: Column::Browser,
            selected_browser: initial,
            selected_desktop: 0,
            browser_scroll: 0.0,
            desktop_scroll: 0.0,
            hovered: None,
            pressed: None,
            tracking_mouse: false,
            theme_mode,
            palette,
            layout: Layout::compute(780.0, 480.0),
        }),
        renderer: RefCell::new(renderer),
        icon_loader: RefCell::new(None),
        outcome: Cell::new(None),
        busy: Cell::new(false),
        guard: Cell::new(None),
    };
    let hwnd = match create_window(&app) {
        Ok(hwnd) => hwnd,
        Err(e) => {
            console::message_box(None, &text::window_failed(lang, &e.to_string()), true);
            return 1;
        }
    };
    if app.open_button_at_cursor {
        // SAFETY: 時刻とダブルクリックの間隔を読むだけ。
        let (shown, double_click) = unsafe { (GetTickCount(), GetDoubleClickTime()) };
        app.guard.set(Some(PressGuard {
            clicked,
            shown,
            double_click,
        }));
    }
    // SAFETY: 作った自分の窓を見せて前に出すだけ。
    unsafe {
        // プロセスで初めての ShowWindow は、起こした側の STARTUPINFO (最小化・最大化・隠すなど) に替えられうるので、
        // 置いた所にそのままの大きさで見えていなければ、もう一度出す。
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        if IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool()
        {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
    }
    force_foreground(hwnd);
    // SAFETY: 自分の窓にキーボードフォーカスを置くだけ。
    unsafe {
        let _ = SetFocus(Some(hwnd));
    }

    // ウィンドウ表示直後に非同期でプロファイル画像・ブラウザ exe アイコンを読み込む。
    *app.icon_loader.borrow_mut() = Some(IconLoader::start(hwnd, icon_requests));

    // 新しい窓は今の desktop に出るので、選ぶ窓の desktop が今の desktop。
    if let Some(id) = vdm.as_ref().and_then(|v| v.desktop_of(hwnd))
        && Some(id) != registry_current
    {
        app.start.set(Some(id));
        *app.desktop_rows.borrow_mut() = desktop_rows(&app.desktops, Some(id), app.lang);
        {
            let mut ui = app.ui.borrow_mut();
            ui.selected_desktop = 0;
            ui.desktop_scroll = 0.0;
        }
        invalidate(&app);
    }

    loop {
        app.outcome.set(None);
        message_loop();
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
    if let Some(loader) = app.icon_loader.borrow_mut().take() {
        loader.cancel();
    }
    // SAFETY: 自分の窓を閉じる。
    let _ = unsafe { DestroyWindow(hwnd) };
    0
}
