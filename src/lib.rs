//! link-picker: リンクを開くブラウザ・profile と仮想デスクトップを選ぶ。
//!
//! 直下の module は Windows に依らない芯で、Linux でも `cargo test` で確かめる。
//! `win` は Win32 の呼び出しを包む。

pub mod aumid;
pub mod browser;
pub mod cli;
pub mod desktop;
pub mod history;
pub mod hotkey;
pub mod launch;
pub mod listing;
pub mod model;
pub mod picker_fmt;
pub mod placement;
pub mod profile;
pub mod register;
pub mod settings;
pub mod shortcut;
pub mod state;
pub mod text;
pub mod url;

#[cfg(windows)]
mod win;

/// exe の入口。終了コードを返す。
pub fn run() -> i32 {
    #[cfg(windows)]
    {
        win::main()
    }
    #[cfg(not(windows))]
    {
        eprintln!("link-picker は Windows 専用です");
        1
    }
}
