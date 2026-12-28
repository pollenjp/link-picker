//! 設定の窓 (設計 §7)。Win32 の標準の部品で作り、どの操作も芯の決めごと (`engine`) を通す。
//!
//! ログオンごとに 1 つ: mutex `Local\link-picker-settings-window` を持ち、2 つ目のプロセスは窓の class で 1 つ目を
//! 探して前に出す。窓が前に出たときと操作のたびに読み直す (コマンドで変えた値も映る)。

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, CreateFontIndirectW, DEFAULT_GUI_FONT, DT_CALCRECT, DT_NOPREFIX, DT_SINGLELINE,
    DT_WORDBREAK, DeleteObject, DrawTextW, GetDC, GetMonitorInfoW, GetStockObject, HBRUSH, HFONT,
    HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ReleaseDC, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    BST_CHECKED, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
    InitCommonControlsEx, LIST_VIEW_ITEM_STATE_FLAGS, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT,
    LVIS_FOCUSED, LVIS_SELECTED, LVIS_STATEIMAGEMASK, LVITEMW, LVM_DELETEALLITEMS,
    LVM_ENSUREVISIBLE, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETCOLUMNWIDTH,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVN_ITEMCHANGED, LVNI_SELECTED,
    LVS_EX_CHECKBOXES, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_NOCOLUMNHEADER, LVS_REPORT,
    LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR, NMLISTVIEW, WC_LISTVIEWW,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForWindow, SystemParametersInfoForDpi,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BN_CLICKED, BS_AUTOCHECKBOX, BS_GROUPBOX, BS_PUSHBUTTON,
    CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, CBN_SELCHANGE, CBS_DROPDOWNLIST,
    CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, ES_AUTOHSCROLL, FindWindowW, GWLP_USERDATA, GetCursorPos, GetMessageW,
    GetParent, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, HMENU,
    IDC_ARROW, IsDialogMessageW, IsIconic, IsWindowVisible, LoadCursorW, MSG, MoveWindow,
    NONCLIENTMETRICSW, PostMessageW, PostQuitMessage, RegisterClassExW, SPI_GETNONCLIENTMETRICS,
    SW_RESTORE, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    TranslateMessage, WA_INACTIVE, WINDOW_EX_STYLE, WINDOW_STYLE, WM_ACTIVATE, WM_APP, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_DPICHANGED, WM_NCCREATE, WM_NEXTDLGCTL, WM_NOTIFY, WM_SETFONT,
    WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_CONTROLPARENT, WS_GROUP,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use super::super::icon::load_app_icons;
use super::super::lang::ui_lang;
use super::super::tray::{self, HotkeyStatus};
use super::super::vdesk::Com;
use super::super::{console, mutex};
use super::{VERSION, WinSystem};
use crate::hotkey::HotkeySetting;
use crate::settings::catalog::{self, LangChoice, Name, Want};
use crate::settings::engine::{self, Change, Ctx, RowItem, State};
use crate::text::Lang;
use crate::text::settings as text;

/// 窓の class。2 つ目のプロセスは、この class で 1 つ目の窓を探す。
const CLASS_NAME: PCWSTR = w!("LinkPickerSettings");
/// ログオンごとに 1 つの窓の mutex。
const ONE_WINDOW: &str = r"Local\link-picker-settings-window";

const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0);
const EX_STYLE: WINDOW_EX_STYLE = WS_EX_CONTROLPARENT;

/// 行のチェックの付け外し (`LVN_ITEMCHANGED` から、通知を返した後に扱う)。
const WM_APP_ROW: u32 = WM_APP + 1;
/// 言語を選んだ (`CBN_SELCHANGE` から、通知を返した後に扱う。扱うときに選び場所の項目を詰め直すため)。
const WM_APP_LANG: u32 = WM_APP + 2;

// STATIC の style (Win32_System_SystemServices の feature を入れずに済ませる)。
const SS_NOPREFIX: u32 = 0x0080;
const SS_ENDELLIPSIS: u32 = 0x4000;
const SS_PATHELLIPSIS: u32 = 0x8000;

/// 閉じる (IDCANCEL: Esc でも押される)。
const ID_CLOSE: i32 = 2;
const ID_GRP_REG: i32 = 100;
const ID_REG_LINE: i32 = 101;
const ID_DEFAULT_LINE: i32 = 102;
const ID_OPEN_DEFAULT_APPS: i32 = 103;
const ID_REGISTER: i32 = 104;
const ID_UNREGISTER: i32 = 105;
const ID_GRP_LANG: i32 = 110;
const ID_LANG_LABEL: i32 = 111;
const ID_LANG: i32 = 112;
const ID_GRP_PICKER: i32 = 120;
const ID_REMEMBER: i32 = 121;
const ID_SAVED: i32 = 122;
const ID_FORGET: i32 = 123;
const ID_OPEN_BUTTON: i32 = 124;
const ID_GRP_ROWS: i32 = 130;
const ID_ROWS_NOTE: i32 = 131;
const ID_ROWS: i32 = 132;
const ID_UP: i32 = 133;
const ID_DOWN: i32 = 134;
const ID_RESET_ORDER: i32 = 135;
const ID_GRP_START: i32 = 140;
const ID_START_MENU: i32 = 141;
const ID_VERSION: i32 = 142;
const ID_OPEN_FOLDER: i32 = 143;
const ID_GRP_HISTORY: i32 = 160;
const ID_TRAY: i32 = 161;
const ID_HISTORY: i32 = 162;
const ID_HOTKEY_LABEL: i32 = 163;
const ID_HOTKEY_EDIT: i32 = 164;
const ID_HOTKEY_APPLY: i32 = 165;
const ID_HOTKEY_DISABLE: i32 = 166;
const ID_HOTKEY_NOTE: i32 = 167;
const ID_LIMIT_LABEL: i32 = 168;
const ID_LIMIT_EDIT: i32 = 169;
const ID_LIMIT_APPLY: i32 = 170;
const ID_HISTORY_COUNT: i32 = 171;
const ID_OPEN_HISTORY: i32 = 172;
const ID_CLEAR_HISTORY: i32 = 173;
const ID_STATUS: i32 = 150;

