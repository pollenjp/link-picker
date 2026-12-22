//! 選んだブラウザ・profile・desktop で URL を開く。
//!
//! - ほかの desktop を選んだら、選ぶ窓 (自分の窓) を MoveWindowToDesktop でその desktop へ動かして前に
//!   出し、Windows に desktop を移らせる。移れなければ Ctrl+Win+←→ を送る
//! - 今の desktop にその profile の窓があれば前に出してから開き (ブラウザは最後に前に出た窓に新しい
//!   タブを開く)、無ければ (前に出せなかったときも) `--new-window` で今の desktop に新しい窓を開く

use std::process::Command;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Gdi::{
    RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RedrawWindow,
};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LEFT, VK_LWIN, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, BringWindowToTop, DispatchMessageW, GWL_EXSTYLE, GetForegroundWindow,
    GetWindowLongPtrW, GetWindowThreadProcessId, IsIconic, LWA_ALPHA, MSG, PM_REMOVE, PeekMessageW,
    SW_RESTORE, SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW,
    ShowWindowAsync, TranslateMessage, WS_EX_LAYERED,
};

use super::reg;
use super::vdesk::Vdm;
use super::wins::{self, BrowserWindow};
use crate::aumid::profile_dir_for;
use crate::browser::Browser;
use crate::desktop::{Desktop, Guid};
use crate::launch::{chromium_args, plain_args};
use crate::profile::Profile;
use crate::text::Lang;
use crate::text::picker as text;

/// 開く頼み。
pub struct Request<'a> {
    /// 字の言語。
    pub lang: Lang,
    /// 選ぶ窓。
    pub picker: HWND,
    /// 開く URL。
    pub url: &'a str,
    /// 開くブラウザ。
    pub browser: &'a Browser,
    /// 開く profile (profile の分からないブラウザは None)。
    pub profile: Option<&'a Profile>,
    /// 移る先の desktop (今の desktop で開くなら None)。
    pub target: Option<&'a Desktop>,
    /// desktop の並び (Task View の順)。
    pub desktops: &'a [Desktop],
    /// 選ぶ窓を出した desktop。
    pub start: Option<Guid>,
    /// 仮想デスクトップの API。
    pub vdm: Option<&'a Vdm>,
}

/// この thread の窓のメッセージを流す (待っている間も窓が応えるように)。
fn pump() {
    let mut msg = MSG::default();
    // SAFETY: この thread のメッセージを取り出して配るだけ。
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// `done` が true になるまで、メッセージを流しながら `limit` まで待つ。
fn wait_until(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        pump();
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// 自分の窓を手前に出す。通らなければ、手前の窓の thread とつないで出し直す。
pub fn force_foreground(hwnd: HWND) {
    // SAFETY: 自分の窓を前に出すだけ。つないだ入力は必ず外す。
    unsafe {
        if SetForegroundWindow(hwnd).as_bool() && GetForegroundWindow() == hwnd {
            return;
        }
        let foreground = GetForegroundWindow();
        let their = GetWindowThreadProcessId(foreground, None);
        let ours = GetCurrentThreadId();
        if their != 0 && their != ours {
            let _ = AttachThreadInput(ours, their, true);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            let _ = AttachThreadInput(ours, their, false);
        }
    }
}

/// 窓の透明度を変える (255 で元に戻す)。
pub fn set_alpha(hwnd: HWND, alpha: u8) {
    // SAFETY: 自分の窓の拡張スタイルを変えるだけ。
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let layered = WS_EX_LAYERED.0 as isize;
        if alpha == u8::MAX {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex & !layered);
            let _ = RedrawWindow(
                Some(hwnd),
                None,
                None,
                RDW_ERASE | RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN,
            );
        } else {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | layered);
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
        }
    }
}

