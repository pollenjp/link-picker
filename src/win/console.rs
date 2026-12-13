//! CLI の出力の出し先。
//!
//! GUI の exe なので、標準出力がパイプかファイルならそこへ、そうでなければ親のコンソールにつないで
//! 出す。どちらも無ければメッセージボックスで出す。

use std::io::Write;
use std::os::windows::io::IntoRawHandle;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{FILE_TYPE_DISK, FILE_TYPE_PIPE, GetFileType};
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    SetStdHandle,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};
use windows::core::{HSTRING, w};

enum Sink {
    /// 標準出力がパイプかファイル。
    Redirected,
    /// 親のコンソールにつないだ。
    Console,
    /// 出す先が無い。
    None,
}

fn prepare() -> Sink {
    // SAFETY: 標準ハンドルを読み、親のコンソールにつなぐだけ。
    unsafe {
        if let Ok(handle) = GetStdHandle(STD_OUTPUT_HANDLE) {
            if !handle.is_invalid() && !handle.0.is_null() {
                let kind = GetFileType(handle);
                if kind == FILE_TYPE_PIPE || kind == FILE_TYPE_DISK {
                    return Sink::Redirected;
                }
            }
        }
        if AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            return Sink::None;
        }
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONOUT$")
        {
            Ok(file) => {
                let handle = HANDLE(file.into_raw_handle());
                let _ = SetStdHandle(STD_OUTPUT_HANDLE, handle);
                let _ = SetStdHandle(STD_ERROR_HANDLE, handle);
                Sink::Console
            }
            Err(_) => Sink::None,
        }
    }
}

/// 文を出す。`error` なら標準エラー (メッセージボックスはエラーの印)。
pub fn emit(text: &str, error: bool) {
    let sink = prepare();
    let mut body = text.to_string();
    if !body.ends_with('\n') {
        body.push('\n');
    }
    match sink {
        Sink::None => message_box(None, text, error),
        Sink::Redirected | Sink::Console => {
            if matches!(sink, Sink::Console) {
                // シェルはもうプロンプトを出しているので、行を改めてから出す。
                body.insert(0, '\n');
            }
            if error {
                let mut err = std::io::stderr().lock();
                let _ = err.write_all(body.as_bytes());
                let _ = err.flush();
            } else {
                let mut out = std::io::stdout().lock();
                let _ = out.write_all(body.as_bytes());
                let _ = out.flush();
            }
        }
    }
}

/// メッセージボックスで出す。
pub fn message_box(owner: Option<windows::Win32::Foundation::HWND>, text: &str, error: bool) {
    let icon = if error {
        MB_ICONERROR
    } else {
        MB_ICONINFORMATION
    };
    // SAFETY: 文字列は呼んでいる間だけ生きていればよい。
    unsafe {
        MessageBoxW(
            owner,
            &HSTRING::from(text),
            w!("link-picker"),
            icon | MB_OK | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}
