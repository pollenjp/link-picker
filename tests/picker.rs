//! Windows で、build した exe の選ぶ窓を本当に出し、「開く」とカーソルの位置・出た直後の押し下げを確かめる
//! (設計 `docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md` §9)。
//!
//! 窓を手前に出し、カーソルを動かし、マウスを押すので、`CI` があるときだけ流す (机の上で流すと、利用者の窓とマウスを奪う)。
//! 設定・控え・履歴は一時フォルダに向ける。開くブラウザは、この試験の exe を一時だけ StartMenuInternet に載せた偽物で、
//! URL を渡されると (その名前の試験は無いので) 何もせずに終わる。
#![cfg(windows)]

mod common;

use std::path::Path;
use std::process::Stdio;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use common::{EXE, Running, Sandbox, exit_code, may_use_the_screen, wait_for};
use serde_json::{Value, json};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetDC, GetMonitorInfoW, GetPixel, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromPoint, ReleaseDC,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetDoubleClickTime, INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput, SetDoubleClickTime, VK_ESCAPE,
    VK_RETURN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClientRect, GetCursorPos, GetWindowRect, GetWindowThreadProcessId, IsWindow,
    IsWindowVisible, IsZoomed, PostMessageW, SetCursorPos, WM_CLOSE, WM_KEYDOWN, WindowFromPoint,
};
use windows::core::{PCWSTR, w};
use windows_registry::CURRENT_USER;

const URL: &str = "https://example.com/open-button";
/// 窓が出る・終わるのを待つ長さの上限。
const LIMIT: Duration = Duration::from_secs(20);

/// カーソルと手前の窓は 1 つなので、試験は 1 つずつ流す。
static SCREEN: Mutex<()> = Mutex::new(());

/// 画面を使う試験の間、カーソルとダブルクリックの間隔を借りる。落とすと戻す。
struct Screen {
    cursor: POINT,
    double_click: u32,
    _one: MutexGuard<'static, ()>,
}

impl Screen {
    fn take() -> Option<Screen> {
        if !may_use_the_screen() {
            return None;
        }
        let one = SCREEN.lock().unwrap_or_else(PoisonError::into_inner);
        // SAFETY: この process の座標を物理 px にし、今のダブルクリックの間隔を読むだけ。2 度目からは失敗する。
        let double_click = unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            GetDoubleClickTime()
        };
        Some(Screen {
            cursor: cursor(),
            double_click,
            _one: one,
        })
    }

    fn set_double_click(&self, ms: u32) {
        // SAFETY: 数を渡すだけ。落とすときに戻す。
        unsafe { SetDoubleClickTime(ms) }.unwrap();
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        // SAFETY: 借りたものを戻すだけ。
        unsafe {
            let _ = SetDoubleClickTime(self.double_click);
            let _ = SetCursorPos(self.cursor.x, self.cursor.y);
        }
    }
}

/// 今のユーザーのブラウザとして一時だけ載せた偽物 (この試験の exe)。選ぶ窓は、ブラウザを本物のレジストリから読む。
struct FakeBrowser {
    key: String,
    exe: String,
}

impl FakeBrowser {
    fn new() -> FakeBrowser {
        let exe = std::env::current_exe().unwrap().display().to_string();
        let key = format!(
            r"Software\Clients\StartMenuInternet\LinkPickerTest{}",
            std::process::id()
        );
        CURRENT_USER
            .create(format!(r"{key}\shell\open\command"))
            .unwrap()
            .set_string("", format!("\"{exe}\""))
            .unwrap();
        FakeBrowser { key, exe }
    }
}

impl Drop for FakeBrowser {
    fn drop(&mut self) {
        let _ = CURRENT_USER.remove_tree(&self.key);
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    // SAFETY: カーソルの位置を読むだけ。
    unsafe { GetCursorPos(&mut p) }.expect("the cursor of an interactive session");
    p
}

fn set_cursor(p: POINT) {
    // SAFETY: カーソルを動かすだけ (落とすときに戻す)。
    unsafe { SetCursorPos(p.x, p.y) }.expect("the cursor can be moved");
    assert_eq!(cursor(), p, "the cursor is where the test put it");
}

fn mouse(flags: &[MOUSE_EVENT_FLAGS]) {
    let inputs: Vec<INPUT> = flags
        .iter()
        .map(|f| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dwFlags: *f,
                    ..Default::default()
                },
            },
        })
        .collect();
    // SAFETY: inputs は呼んでいる間だけ生きていればよい。
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    assert_eq!(sent as usize, inputs.len(), "the mouse input is accepted");
}