#[derive(Clone, Copy, Default)]
struct Controls {
    grp_reg: HWND,
    reg_line: HWND,
    default_line: HWND,
    open_default_apps: HWND,
    register: HWND,
    unregister: HWND,
    grp_lang: HWND,
    lang_label: HWND,
    lang: HWND,
    grp_picker: HWND,
    remember: HWND,
    saved: HWND,
    forget: HWND,
    open_button: HWND,
    grp_rows: HWND,
    rows_note: HWND,
    rows: HWND,
    up: HWND,
    down: HWND,
    reset_order: HWND,
    grp_history: HWND,
    tray: HWND,
    history: HWND,
    hotkey_label: HWND,
    hotkey_edit: HWND,
    hotkey_apply: HWND,
    hotkey_disable: HWND,
    hotkey_note: HWND,
    limit_label: HWND,
    limit_edit: HWND,
    limit_apply: HWND,
    history_count: HWND,
    open_history: HWND,
    clear_history: HWND,
    grp_start: HWND,
    start_menu: HWND,
    version: HWND,
    open_folder: HWND,
    status: HWND,
    close: HWND,
}

impl Controls {
    fn all(&self) -> [HWND; 40] {
        [
            self.grp_reg,
            self.reg_line,
            self.default_line,
            self.open_default_apps,
            self.register,
            self.unregister,
            self.grp_lang,
            self.lang_label,
            self.lang,
            self.grp_picker,
            self.remember,
            self.saved,
            self.forget,
            self.open_button,
            self.grp_rows,
            self.rows_note,
            self.rows,
            self.up,
            self.down,
            self.reset_order,
            self.grp_history,
            self.tray,
            self.history,
            self.hotkey_label,
            self.hotkey_edit,
            self.hotkey_apply,
            self.hotkey_disable,
            self.hotkey_note,
            self.limit_label,
            self.limit_edit,
            self.limit_apply,
            self.history_count,
            self.open_history,
            self.clear_history,
            self.grp_start,
            self.start_menu,
            self.version,
            self.open_folder,
            self.status,
            self.close,
        ]
    }
}

struct App {
    lang: Cell<Lang>,
    sys: WinSystem,
    hwnd: Cell<HWND>,
    controls: Cell<Controls>,
    font: Cell<HFONT>,
    rows: RefCell<Vec<RowItem>>,
    /// 次に行を詰め直すとき選ぶ行の名前。
    select_id: RefCell<Option<String>>,
    /// 行を詰め直している間 (`LVN_ITEMCHANGED` を扱わない)。
    filling: Cell<bool>,
    last_focus: Cell<HWND>,
}

impl App {
    fn with_ctx<T>(&self, f: impl FnOnce(&Ctx<'_>) -> T) -> T {
        let ctx = Ctx {
            sys: &self.sys,
            version: VERSION,
        };
        f(&ctx)
    }
}

fn send(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT {
    // SAFETY: 自分の窓と子の窓にメッセージを送るだけ。
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }
}

fn set_text(hwnd: HWND, text: &str) {
    // SAFETY: 自分の子の窓の文を替えるだけ。
    let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(text)) };
}

fn window_text(hwnd: HWND) -> String {
    // SAFETY: 長さを聞いてから、その長さの buffer に書かせる。
    unsafe {
        let len = GetWindowTextLengthW(hwnd).max(0) as usize;
        let mut buf = vec![0u16; len + 1];
        let n = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
        String::from_utf16_lossy(&buf[..n])
    }
}

