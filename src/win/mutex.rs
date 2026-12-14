//! 名前付きの mutex。

use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows::core::HSTRING;

/// 名前付きの mutex `name` を `wait` まで待って持ち、`f` を走らせる。取れなければ持たずに走らせる。
pub fn with_lock<T>(name: &str, wait: Duration, f: impl FnOnce() -> T) -> T {
    // SAFETY: 作った handle は必ず閉じ、持ったときだけ放す。
    let handle: Option<HANDLE> = unsafe { CreateMutexW(None, false, &HSTRING::from(name)) }.ok();
    let held = handle.is_some_and(|h| {
        let ms = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: 開いた mutex を待つだけ。
        let r = unsafe { WaitForSingleObject(h, ms) };
        r == WAIT_OBJECT_0 || r == WAIT_ABANDONED
    });
    let out = f();
    if let Some(h) = handle {
        // SAFETY: 持っているときだけ放し、handle を閉じる。
        unsafe {
            if held {
                let _ = ReleaseMutex(h);
            }
            let _ = CloseHandle(h);
        }
    }
    out
}

/// 名前付きの mutex を、プロセスが終わるまで持つ (ログオンごとに 1 つの窓)。持てたら true、ほかのプロセスが
/// 持っていれば false。mutex を作れないときは true (窓を開くのを止めない)。
pub fn hold_for_process(name: &str) -> bool {
    // SAFETY: 名前は呼んでいる間だけ生きていればよい。持てたときは handle を閉じずにおく (プロセスが終わると放す)。
    unsafe {
        let Ok(h) = CreateMutexW(None, false, &HSTRING::from(name)) else {
            return true;
        };
        let r = WaitForSingleObject(h, 0);
        if r == WAIT_OBJECT_0 || r == WAIT_ABANDONED {
            return true;
        }
        let _ = CloseHandle(h);
        false
    }
}