/// 主画面とその作業領域。
fn primary() -> (RECT, RECT) {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: 主画面の大きさを読むだけ。
    let ok = unsafe {
        let monitor = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        GetMonitorInfoW(monitor, &mut info)
    };
    assert!(ok.as_bool());
    (info.rcMonitor, info.rcWork)
}

/// 出ている選ぶ窓。落とすと閉じる。
struct Picker {
    child: Running,
    hwnd: HWND,
    /// exe を起こした時刻と、窓が見えた時刻。
    started: Instant,
    shown: Instant,
}

/// 見えている選ぶ窓。`pid` を渡せば、その process のもの。
fn picker_window(pid: Option<u32>) -> Option<HWND> {
    // SAFETY: 決まった名前の class の窓を探し、持ち主と見えているかを読むだけ。
    unsafe {
        let hwnd = FindWindowW(w!("LinkPickerWindow"), PCWSTR::null()).ok()?;
        let mut owner = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut owner));
        (pid.is_none_or(|pid| pid == owner) && IsWindowVisible(hwnd).as_bool()).then_some(hwnd)
    }
}

impl Picker {
    /// リンクを押したときのように起こし、窓が見えるまで待つ。
    fn open(s: &Sandbox) -> Picker {
        // 動かさない動きを 1 つ送り、最後の入力 (リンクを押した時刻の代わり) を今にする
        mouse(&[MOUSEEVENTF_MOVE]);
        let started = Instant::now();
        let child = s.spawn_quiet(&["--single-argument", URL]);
        let pid = child.0.id();
        Picker::wait(child, Some(pid), started)
    }

    /// 起こす側が、最大化した窓を頼んだときのように起こす (窓を持つのは `start` の先の process)。
    fn open_maximized(s: &Sandbox) -> Picker {
        let started = Instant::now();
        let start = s
            .command(Path::new("cmd"))
            .args(["/c", "start", "", "/max", EXE, "--single-argument", URL])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Picker::wait(Running(start), None, started)
    }

    fn wait(child: Running, pid: Option<u32>, started: Instant) -> Picker {
        assert!(
            wait_for(LIMIT, || picker_window(pid).is_some()),
            "the picker window did not show"
        );
        Picker {
            hwnd: picker_window(pid).unwrap(),
            child,
            started,
            shown: Instant::now(),
        }
    }

    /// ボタンの守りが、遅くともこの時刻には終わっている (最後の入力は起こす直前で、窓が見えたのは `shown` より前)。
    fn guard_end(&self) -> Instant {
        (self.started + DOUBLE_CLICK).max(self.shown + DOUBLE_CLICK / 2)
    }

    fn window(&self) -> RECT {
        let mut r = RECT::default();
        // SAFETY: 窓の位置を読むだけ。
        unsafe { GetWindowRect(self.hwnd, &mut r) }.unwrap();
        r
    }

    /// 「開く」(画面の座標)。クライアントの右下から 18・11 DIP の所の 86x32 DIP (`src/win/picker_ui.rs`)。
    fn open_button(&self) -> RECT {
        let mut client = RECT::default();
        let mut origin = POINT::default();
        // SAFETY: 窓の位置と DPI を読むだけ。
        let dpi = unsafe {
            GetClientRect(self.hwnd, &mut client).unwrap();
            assert!(ClientToScreen(self.hwnd, &mut origin).as_bool());
            GetDpiForWindow(self.hwnd) as i32
        };
        let px = |dip: i32| dip * dpi / 96;
        let right = origin.x + client.right - px(18);
        let bottom = origin.y + client.bottom - px(11);
        RECT {
            left: right - px(86),
            top: bottom - px(32),
            right,
            bottom,
        }
    }

    /// 画面に出ている「開く」の地の色 (0xRRGGBB)。字とカーソルの掛からない、左の端の近くを読む。
    fn open_button_color(&self) -> u32 {
        let ok = self.open_button();
        let height = ok.bottom - ok.top;
        // SAFETY: 画面の DC を借りて 1 点を読み、すぐ返すだけ。
        let bgr = unsafe {
            let dc = GetDC(None);
            let color = GetPixel(dc, ok.left + height / 3, ok.top + height / 2);
            ReleaseDC(None, dc);
            color.0
        };
        (bgr & 0xff) << 16 | bgr & 0xff00 | (bgr >> 16) & 0xff
    }

    /// カーソルを動かさずに、左のボタンを押して放す。
    fn click(&self) {
        // SAFETY: カーソルの下の窓を読むだけ。ほかの窓は押さない。
        let under = unsafe { WindowFromPoint(cursor()) };
        assert_eq!(under, self.hwnd, "the picker is under the cursor");
        mouse(&[MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]);
    }