fn enable(hwnd: HWND, on: bool) {
    // SAFETY: 自分の子の窓を押せる・押せないにするだけ。押せなくする部品にフォーカスがあれば、先に次の部品へ移す
    // (押せない部品にフォーカスが残ると、キーが効かなくなる)。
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

fn set_check(hwnd: HWND, on: bool) {
    send(hwnd, BM_SETCHECK, usize::from(on), 0);
}

fn is_checked(hwnd: HWND) -> bool {
    send(hwnd, BM_GETCHECK, 0, 0).0 == BST_CHECKED.0 as isize
}

fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

fn loword(v: usize) -> u32 {
    (v & 0xffff) as u32
}

fn hiword(v: usize) -> u32 {
    ((v >> 16) & 0xffff) as u32
}

/// 字の大きさ (`wrap` なら幅 `width` で折り返す)。空の字は 1 行の高さ。
fn measure(hwnd: HWND, font: HFONT, text: &str, width: i32, wrap: bool) -> (i32, i32) {
    let probe = if text.is_empty() { "Ag" } else { text };
    let mut buf: Vec<u16> = probe.encode_utf16().collect();
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: width.max(1),
        bottom: 0,
    };
    let format = DT_CALCRECT | DT_NOPREFIX | if wrap { DT_WORDBREAK } else { DT_SINGLELINE };
    // SAFETY: DC は借りてすぐ返し、選んだ字も戻す。
    unsafe {
        let dc = GetDC(Some(hwnd));
        let old = SelectObject(dc, HGDIOBJ(font.0));
        DrawTextW(dc, &mut buf, &mut rect, format);
        SelectObject(dc, old);
        ReleaseDC(Some(hwnd), dc);
    }
    let w = if text.is_empty() {
        0
    } else {
        rect.right - rect.left
    };
    (w, rect.bottom - rect.top)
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

/// 子の窓を並べ、その DPI での窓の大きさを返す。
fn layout(app: &App, dpi: u32) -> (i32, i32) {
    let c = app.controls.get();
    let hwnd = app.hwnd.get();
    let font = app.font.get();
    let s = |v: i32| scale(v, dpi);
    let line = measure(hwnd, font, "", 0, false).1.max(s(16));
    let client_w = s(640);
    let m = s(12);
    let gap = s(8);
    let pad = s(10);
    let bh = s(26).max(line + s(10));
    let cap = line + s(6);
    let gx = m;
    let gw = client_w - 2 * m;
    let ix = gx + pad;
    let iw = gw - 2 * pad;
    let button_w = |h: HWND| (measure(hwnd, font, &window_text(h), 0, false).0 + s(28)).max(s(84));
    let place = |h: HWND, x: i32, y: i32, w: i32, height: i32| {
        // SAFETY: 自分の子の窓を動かすだけ。
        let _ = unsafe { MoveWindow(h, x, y, w, height, true) };
    };
    let wrapped = |h: HWND, width: i32| measure(hwnd, font, &window_text(h), width, true).1;

    let mut y = m;
    // 登録
    let top = y;
    y += cap;
    place(c.reg_line, ix, y, iw, line);
    y += line + s(4);
    let dh = wrapped(c.default_line, iw);
    place(c.default_line, ix, y, iw, dh);
    y += dh + s(8);
    let mut x = ix;
    for b in [c.open_default_apps, c.register, c.unregister] {
        let w = button_w(b);
        place(b, x, y, w, bh);
        x += w + s(8);
    }
    y += bh + pad;
    place(c.grp_reg, gx, top, gw, y - top);
    y += gap;
    // 言語
    let top = y;
    y += cap;
    let lw = measure(hwnd, font, &window_text(c.lang_label), 0, false).0;
    place(c.lang_label, ix, y + (bh - line) / 2, lw, line);
    let combo_x = ix + lw + s(10);
    // CBS_DROPDOWNLIST の高さは、開いたときの一覧の高さを含む
    place(
        c.lang,
        combo_x,
        y,
        (ix + iw - combo_x).min(s(340)),
        bh + s(120),
    );
    y += bh + pad;
    place(c.grp_lang, gx, top, gw, y - top);
    y += gap;
    // 選ぶ窓
    let top = y;
    y += cap;
    // 控えはチェックの右に置く (低い画面で窓の下が切れないように、窓の高さを増やさない)。24 は四角とその後ろの空き
    let rw = measure(hwnd, font, &window_text(c.remember), 0, false).0 + s(24);
    let fw = button_w(c.forget);
    let sx = ix + rw + s(8);
    let sw = (ix + iw - fw - s(8) - sx).max(0);
    place(c.remember, ix, y + (bh - line - s(6)) / 2, rw, line + s(6));
    place(c.saved, sx, y + (bh - line) / 2, sw, line);
    place(c.forget, ix + iw - fw, y, fw, bh);
    y += bh + s(4);
    place(c.open_button, ix, y, iw, line + s(6));
    y += line + s(6) + pad;
    place(c.grp_picker, gx, top, gw, y - top);
    y += gap;
    // ブラウザと profile
    let top = y;
    y += cap;
    let nh = wrapped(c.rows_note, iw);
    place(c.rows_note, ix, y, iw, nh);
    y += nh + s(6);
    let col_w = [c.up, c.down, c.reset_order]
        .into_iter()
        .map(button_w)
        .max()
        .unwrap_or(s(84));
    let list_w = iw - col_w - s(8);
    let item_h = line + s(8);
    let shown_rows = app.rows.borrow().len().clamp(3, 6) as i32;
    let list_h = (shown_rows * item_h + s(6)).max(3 * bh + 2 * s(6));
    place(c.rows, ix, y, list_w, list_h);
    let bx = ix + list_w + s(8);
    for (i, b) in [c.up, c.down, c.reset_order].into_iter().enumerate() {
        place(b, bx, y + i as i32 * (bh + s(6)), col_w, bh);
    }
    // 列の見出しの無い 1 列を、窓の幅いっぱいにする (LVSCW_AUTOSIZE_USEHEADER)
    send(c.rows, LVM_SETCOLUMNWIDTH, 0, -2);
    y += list_h + pad;
    place(c.grp_rows, gx, top, gw, y - top);
    y += gap;
    // 履歴とトレイ
    let top = y;
    y += cap;
    place(c.tray, ix, y, iw, line + s(6));
    y += line + s(8);
    place(c.history, ix, y, iw, line + s(6));
    y += line + s(8);
    let edit_h = line + s(8);
    let hlw = measure(hwnd, font, &window_text(c.hotkey_label), 0, false).0;
    let haw = button_w(c.hotkey_apply);
    let hdw = button_w(c.hotkey_disable);
    let hew = s(150);
    place(c.hotkey_label, ix, y + (bh - line) / 2, hlw, line);
    let mut hx = ix + hlw + s(8);
    place(c.hotkey_edit, hx, y + (bh - edit_h) / 2, hew, edit_h);
    hx += hew + s(6);
    place(c.hotkey_apply, hx, y, haw, bh);
    hx += haw + s(6);
    place(c.hotkey_disable, hx, y, hdw, bh);
    y += bh + s(4);
    let note_text = window_text(c.hotkey_note);
    if note_text.is_empty() {
        place(c.hotkey_note, ix, y, iw, 0);
    } else {
        let nh = measure(hwnd, font, &note_text, iw, true).1;
        place(c.hotkey_note, ix, y, iw, nh);
        y += nh + s(6);
    }
    let llw = measure(hwnd, font, &window_text(c.limit_label), 0, false).0;
    let law = button_w(c.limit_apply);
    let lew = s(76);
    place(c.limit_label, ix, y + (bh - line) / 2, llw, line);
    let mut lx = ix + llw + s(8);
    place(c.limit_edit, lx, y + (bh - edit_h) / 2, lew, edit_h);
    lx += lew + s(6);
    place(c.limit_apply, lx, y, law, bh);
    lx += law + s(12);
    place(
        c.history_count,
        lx,
        y + (bh - line) / 2,
        (ix + iw - lx).max(s(60)),
        line,
    );
    y += bh + s(8);
    let ohw = button_w(c.open_history);
    let chw = button_w(c.clear_history);
    place(c.open_history, ix, y, ohw, bh);
    place(c.clear_history, ix + ohw + s(8), y, chw, bh);
    y += bh + pad;
    place(c.grp_history, gx, top, gw, y - top);
    y += gap;
    // スタートメニューと置き場所
    let top = y;
    y += cap;
    place(c.start_menu, ix, y, iw, line + s(6));
    y += line + s(10);
    let ow = button_w(c.open_folder);
    place(c.version, ix, y + (bh - line) / 2, iw - ow - s(8), line);
    place(c.open_folder, ix + iw - ow, y, ow, bh);
    y += bh + pad;
    place(c.grp_start, gx, top, gw, y - top);
    y += gap;
    // 結果の行と閉じる
    let cw = button_w(c.close);
    let status_w = client_w - 2 * m - cw - s(10);
    let sh = wrapped(c.status, status_w).min(3 * line);
    let row_h = bh.max(sh);
    place(c.status, m, y + (row_h - sh) / 2, status_w, sh);
    place(c.close, client_w - m - cw, y + (row_h - bh) / 2, cw, bh);
    y += row_h + m;

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: client_w,
        bottom: y,
    };
    // SAFETY: rect は呼んでいる間だけ生きていればよい。
    let _ = unsafe { AdjustWindowRectExForDpi(&mut rect, STYLE, false, EX_STYLE, dpi) };
    (rect.right - rect.left, rect.bottom - rect.top)
}

