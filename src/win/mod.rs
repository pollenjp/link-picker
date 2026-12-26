//! Win32 の呼び出し。芯 (crate の直下の module) に値を渡すだけにする。

mod console;
mod history_store;
mod history_window;
mod icon;
mod install;
mod inventory;
mod lang;
mod mutex;
mod open;
mod picker;
mod picker_ui;
mod profile_icon;
mod reg;
mod settings;
mod shell;
mod shortcut;
mod theme;
mod tray;
mod vdesk;
mod wide;
mod wins;

use crate::cli::{self, Command};
use crate::text::cli::{cli_error, usage};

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
    let prefs = inventory::load_prefs();
    let lang = inventory::resolve_lang(&prefs);
    match cli::parse(&args, raw.as_deref()) {
        Ok(Command::List) => {
            let _com = vdesk::Com::init();
            console::emit(&inventory::listing(lang), false);
            0
        }
        Ok(Command::Help) => {
            console::emit(&usage(lang), false);
            0
        }
        Ok(Command::Version) => {
            console::emit(&version(), false);
            0
        }
        Ok(Command::NoArgs) => settings::window::run(lang),
        Ok(Command::Settings(rest)) => settings::run(&rest, lang),
        Ok(Command::Pick(url)) => picker::run(url, lang, &prefs),
        Ok(Command::History) => history_window::run(lang),
        Ok(Command::Tray) => tray::run_tray(),
        Ok(Command::TrayQuit) => tray::run_tray_quit(),
        Ok(Command::Install) => report(install::install(lang)),
        Ok(Command::Uninstall) => report(install::uninstall(lang)),
        Err(e) => {
            console::emit(&format!("{}\n\n{}", cli_error(lang, &e), usage(lang)), true);
            2
        }
    }
}
