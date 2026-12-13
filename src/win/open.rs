//! 選んだブラウザ・profile・desktop で URL を開く。
//!
//! - ほかの desktop を選んだら、選ぶ窓 (自分の窓) を MoveWindowToDesktop でその desktop へ動かして前に
//!   出し、Windows に desktop を移らせる。移れなければ Ctrl+Win+←→ を送る
//! - 今の desktop にその profile の窓があれば前に出してから開き (ブラウザは最後に前に出た窓に新しい
//!   タブを開く)、無ければ `--new-window` で今の desktop に新しい窓を開く

use std::process::Command;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Gdi::{
    RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RedrawWindow,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LEFT, VK_LWIN, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, DispatchMessageW, GWL_EXSTYLE, GetForegroundWindow,
    GetWindowLongPtrW, IsIconic, LWA_ALPHA, MSG, PM_REMOVE, PeekMessageW, SW_RESTORE,
    SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW, ShowWindow,
    TranslateMessage, WS_EX_LAYERED,
};

use super::reg;
use super::vdesk::Vdm;
use super::wins::{self, BrowserWindow};
use crate::aumid::profile_dir_for;
use crate::browser::Browser;
use crate::desktop::{Desktop, Guid};
use crate::launch::{chromium_args, plain_args};
use crate::profile::Profile;

/// 開く頼み。
pub struct Request<'a> {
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
        .map_err(|e| format!("選ぶ窓を{}へ動かせません: {e}", target.label()))?;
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
            // SAFETY: 自分の窓を前に出すだけ。
            unsafe {
                let _ = SetForegroundWindow(picker);
            }
            return Ok(());
        }
    }

    // 移れなかった。選ぶ窓を元の desktop へ戻す。
    if let Some(start) = req.start {
        let _ = vdm.move_to(picker, start);
    }
    Err(format!("{}へ移れませんでした", target.label()))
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

fn bring_to_front(window: &BrowserWindow) {
    // SAFETY: ほかのプロセスの窓を戻して前に出すだけ (選ぶ窓が手前の窓の権利を持っている間に呼ぶ)。
    unsafe {
        let _ = AllowSetForegroundWindow(window.pid);
        if IsIconic(window.hwnd).as_bool() {
            let _ = ShowWindow(window.hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window.hwnd);
    }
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

fn open_hidden(req: &Request<'_>) -> Result<(), String> {
    let here = match req.target {
        Some(target) => {
            let vdm = req
                .vdm
                .ok_or("仮想デスクトップの API を使えないので、ほかの desktop へ移れません")?;
            switch_to(req, target, vdm)?;
            Some(target.id)
        }
        None => req.start,
    };

    let found = find_window(req, here);
    if let Some(window) = &found {
        bring_to_front(window);
    }
    let args = match req.profile {
        Some(profile) => chromium_args(&profile.dir, found.is_none(), req.url),
        None => plain_args(req.url),
    };
    let mut child = Command::new(&req.browser.exe)
        .args(&args)
        .spawn()
        .map_err(|e| format!("{} を起こせません: {e}", req.browser.name))?;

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