fn dpi_of(hwnd: HWND) -> u32 {
    // SAFETY: 自分の窓の DPI を読むだけ。
    unsafe { GetDpiForWindow(hwnd) }.max(96)
}

/// 並べ直し、窓の大きさを合わせる (左上はそのまま)。
fn relayout(app: &App) {
    let hwnd = app.hwnd.get();
    let (w, h) = layout(app, dpi_of(hwnd));
    // SAFETY: 自分の窓の大きさを変えるだけ。
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            w,
            h,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

/// 決まった字を、今の言語で付け直す (言語の選び場所の項目も)。
fn apply_texts(app: &App) {
    let lang = app.lang.get();
    let t = text::window(lang);
    let c = app.controls.get();
    set_text(app.hwnd.get(), t.title);
    for (h, s) in [
        (c.grp_reg, t.group_registration),
        (c.open_default_apps, t.open_default_apps),
        (c.unregister, t.unregister),
        (c.grp_lang, t.group_language),
        (c.lang_label, t.language_label),
        (c.grp_picker, t.group_picker),
        (c.remember, t.remember_last),
        (c.forget, t.forget_last),
        (c.open_button, t.open_button_at_cursor),
        (c.grp_rows, t.group_rows),
        (c.rows_note, t.rows_note),
        (c.up, t.up),
        (c.down, t.down),
        (c.reset_order, t.reset_order),
        (c.grp_history, t.group_history),
        (c.history, t.history),
        (c.hotkey_label, t.hotkey_label),
        (c.hotkey_apply, t.apply),
        (c.hotkey_disable, t.disable),
        (c.limit_label, t.limit_label),
        (c.limit_apply, t.apply),
        (c.open_history, t.open_history),
        (c.clear_history, t.clear_history),
        (c.grp_start, t.group_start),
        (c.open_folder, t.open_folder),
        (c.close, t.close),
    ] {
        set_text(h, s);
    }
    send(c.lang, CB_RESETCONTENT, 0, 0);
    for item in text::language_items(lang, ui_lang()) {
        let item = HSTRING::from(item);
        send(c.lang, CB_ADDSTRING, 0, item.as_ptr() as isize);
    }
}

fn selected_row(list: HWND) -> Option<usize> {
    usize::try_from(send(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize).0).ok()
}

fn set_item_state(list: HWND, index: usize, state: u32, mask: u32) {
    let item = LVITEMW {
        state: LIST_VIEW_ITEM_STATE_FLAGS(state),
        stateMask: LIST_VIEW_ITEM_STATE_FLAGS(mask),
        ..Default::default()
    };
    send(
        list,
        LVM_SETITEMSTATE,
        index,
        &item as *const LVITEMW as isize,
    );
}

/// 行を詰め直す (選んでいた行を選び直す)。
fn fill_rows(app: &App, rows: &[RowItem]) {
    let list = app.controls.get().rows;
    let wanted = app.select_id.borrow_mut().take();
    let keep = wanted.or_else(|| {
        let index = selected_row(list)?;
        app.rows.borrow().get(index).map(|r| r.id.clone())
    });
    app.filling.set(true);
    send(list, LVM_DELETEALLITEMS, 0, 0);
    for (i, row) in rows.iter().enumerate() {
        let mut label = row.label.clone();
        if let Some(email) = &row.email {
            label.push_str("  ");
            label.push_str(email);
        }
        let mut wide: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
        let item = LVITEMW {
            mask: LVIF_TEXT,
            iItem: i as i32,
            pszText: PWSTR(wide.as_mut_ptr()),
            ..Default::default()
        };
        send(list, LVM_INSERTITEMW, 0, &item as *const LVITEMW as isize);
        // 状態の絵の 2 番目がチェックあり、1 番目がチェックなし
        let image = if row.shown { 2 } else { 1 };
        set_item_state(list, i, image << 12, LVIS_STATEIMAGEMASK.0);
    }
    let selected = keep
        .and_then(|id| rows.iter().position(|r| r.id == id))
        .or((!rows.is_empty()).then_some(0));
    if let Some(i) = selected {
        let both = LVIS_SELECTED.0 | LVIS_FOCUSED.0;
        set_item_state(list, i, both, both);
        send(list, LVM_ENSUREVISIBLE, i, 0);
    }
    app.filling.set(false);
}

/// 今の値を読み直して、部品に映す。
fn refresh(app: &App) {
    let lang = app.lang.get();
    let t = text::window(lang);
    let c = app.controls.get();
    let (
        reg,
        default,
        lang_item,
        remember,
        open_button,
        history,
        limit,
        hotkey,
        tray_item,
        start,
        info,
        rows,
    ) = app.with_ctx(|ctx| {
        (
            engine::get(ctx, &Name::Registered),
            engine::get(ctx, &Name::DefaultBrowser),
            engine::get(ctx, &Name::Lang),
            engine::get(ctx, &Name::RememberLast),
            engine::get(ctx, &Name::OpenButtonAtCursor),
            engine::get(ctx, &Name::History),
            engine::get(ctx, &Name::HistoryLimit),
            engine::get(ctx, &Name::HistoryHotkey),
            engine::get(ctx, &Name::Tray),
            engine::get(ctx, &Name::StartMenu),
            engine::info(ctx),
            engine::rows(ctx),
        )
    });
    set_text(c.reg_line, &text::registration_line(lang, &reg));
    set_text(c.default_line, &text::default_line(lang, &default));
    let registered = reg.state != State::Missing;
    set_text(
        c.register,
        if registered {
            t.register_again
        } else {
            t.register
        },
    );
    enable(c.unregister, registered);
    let index = match lang_item.value.as_deref() {
        Some("en") => 0,
        Some("ja") => 1,
        _ => 2,
    };
    send(c.lang, CB_SETCURSEL, index, 0);
    set_check(c.remember, remember.value.as_deref() != Some("off"));
    set_text(c.saved, &text::saved_line(lang, info.last.as_deref()));
    enable(c.forget, info.last.is_some());
    set_check(c.open_button, open_button.value.as_deref() != Some("off"));
    fill_rows(app, &rows);
    let selected = selected_row(c.rows);
    enable(c.up, selected.is_some_and(|i| i > 0));
    enable(c.down, selected.is_some_and(|i| i + 1 < rows.len()));
    *app.rows.borrow_mut() = rows;
    match &tray_item.state {
        State::Foreign(target) => {
            set_text(c.tray, &text::tray_foreign(lang, target));
            set_check(c.tray, false);
            enable(c.tray, false);
        }
        _ => {
            set_text(c.tray, t.tray);
            set_check(c.tray, tray_item.value.as_deref() == Some("on"));
            enable(c.tray, true);
        }
    }
    set_check(c.history, history.value.as_deref() != Some("off"));
    // 編集中の入力欄は上書きしない (フォーカスが無いときだけ最新値を映す)
    // SAFETY: フォーカスを読むだけ。
    let focus = unsafe { GetFocus() };
    let hotkey_text = hotkey.value.as_deref().unwrap_or("Ctrl+Alt+H");
    if focus != c.hotkey_edit {
        set_text(c.hotkey_edit, hotkey_text);
    }
    if focus != c.limit_edit {
        set_text(c.limit_edit, limit.value.as_deref().unwrap_or("500"));
    }
    let conflict = std::env::var_os(super::super::reg::TEST_REGISTRY).is_none()
        && tray::query_hotkey_status() == HotkeyStatus::Conflict;
    if conflict && hotkey_text != "off" {
        set_text(
            c.hotkey_note,
            &text::hotkey_conflict_note(lang, hotkey_text),
        );
    } else {
        set_text(c.hotkey_note, "");
    }
    set_text(
        c.history_count,
        &text::history_count_line(lang, info.history_count),
    );
    enable(c.clear_history, info.history_count > 0);
    match &start.state {
        State::Foreign(target) => {
            set_text(c.start_menu, &text::start_menu_foreign(lang, target));
            set_check(c.start_menu, false);
            enable(c.start_menu, false);
        }
        _ => {
            set_text(c.start_menu, t.start_menu);
            set_check(c.start_menu, start.value.as_deref() == Some("on"));
            enable(c.start_menu, true);
        }
    }
    set_text(
        c.version,
        &text::version_line(lang, &info.version, &info.exe),
    );
    relayout(app);
}

fn show_changes(app: &App, changes: &[Change]) {
    let lang = app.lang.get();
    let line: Vec<String> = changes.iter().map(|c| text::change(lang, c)).collect();
    set_text(app.controls.get().status, &line.join("  "));
}

/// 決めごとを呼び、結果を下の行に出して読み直す。
fn act(app: &App, f: impl FnOnce(&Ctx<'_>) -> Vec<Change>) {
    let changes = app.with_ctx(f);
    show_changes(app, &changes);
    refresh(app);
}

fn set_one(app: &App, name: Name, want: Want) {
    act(app, |ctx| engine::set(ctx, &[(name, want)]));
}

/// 言語を変える。書いたら、窓の字を新しい言語で付け直す。
fn change_lang(app: &App, choice: LangChoice) {
    let (changes, now) = app.with_ctx(|ctx| {
        let changes = engine::set(ctx, &[(Name::Lang, Want::Lang(choice))]);
        (changes, engine::lang_now(ctx))
    });
    if now != app.lang.get() {
        app.lang.set(now);
        app.sys.set_lang(now);
        apply_texts(app);
    }
    show_changes(app, &changes);
    refresh(app);
}

/// 選んだ行を 1 つ動かし、今出ている全部の行の並びを `browser-order` に書く。
fn move_row(app: &App, down: bool) {
    let Some(i) = selected_row(app.controls.get().rows) else {
        return;
    };
    let mut ids: Vec<String> = app.rows.borrow().iter().map(|r| r.id.clone()).collect();
    let j = if down { i + 1 } else { i.wrapping_sub(1) };
    if j >= ids.len() {
        return;
    }
    ids.swap(i, j);
    *app.select_id.borrow_mut() = Some(ids[j].clone());
    set_one(app, Name::BrowserOrder, Want::Order(ids));
}

fn on_command(app: &App, wparam: WPARAM) {
    let id = loword(wparam.0) as i32;
    let code = hiword(wparam.0);
    if id == ID_LANG {
        if code == CBN_SELCHANGE {
            let index = send(app.controls.get().lang, CB_GETCURSEL, 0, 0).0;
            // SAFETY: 自分の窓にメッセージを置くだけ。
            let _ = unsafe {
                PostMessageW(
                    Some(app.hwnd.get()),
                    WM_APP_LANG,
                    WPARAM(index.max(0) as usize),
                    LPARAM(0),
                )
            };
        }
        return;
    }
    if code != BN_CLICKED {
        return;
    }
    let c = app.controls.get();
    match id {
        ID_CLOSE => {
            // SAFETY: 自分の窓を閉じる。
            let _ = unsafe { DestroyWindow(app.hwnd.get()) };
        }
        ID_OPEN_DEFAULT_APPS => act(app, engine::open_default_apps),
        ID_REGISTER => set_one(app, Name::Registered, Want::On(true)),
        ID_UNREGISTER => set_one(app, Name::Registered, Want::On(false)),
        ID_REMEMBER => set_one(app, Name::RememberLast, Want::On(is_checked(c.remember))),
        ID_FORGET => act(app, engine::forget_last),
        ID_OPEN_BUTTON => set_one(
            app,
            Name::OpenButtonAtCursor,
            Want::On(is_checked(c.open_button)),
        ),
        ID_UP => move_row(app, false),
        ID_DOWN => move_row(app, true),
        ID_RESET_ORDER => set_one(app, Name::BrowserOrder, Want::Order(Vec::new())),
        ID_TRAY => set_one(app, Name::Tray, Want::On(is_checked(c.tray))),
        ID_HISTORY => set_one(app, Name::History, Want::On(is_checked(c.history))),
        ID_HOTKEY_APPLY => {
            let raw = window_text(c.hotkey_edit);
            match catalog::want(&Name::HistoryHotkey, &raw) {
                Ok(w) => set_one(app, Name::HistoryHotkey, w),
                Err(u) => set_text(c.status, &text::usage_error(app.lang.get(), &u)),
            }
        }
        ID_HOTKEY_DISABLE => set_one(app, Name::HistoryHotkey, Want::Hotkey(HotkeySetting::Off)),
        ID_LIMIT_APPLY => {
            let raw = window_text(c.limit_edit);
            match catalog::want(&Name::HistoryLimit, &raw) {
                Ok(w) => set_one(app, Name::HistoryLimit, w),
                Err(u) => set_text(c.status, &text::usage_error(app.lang.get(), &u)),
            }
        }
        ID_OPEN_HISTORY => act(app, engine::open_history),
        ID_CLEAR_HISTORY => act(app, engine::clear_history),
        ID_START_MENU => set_one(app, Name::StartMenu, Want::On(is_checked(c.start_menu))),
        ID_OPEN_FOLDER => act(app, engine::open_folder),
        _ => {}
    }
}

/// `LVN_ITEMCHANGED`: チェックの付け外しは通知を返した後に扱い、選んだ行が変われば上へ下へを替える。
fn on_notify(app: &App, lparam: LPARAM) {
    // SAFETY: WM_NOTIFY の lparam は NMHDR を指し、LVN_ITEMCHANGED では NMLISTVIEW を指す。
    let header = unsafe { &*(lparam.0 as *const NMHDR) };
    if header.idFrom != ID_ROWS as usize || header.code != LVN_ITEMCHANGED || app.filling.get() {
        return;
    }
    let nm = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
    let image = |state: u32| (state & LVIS_STATEIMAGEMASK.0) >> 12;
    let (old, new) = (image(nm.uOldState), image(nm.uNewState));
    if old != 0 && new != 0 && old != new && nm.iItem >= 0 {
        // SAFETY: 自分の窓にメッセージを置くだけ。
        let _ = unsafe {
            PostMessageW(
                Some(app.hwnd.get()),
                WM_APP_ROW,
                WPARAM(nm.iItem as usize),
                LPARAM(isize::from(new == 2)),
            )
        };
    }
    let c = app.controls.get();
    let count = app.rows.borrow().len();
    let selected = selected_row(c.rows);
    enable(c.up, selected.is_some_and(|i| i > 0));
    enable(c.down, selected.is_some_and(|i| i + 1 < count));
}

fn on_row_checked(app: &App, index: usize, shown: bool) {
    let Some(id) = app.rows.borrow().get(index).map(|r| r.id.clone()) else {
        return;
    };
    *app.select_id.borrow_mut() = Some(id.clone());
    set_one(app, Name::Browser(id), Want::On(shown));
}

fn on_activate(app: &App, wparam: WPARAM) {
    // SAFETY: フォーカスを読み、自分の子の窓に戻すだけ。
    unsafe {
        if loword(wparam.0) == WA_INACTIVE {
            let focus = GetFocus();
            if !focus.is_invalid() {
                app.last_focus.set(focus);
            }
        } else {
            refresh(app);
            let focus = app.last_focus.get();
            if !focus.is_invalid() {
                let _ = SetFocus(Some(focus));
            }
        }
    }
}

fn on_dpi_changed(app: &App, wparam: WPARAM, lparam: LPARAM) {
    let dpi = loword(wparam.0);
    // SAFETY: lparam は WM_DPICHANGED が渡す、勧める窓の位置。
    let suggested = unsafe { *(lparam.0 as *const RECT) };
    apply_font(app, dpi);
    let (w, h) = layout(app, dpi);
    // SAFETY: 自分の窓を動かすだけ。
    let _ = unsafe {
        SetWindowPos(
            app.hwnd.get(),
            None,
            suggested.left,
            suggested.top,
            w,
            h,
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
        // 子の窓を作り終える前のメッセージは、ふつうに扱う
        if app.controls.get().close.is_invalid() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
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
            WM_APP_ROW => {
                on_row_checked(app, wparam.0, lparam.0 != 0);
                LRESULT(0)
            }
            WM_APP_LANG => {
                let choice = match wparam.0 {
                    0 => LangChoice::En,
                    1 => LangChoice::Ja,
                    _ => LangChoice::Default,
                };
                change_lang(app, choice);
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
                let _ = DestroyWindow(hwnd);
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
    let label = WINDOW_STYLE(SS_NOPREFIX | SS_ENDELLIPSIS);
    let wrap = WINDOW_STYLE(SS_NOPREFIX);
    let button = WINDOW_STYLE(BS_PUSHBUTTON as u32) | WS_TABSTOP;
    let first_button = button | WS_GROUP;
    let check = WINDOW_STYLE(BS_AUTOCHECKBOX as u32) | WS_TABSTOP | WS_GROUP;
    let group = WINDOW_STYLE(BS_GROUPBOX as u32);
    let st = w!("STATIC");
    let bt = w!("BUTTON");
    let child = |class, style, ex, id| create_child(hwnd, instance, class, style, ex, id);
    // 作る順が Tab の順になる。group box は最後に作り、中の部品の下に置く。
    let mut c = Controls {
        reg_line: child(st, label, none, ID_REG_LINE)?,
        default_line: child(st, wrap, none, ID_DEFAULT_LINE)?,
        open_default_apps: child(bt, first_button, none, ID_OPEN_DEFAULT_APPS)?,
        register: child(bt, button, none, ID_REGISTER)?,
        unregister: child(bt, button, none, ID_UNREGISTER)?,
        lang_label: child(st, label, none, ID_LANG_LABEL)?,
        lang: child(
            w!("COMBOBOX"),
            WINDOW_STYLE(CBS_DROPDOWNLIST as u32) | WS_TABSTOP | WS_GROUP | WS_VSCROLL,
            none,
            ID_LANG,
        )?,
        remember: child(bt, check, none, ID_REMEMBER)?,
        saved: child(st, label, none, ID_SAVED)?,
        forget: child(bt, button, none, ID_FORGET)?,
        open_button: child(bt, check, none, ID_OPEN_BUTTON)?,
        rows_note: child(st, wrap, none, ID_ROWS_NOTE)?,
        rows: child(
            WC_LISTVIEWW,
            WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOCOLUMNHEADER)
                | WS_TABSTOP
                | WS_GROUP,
            WS_EX_CLIENTEDGE,
            ID_ROWS,
        )?,
        up: child(bt, first_button, none, ID_UP)?,
        down: child(bt, button, none, ID_DOWN)?,
        reset_order: child(bt, button, none, ID_RESET_ORDER)?,
        tray: child(bt, check, none, ID_TRAY)?,
        history: child(bt, check, none, ID_HISTORY)?,
        hotkey_label: child(st, label, none, ID_HOTKEY_LABEL)?,
        hotkey_edit: child(
            w!("EDIT"),
            WINDOW_STYLE(ES_AUTOHSCROLL as u32) | WS_TABSTOP | WS_GROUP,
            WS_EX_CLIENTEDGE,
            ID_HOTKEY_EDIT,
        )?,
        hotkey_apply: child(bt, button, none, ID_HOTKEY_APPLY)?,
        hotkey_disable: child(bt, button, none, ID_HOTKEY_DISABLE)?,
        hotkey_note: child(st, wrap, none, ID_HOTKEY_NOTE)?,
        limit_label: child(st, label, none, ID_LIMIT_LABEL)?,
        limit_edit: child(
            w!("EDIT"),
            WINDOW_STYLE(ES_AUTOHSCROLL as u32) | WS_TABSTOP | WS_GROUP,
            WS_EX_CLIENTEDGE,
            ID_LIMIT_EDIT,
        )?,
        limit_apply: child(bt, button, none, ID_LIMIT_APPLY)?,
        history_count: child(st, label, none, ID_HISTORY_COUNT)?,
        open_history: child(bt, first_button, none, ID_OPEN_HISTORY)?,
        clear_history: child(bt, button, none, ID_CLEAR_HISTORY)?,
        start_menu: child(bt, check, none, ID_START_MENU)?,
        version: child(
            st,
            WINDOW_STYLE(SS_NOPREFIX | SS_PATHELLIPSIS),
            none,
            ID_VERSION,
        )?,
        open_folder: child(bt, button, none, ID_OPEN_FOLDER)?,
        status: child(st, wrap, none, ID_STATUS)?,
        close: child(bt, first_button, none, ID_CLOSE)?,
        ..Controls::default()
    };
    c.grp_reg = child(bt, group, none, ID_GRP_REG)?;
    c.grp_lang = child(bt, group, none, ID_GRP_LANG)?;
    c.grp_picker = child(bt, group, none, ID_GRP_PICKER)?;
    c.grp_rows = child(bt, group, none, ID_GRP_ROWS)?;
    c.grp_history = child(bt, group, none, ID_GRP_HISTORY)?;
    c.grp_start = child(bt, group, none, ID_GRP_START)?;
    let ex = LVS_EX_CHECKBOXES | LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER;
    send(
        c.rows,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        ex as usize,
        ex as isize,
    );
    let column = LVCOLUMNW {
        mask: LVCF_WIDTH,
        cx: 100,
        ..Default::default()
    };
    send(
        c.rows,
        LVM_INSERTCOLUMNW,
        0,
        &column as *const LVCOLUMNW as isize,
    );
    Ok(c)
}

/// カーソルのある画面の作業領域の真ん中に置く。
fn place_center(hwnd: HWND, width: i32, height: i32) {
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
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            }
        };
        let x = work.left + ((work.right - work.left) - width).max(0) / 2;
        let y = work.top + ((work.bottom - work.top) - height).max(0) / 2;
        let _ = SetWindowPos(
            hwnd,
            None,
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

fn register_class(instance: HINSTANCE) -> windows::core::Result<()> {
    // SAFETY: 決まった名前の class を、窓の手続きと一緒に登録する。
    unsafe {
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
    }
    Ok(())
}

/// 窓を作り、閉じるまでメッセージを回す。
fn open(lang: Lang) -> windows::core::Result<()> {
    let app = Box::new(App {
        lang: Cell::new(lang),
        sys: WinSystem::new(lang),
        hwnd: Cell::new(HWND::default()),
        controls: Cell::new(Controls::default()),
        font: Cell::new(HFONT::default()),
        rows: RefCell::new(Vec::new()),
        select_id: RefCell::new(None),
        filling: Cell::new(false),
        last_focus: Cell::new(HWND::default()),
    });
    // SAFETY: class を登録して窓を作る。App は窓より長く生きる (この関数の終わりまで持つ)。
    unsafe {
        let controls = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_LISTVIEW_CLASSES,
        };
        let _ = InitCommonControlsEx(&controls);
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        register_class(instance)?;
        // カーソルのある画面に作る (窓の DPI は作った所の画面で決まる)。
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
                // App はこの関数を出ると消えるので、窓から外してから窓を閉じる
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(hwnd);
                return Err(e);
            }
        };
        app.controls.set(c);
        app.last_focus.set(c.close);
        apply_font(&app, dpi_of(hwnd));
        apply_texts(&app);
        refresh(&app);
        let mut rect = RECT::default();
        let _ = GetWindowRect(hwnd, &mut rect);
        place_center(hwnd, rect.right - rect.left, rect.bottom - rect.top);
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        // プロセスで初めての ShowWindow は、起こした側の STARTUPINFO (最小化など) に替えられうる
        if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(c.close));

        let mut msg = MSG::default();
        loop {
            let got = GetMessageW(&mut msg, None, 0, 0).0;
            if got == 0 || got == -1 {
                break;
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

/// 開いている設定の窓。
fn find() -> Option<HWND> {
    // SAFETY: 決まった名前の class の窓を探すだけ。
    unsafe { FindWindowW(CLASS_NAME, PCWSTR::null()) }
        .ok()
        .filter(|h| !h.is_invalid())
}

/// ほかのプロセスの設定の窓を前に出す (最小化なら戻す)。
fn front(hwnd: HWND) {
    // SAFETY: 窓の handle に対する呼び出しだけ。窓が消えていれば失敗するだけ。
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

/// 設定の窓を開く (開いていれば前に出す)。終了コードを返す。
pub fn run(lang: Lang) -> i32 {
    // ほかのプロセスが mutex を持っていれば、その窓を前に出す。窓がまだ無ければ (作っている途中・閉じた直後)、
    // 10 秒まで待って探し直す。
    let started = Instant::now();
    while !mutex::hold_for_process(ONE_WINDOW) {
        if let Some(hwnd) = find() {
            front(hwnd);
            return 0;
        }
        if started.elapsed() >= Duration::from_secs(10) {
            return 0;
        }
        std::thread::sleep(Duration::from_millis(100));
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
