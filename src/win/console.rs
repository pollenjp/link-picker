//! CLI の出力の出し先。
//!
//! GUI の exe なので、標準出力がパイプかファイルならそこへ、そうでなければ親のコンソールにつないで
//! 出す。どちらも無ければメッセージボックスで出す。
//!
//! パイプ・ファイルへは、親のコンソールの出力の code page で書く。PowerShell は native のコマンドの
//! 出力を `[Console]::OutputEncoding` (= コンソールの出力の code page。日本語の Windows の既定は 932) で
//! 読むので、UTF-8 で書くと化ける。親にコンソールが無ければ (WSL の interop など) UTF-8 で書く。

use std::io::Write;
use std::os::windows::io::IntoRawHandle;
use std::sync::OnceLock;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Globalization::{CP_UTF8, WideCharToMultiByte};
use windows::Win32::Storage::FileSystem::{FILE_TYPE_DISK, FILE_TYPE_PIPE, GetFileType};
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, FreeConsole, GetConsoleOutputCP, GetStdHandle,
    STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};
use windows::core::{HSTRING, PCSTR, w};

#[derive(Clone, Copy)]
enum Sink {
    /// 標準出力がパイプかファイル。字はこの code page で書く。
    Redirected { code_page: u32 },
    /// 親のコンソールにつないだ (Rust の標準出力は WriteConsoleW で書く)。
    Console,
    /// 出す先が無い。
    None,
}

/// 親のコンソールの出力の code page。親にコンソールが無ければ UTF-8。
fn parent_console_code_page() -> u32 {
    // SAFETY: 親のコンソールにつないで code page を読み、すぐ離れる。
    unsafe {
        if AttachConsole(ATTACH_PARENT_PROCESS).is_ok() {
            let code_page = GetConsoleOutputCP();
            let _ = FreeConsole();
            if code_page != 0 {
                return code_page;
            }
        }
    }
    CP_UTF8
}

/// 文を code page の字にする (できなければ UTF-8 のまま)。
fn encode(text: &str, code_page: u32) -> Vec<u8> {
    if code_page == CP_UTF8 || text.is_empty() {
        return text.as_bytes().to_vec();
    }
    let wide: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: 1 回目で要る長さを聞き、その長さの buffer に書かせる。
    unsafe {
        let needed = WideCharToMultiByte(code_page, 0, &wide, None, PCSTR::null(), None);
        if needed <= 0 {
            return text.as_bytes().to_vec();
        }
        let mut buf = vec![0u8; needed as usize];
        let written = WideCharToMultiByte(code_page, 0, &wide, Some(&mut buf), PCSTR::null(), None);
        if written <= 0 {
            return text.as_bytes().to_vec();
        }
        buf.truncate(written as usize);
        buf
    }
}

/// 出し先 (1 度だけ決める。親のコンソールにつなぐのは 1 度しかできないので、2 度目の出力も同じ所へ出す)。
fn sink() -> Sink {
    static SINK: OnceLock<Sink> = OnceLock::new();
    *SINK.get_or_init(prepare)
}

fn prepare() -> Sink {
    // SAFETY: 標準ハンドルを読み、親のコンソールにつなぐだけ。
    unsafe {
        if let Ok(handle) = GetStdHandle(STD_OUTPUT_HANDLE)
            && !handle.is_invalid()
            && !handle.0.is_null()
        {
            let kind = GetFileType(handle);
            if kind == FILE_TYPE_PIPE || kind == FILE_TYPE_DISK {
                return Sink::Redirected {
                    code_page: parent_console_code_page(),
                };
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

/// 文を出す。`error` ならエラーとして出す (コンソールでは標準エラー、メッセージボックスはエラーの印)。
pub fn emit(text: &str, error: bool) {
    let mut body = text.to_string();
    if !body.ends_with('\n') {
        body.push('\n');
    }
    match sink() {
        Sink::None => message_box(None, text, error),
        Sink::Redirected { code_page } => {
            // `| Out-String` はパイプの標準出力しか受けないので、エラーも標準出力へ書く (終了コードで分かる)。
            let mut out = std::io::stdout().lock();
            let _ = out.write_all(&encode(&body, code_page));
            let _ = out.flush();
        }
        Sink::Console => {
            // シェルはもうプロンプトを出しているので、行を改めてから出す。
            body.insert(0, '\n');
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
