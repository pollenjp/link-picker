//! Win32 の呼び出し。芯 (crate の直下の module) に値を渡すだけにする。

mod console;
mod install;
mod inventory;
mod open;
mod picker;
mod reg;
mod vdesk;
mod wide;
mod wins;

use crate::cli::{self, Command, USAGE};

fn version() -> String {
    format!("link-picker {}", env!("CARGO_PKG_VERSION"))
}

fn report(result: Result<String, String>) -> i32 {
    match result {
        Ok(text) => {
            console::emit(&text, false);
            0
        }
        Err(text) => {
            console::emit(&text, true);
            1
        }
    }
}

/// exe の入口。
pub fn main() -> i32 {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let raw = wide::command_line();
    match cli::parse(&args, raw.as_deref()) {
        Ok(Command::List) => {
            let _com = vdesk::Com::init();
            console::emit(&inventory::listing(), false);
            0
        }
        Ok(Command::Help) => {
            console::emit(USAGE, false);
            0
        }
        Ok(Command::Version) => {
            console::emit(&version(), false);
            0
        }
        Ok(Command::NoArgs) => {
            console::message_box(None, &format!("{}\n\n{USAGE}", version()), false);
            0
        }
        Ok(Command::Pick(url)) => picker::run(url),
        Ok(Command::Install) => report(install::install()),
        Ok(Command::Uninstall) => report(install::uninstall()),
        Err(e) => {
            console::emit(&format!("{e}\n\n{USAGE}"), true);
            2
        }
    }
}