fn key(vk: VIRTUAL_KEY, up: bool, extended: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Ctrl+Win+→ (right) か Ctrl+Win+← を送る。
fn send_switch_keys(right: bool) {
    let arrow = if right { VK_RIGHT } else { VK_LEFT };
    let inputs = [
        key(VK_CONTROL, false, false),
        key(VK_LWIN, false, true),
        key(arrow, false, true),
        key(arrow, true, true),
        key(VK_LWIN, true, true),
        key(VK_CONTROL, true, false),
    ];
    // SAFETY: inputs は呼んでいる間だけ生きていればよい。
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
}

/// 選ぶ窓を `target` へ動かし、その desktop へ移る。
fn switch_to(req: &Request<'_>, target: &Desktop, vdm: &Vdm) -> Result<(), String> {
    let picker = req.picker;
    vdm.move_to(picker, target.id)
        .map_err(|e| text::cannot_move_window(req.lang, &target.label(req.lang), &e.to_string()))?;
    let arrived = || vdm.is_on_current(picker) == Some(true);

    // 前に出た窓のある desktop へ Windows が移る。
    wait_until(Duration::from_millis(30), || false);
    // SAFETY: 自分の窓を前に出すだけ。
    unsafe {
        let _ = SetForegroundWindow(picker);
    }
    if wait_until(Duration::from_secs(1), arrived) {
        return Ok(());
    }

    // 移らなければ、Task View の並びの差の数だけ Ctrl+Win+←→ を送る。
    let from = reg::current_desktop().or(req.start);
    let from_index = from.and_then(|id| req.desktops.iter().position(|d| d.id == id));
    let to_index = req.desktops.iter().position(|d| d.id == target.id);
    if let (Some(from_index), Some(to_index)) = (from_index, to_index) {
        for _ in 0..from_index.abs_diff(to_index) {
            let before = reg::current_desktop();
            send_switch_keys(to_index > from_index);
            wait_until(Duration::from_secs(1), || reg::current_desktop() != before);
        }
        if wait_until(Duration::from_secs(1), arrived) {
            // キーで移ると、選ぶ窓が手前の窓でなくなっていることがある。
            force_foreground(picker);
            return Ok(());
        }
    }

    // 移れなかった。選ぶ窓を元の desktop へ戻す。
    if let Some(start) = req.start {
        let _ = vdm.move_to(picker, start);
    }
    Err(text::could_not_switch(req.lang, &target.label(req.lang)))
}

/// 今の desktop にある、選んだ profile の窓 (手前のもの)。
fn find_window(req: &Request<'_>, here: Option<Guid>) -> Option<BrowserWindow> {
    let on_current = |w: &BrowserWindow| {
        req.vdm.and_then(|v| v.is_on_current(w.hwnd)) == Some(true)
            || (here.is_some() && w.info.desktop == here)
    };
    let same_profile = |w: &BrowserWindow| match req.profile {
        Some(profile) => {
            w.info
                .aumid
                .as_deref()
                .and_then(|aumid| profile_dir_for(aumid, &req.browser.profiles))
                == Some(profile.dir.as_str())
        }
        None => true,
    };
    wins::browser_windows(std::slice::from_ref(req.browser), req.vdm)
        .into_iter()
        .find(|w| same_profile(w) && on_current(w))
}

/// ほかのプロセスの窓を (最小化なら戻して) 前に出す。手前の窓になったら true。
fn bring_to_front(window: &BrowserWindow) -> bool {
    // SAFETY: ほかのプロセスの窓を戻して前に出すだけ (選ぶ窓が手前の窓の権利を持っている間に呼ぶ)。
    // 戻すのは非同期にする (ブラウザの UI の thread が固まっていても待たない)。
    unsafe {
        let _ = AllowSetForegroundWindow(window.pid);
        if IsIconic(window.hwnd).as_bool() {
            let _ = ShowWindowAsync(window.hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window.hwnd);
    }
    // SAFETY: 手前の窓を読むだけ。
    wait_until(Duration::from_millis(500), || unsafe {
        GetForegroundWindow() == window.hwnd
    })
}

/// 開く。開けなければ選ぶ窓を見えるように戻して、わけを返す。
pub fn open(req: &Request<'_>) -> Result<(), String> {
    set_alpha(req.picker, 0);
    let result = open_hidden(req);
    if result.is_err() {
        set_alpha(req.picker, u8::MAX);
        // SAFETY: 自分の窓を前に出すだけ。
        unsafe {
            let _ = SetForegroundWindow(req.picker);
        }
    }
    result
}

/// 履歴ウィンドウの `Shift+Enter` 用: 今の仮想デスクトップで指定したブラウザ・profile を直接開く。
pub fn open_in_current_desktop(
    lang: Lang,
    owner: HWND,
    url: &str,
    browser: &Browser,
    profile: Option<&Profile>,
    vdm: Option<&Vdm>,
) -> Result<(), String> {
    let start = vdm
        .and_then(|v| v.desktop_of(owner))
        .or_else(reg::current_desktop);
    open(&Request {
        lang,
        picker: owner,
        url,
        browser,
        profile,
        target: None,
        desktops: &[],
        start,
        vdm,
    })
}

fn open_hidden(req: &Request<'_>) -> Result<(), String> {
    let here = match req.target {
        Some(target) => {
            let vdm = req.vdm.ok_or(text::no_desktop_api(req.lang))?;
            switch_to(req, target, vdm)?;
            Some(target.id)
        }
        None => req.start,
    };

    // 前に出せなければ、ブラウザが別の desktop の窓にタブを開きうるので、新しい窓で開く。
    let in_front = find_window(req, here).is_some_and(|window| bring_to_front(&window));
    let args = if req.browser.known.is_some() {
        chromium_args(req.profile.map(|p| p.dir.as_str()), !in_front, req.url)
    } else {
        plain_args(req.url)
    };
    let mut child = Command::new(&req.browser.exe)
        .args(&args)
        .spawn()
        .map_err(|e| text::cannot_start(req.lang, &req.browser.name, &e.to_string()))?;

    // 手前の窓の権利を持ったまま、ブラウザが前に出るか、起こしたプロセスが (動いているブラウザへ
    // 渡し終えて) 終わるまで待つ。
    wait_until(Duration::from_secs(5), || {
        // SAFETY: 手前の窓を読むだけ。
        let foreground = unsafe { GetForegroundWindow() };
        matches!(child.try_wait(), Ok(Some(_)))
            || (!foreground.is_invalid() && foreground != req.picker)
    });
    Ok(())
}
