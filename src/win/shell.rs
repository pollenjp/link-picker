//! シェルへの頼み: 設定の画面・フォルダを開く、関連付けが変わったと知らせる。

use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// `target` (URI・フォルダ) を開く。開けなければ ShellExecute の返した値。
pub fn open(target: &str) -> Result<(), String> {
    let target = HSTRING::from(target);
    // SAFETY: 文字列は呼んでいる間だけ生きていればよい。
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &target,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = result.0 as isize;
    if code > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecute: {code}"))
    }
}

/// 関連付けが変わったことをシェルに知らせる。
pub fn notify_assoc_changed() {
    // SAFETY: 関連付けが変わったことを shell に知らせるだけ。
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
}
