//! UTF-16 の文字列と、プロセスのコマンドライン・環境変数。

use windows::Win32::System::Environment::{ExpandEnvironmentStringsW, GetCommandLineW};
use windows::core::HSTRING;

/// NUL で終わる UTF-16 を String にする。
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// 生のコマンドライン。
pub fn command_line() -> Option<String> {
    // SAFETY: GetCommandLineW はプロセスの間ずっと有効な文字列を返す。
    unsafe { GetCommandLineW().to_string().ok() }
}

/// `%NAME%` を環境変数の値にする (REG_EXPAND_SZ の登録のため)。
pub fn expand_env(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let src = HSTRING::from(s);
    // SAFETY: 1 回目で要る長さを聞き、その長さの buffer に書かせる。
    unsafe {
        let needed = ExpandEnvironmentStringsW(&src, None);
        if needed == 0 {
            return s.to_string();
        }
        let mut buf = vec![0u16; needed as usize];
        let written = ExpandEnvironmentStringsW(&src, Some(&mut buf));
        if written == 0 || written > needed {
            return s.to_string();
        }
        from_wide(&buf)
    }
}