    fn key(&self, vk: u16) {
        // SAFETY: 選ぶ窓にキーの知らせを置くだけ。
        unsafe {
            PostMessageW(
                Some(self.hwnd),
                WM_KEYDOWN,
                WPARAM(usize::from(vk)),
                LPARAM(0),
            )
        }
        .unwrap();
    }

    fn assert_still_open(&mut self, s: &Sandbox, what: &str) {
        std::thread::sleep(Duration::from_millis(300));
        assert!(self.child.0.try_wait().unwrap().is_none(), "{what}: ended");
        assert!(!s.history_path().exists(), "{what}: opened the link");
    }

    fn assert_opens(mut self, s: &Sandbox, what: &str) {
        assert_eq!(exit_code(&mut self.child, LIMIT), Some(0), "{what}");
        let history = std::fs::read_to_string(s.history_path()).expect(what);
        let history: Value = serde_json::from_str(&history).unwrap();
        assert_eq!(history["entries"][0]["url"], URL, "{what}");
    }

    fn cancel(mut self) {
        self.key(VK_ESCAPE.0);
        assert_eq!(exit_code(&mut self.child, LIMIT), Some(0), "Esc closes it");
        // SAFETY: 窓がまだあるかを読むだけ。
        let gone = || !unsafe { IsWindow(Some(self.hwnd)) }.as_bool();
        assert!(wait_for(LIMIT, gone), "the window is gone");
    }
}

