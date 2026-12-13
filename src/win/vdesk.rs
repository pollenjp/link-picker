//! 仮想デスクトップの公開の API (IVirtualDesktopManager) と COM の初期化。
//! 非公開の API (IVirtualDesktopManagerInternal など) は使わない。

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
use windows::core::GUID;

use crate::desktop::Guid;

/// COM を初期化し、抜けるときに戻す。
pub struct Com {
    initialized: bool,
}

impl Com {
    /// この thread の COM を STA で初期化する。
    pub fn init() -> Com {
        // SAFETY: この thread で 1 回だけ呼び、Drop で対にする。
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Com {
            initialized: hr.is_ok(),
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: init が通ったときだけ対にして呼ぶ。
            unsafe { CoUninitialize() };
        }
    }
}

/// IVirtualDesktopManager の包み。
pub struct Vdm(IVirtualDesktopManager);

impl Vdm {
    /// 作る。COM が使えなければ None。
    pub fn new() -> Option<Vdm> {
        // SAFETY: COM を初期化した thread で呼ぶ。
        unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL) }
            .ok()
            .map(Vdm)
    }

    /// 窓のある desktop。
    pub fn desktop_of(&self, hwnd: HWND) -> Option<Guid> {
        // SAFETY: hwnd が無効なら Err が返るだけ。
        unsafe { self.0.GetWindowDesktopId(hwnd) }
            .ok()
            .map(|g| Guid(g.to_u128()))
            .filter(|g| !g.is_nil())
    }

    /// 窓が今の desktop にあるか。
    pub fn is_on_current(&self, hwnd: HWND) -> Option<bool> {
        // SAFETY: hwnd が無効なら Err が返るだけ。
        unsafe { self.0.IsWindowOnCurrentVirtualDesktop(hwnd) }
            .ok()
            .map(|b| b.as_bool())
    }

    /// 自分の窓をほかの desktop へ動かす (ほかのプロセスの窓は動かせない)。
    pub fn move_to(&self, hwnd: HWND, id: Guid) -> windows::core::Result<()> {
        let guid = GUID::from_u128(id.0);
        // SAFETY: guid は呼んでいる間だけ生きていればよい。
        unsafe { self.0.MoveWindowToDesktop(hwnd, &guid) }
    }
}