impl Drop for Picker {
    fn drop(&mut self) {
        // SAFETY: 残っていれば閉じる知らせを置くだけ (もう無ければ失敗するだけ)。
        let _ = unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

/// カーソルが上にあるときの「開く」の色 (`src/win/theme.rs` の accent_btn_hover)。
fn hover_color() -> u32 {
    let light = CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_u32("AppsUseLightTheme"))
        .unwrap_or(1);
    if light == 0 { 0x25_63EB } else { 0x1D_4ED8 }
}

fn inside(r: RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

/// リンクを押す所: 画面の四隅と辺の真ん中 (タスクバーの上も含む)、真ん中。
fn places() -> Vec<POINT> {
    let (screen, _) = primary();
    let mut out = Vec::new();
    for x in [
        screen.left,
        (screen.left + screen.right) / 2,
        screen.right - 1,
    ] {
        for y in [
            screen.top,
            (screen.top + screen.bottom) / 2,
            screen.bottom - 1,
        ] {
            out.push(POINT { x, y });
        }
    }
    out
}

fn assert_in(work: RECT, window: RECT, what: &str) {
    assert!(
        window.left >= work.left
            && window.top >= work.top
            && window.right <= work.right
            && window.bottom <= work.bottom,
        "{what}: {window:?} in {work:?}"
    );
}

#[test]
fn the_cursor_is_on_the_open_button_wherever_the_link_was() {
    let Some(_screen) = Screen::take() else {
        return;
    };
    let s = Sandbox::new("picker-on");
    let (_, work) = primary();
    for at in places() {
        set_cursor(at);
        let p = Picker::open(&s);
        let (now, ok) = (cursor(), p.open_button());
        let what = format!("a link at {at:?}");
        assert!(inside(ok, now), "{what}: {now:?} on {ok:?}");
        assert_in(work, p.window(), &what);
        p.cancel();
    }
}

#[test]
fn with_room_around_the_window_comes_to_the_cursor() {
    let Some(_screen) = Screen::take() else {
        return;
    };
    let s = Sandbox::new("picker-room");
    // 右下に寄った所: 窓は左と上へ広がるので、作業領域に収まる
    let (_, work) = primary();
    let at = POINT {
        x: work.right - 100,
        y: work.bottom - 100,
    };
    set_cursor(at);
    let p = Picker::open(&s);
    assert_eq!(cursor(), at, "the cursor is not moved");
    let ok = p.open_button();
    // 「開く」の上下の真ん中の、右の端から上下と同じだけ内側
    let half = (ok.bottom - ok.top) / 2;
    let aim = (ok.right - half, ok.top + half);
    assert!(
        (aim.0 - at.x).abs() <= 1 && (aim.1 - at.y).abs() <= 1,
        "{at:?} at the aim {aim:?} of {ok:?}"
    );
    // カーソルを動かさなくても、窓は「開く」の上にカーソルがあると分かっている。hover の色で見る (マウスの無い runner では、
    // カーソルの形は読めない)
    let hover = hover_color();
    let mut color = 0;
    let lit = wait_for(LIMIT, || {
        color = p.open_button_color();
        color == hover
    });
    assert!(
        lit,
        "Open is {color:#08x}, not {hover:#08x} as under the cursor"
    );
    p.cancel();
}

#[test]
fn a_launcher_that_asks_for_a_maximized_window_gets_the_usual_one() {
    let Some(_screen) = Screen::take() else {
        return;
    };
    let s = Sandbox::new("picker-max");
    let (_, work) = primary();
    set_cursor(POINT {
        x: work.right - 100,
        y: work.bottom - 100,
    });
    let p = Picker::open_maximized(&s);
    // SAFETY: 窓が最大化されているかを読むだけ。
    let zoomed = || unsafe { IsZoomed(p.hwnd) }.as_bool();
    assert!(wait_for(LIMIT, || !zoomed()), "not maximized");
    let on_open = || inside(p.open_button(), cursor());
    assert!(wait_for(LIMIT, on_open), "the cursor is on Open");
    p.cancel();
}

#[test]
fn off_centers_the_window_and_leaves_the_cursor() {
    let Some(_screen) = Screen::take() else {
        return;
    };
    let s = Sandbox::new("picker-off");
    let off = json!({"v": 1, "openButtonAtCursor": false}).to_string();
    std::fs::write(s.settings_path(), off).unwrap();
    let (_, work) = primary();
    for at in places() {
        set_cursor(at);
        let p = Picker::open(&s);
        assert_eq!(cursor(), at, "the cursor is not moved");
        let r = p.window();
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let want = (
            (at.x - w / 2).clamp(work.left, (work.right - w).max(work.left)),
            (at.y - h / 2).clamp(work.top, (work.bottom - h).max(work.top)),
        );
        assert_eq!((r.left, r.top), want, "a link at {at:?}");
        p.cancel();
    }
}

/// 偽のブラウザを前に選んだことにした、一時フォルダ。
fn with_fake_browser(name: &str) -> (Sandbox, FakeBrowser) {
    let s = Sandbox::new(name);
    let browser = FakeBrowser::new();
    let last = json!({"version": 1, "last": {"browser": browser.exe, "profile": null}});
    std::fs::write(s.state_path(), last.to_string()).unwrap();
    (s, browser)
}

fn sleep_until(t: Instant) {
    std::thread::sleep(t.saturating_duration_since(Instant::now()));
}

/// 試験の間のダブルクリックの間隔。長くして、遅い runner でも「間のうち」と「過ぎた後」を分けられるようにする。
const DOUBLE_CLICK: Duration = Duration::from_millis(2000);
const MARGIN: Duration = Duration::from_millis(300);

#[test]
fn a_press_as_the_window_comes_up_does_not_open_but_a_later_one_does() {
    let Some(screen) = Screen::take() else {
        return;
    };
    screen.set_double_click(DOUBLE_CLICK.as_millis() as u32);
    let (s, _browser) = with_fake_browser("picker-guard");
    let (_, work) = primary();
    set_cursor(POINT {
        x: work.right - 100,
        y: work.bottom - 100,
    });
    let mut p = Picker::open(&s);
    p.click();
    p.assert_still_open(&s, "the second press of a double click");
    // 間を過ぎたら、同じ所でもう一度押すだけで開く
    sleep_until(p.shown + DOUBLE_CLICK + MARGIN);
    p.click();
    p.assert_opens(&s, "a press after the double-click time");
}

#[test]
fn a_press_right_after_an_ignored_one_opens() {
    let Some(screen) = Screen::take() else {
        return;
    };
    screen.set_double_click(DOUBLE_CLICK.as_millis() as u32);
    let (s, _browser) = with_fake_browser("picker-again");
    let (_, work) = primary();
    set_cursor(POINT {
        x: work.right - 100,
        y: work.bottom - 100,
    });
    let mut p = Picker::open(&s);
    // 守りの終わる少し前に押し (捨てられる)、終わってすぐ押し直す。2 つの間は間隔より短いので、Windows は 2 つめを
    // ダブルクリックとして届ける
    sleep_until(p.guard_end() - DOUBLE_CLICK / 2);
    let first = Instant::now();
    p.click();
    p.assert_still_open(&s, "a press while the button is guarded");
    sleep_until(p.guard_end() + MARGIN);
    p.click();
    assert!(first.elapsed() < DOUBLE_CLICK, "a double click to Windows");
    p.assert_opens(&s, "the press after the ignored one");
}

#[test]
fn enter_opens_at_once() {
    let Some(screen) = Screen::take() else {
        return;
    };
    // 守りの間を最長にしても、Enter は 1 度で効く
    screen.set_double_click(5000);
    let (s, _browser) = with_fake_browser("picker-enter");
    let p = Picker::open(&s);
    p.key(VK_RETURN.0);
    p.assert_opens(&s, "Enter as the window comes up");
}
