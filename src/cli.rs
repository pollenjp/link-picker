//! 引数の読み。
//!
//! 登録したコマンド (`"<exe>" --single-argument %1`) で起こされたときは、`--single-argument` の後ろの
//! 生のコマンドラインの残りを 1 つの URL として読む (Chrome・Edge と同じ形)。`"` を含む URL が引用を
//! 抜けて引数を足すのを防ぐ。

use crate::url::{UrlError, validate_url};

/// 登録したコマンドが URL の前に置くスイッチ。
pub const SINGLE_ARGUMENT: &str = "--single-argument";

/// 引数から決まる動き。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// 選ぶ窓を出して URL を開く。
    Pick(String),
    /// 履歴ウィンドウを開く。
    History,
    /// システムトレイに常駐する。
    Tray,
    /// 常駐しているシステムトレイを終了する。
    TrayQuit,
    /// 見つけたブラウザ・profile・desktop・窓を出す。
    List,
    /// 置いて登録する。
    Install,
    /// 登録を消して外す。
    Uninstall,
    /// 使い方を出す。
    Help,
    /// 版を出す。
    Version,
    /// `--settings` (後ろの引数)。
    Settings(Vec<String>),
    /// 引数なし。
    NoArgs,
}

/// 設定のスイッチ (最初の引数のときだけ効く)。
pub const SETTINGS: &str = "--settings";
/// 履歴ウィンドウのスイッチ。
pub const HISTORY: &str = "--history";
/// システムトレイ常駐のスイッチ。
pub const TRAY: &str = "--tray";
/// システムトレイ終了のスイッチ。
pub const TRAY_QUIT: &str = "--tray-quit";

/// 引数の誤り。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// URL を断った。
    Url(UrlError),
    /// 知らないスイッチ。
    Unknown(String),
    /// 引数が多すぎる。
    TooMany,
}

/// 生のコマンドラインから `--single-argument` の後ろの残りを取り出す。
///
/// program の語 (引用されていれば次の `"` まで、なければ空白まで) を飛ばし、空白の後に
/// `--single-argument` と空白 1 つが続くときだけ、その後ろを返す。
pub fn single_argument_rest(raw: &str) -> Option<&str> {
    let s = raw.trim_start_matches([' ', '\t']);
    let after_program = match s.strip_prefix('"') {
        Some(quoted) => &quoted[quoted.find('"')? + 1..],
        None => &s[s.find([' ', '\t']).unwrap_or(s.len())..],
    };
    let after_switch = after_program
        .trim_start_matches([' ', '\t'])
        .strip_prefix(SINGLE_ARGUMENT)?;
    let mut chars = after_switch.chars();
    match chars.next() {
        Some(' ' | '\t') => Some(chars.as_str()),
        _ => None,
    }
}

/// 前後の `"` を 1 組だけ外す (手で `--single-argument "<URL>"` と打ったときのため)。
fn strip_one_pair_of_quotes(s: &str) -> &str {
    let t = s.trim();
    t.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(t)
}

/// 引数 (program の名前を除く) を読む。
///
/// `raw_command_line` は生のコマンドライン (Windows の `GetCommandLineW`)。無ければ
/// `--single-argument` の後ろの引数を空白でつないで URL とする。
pub fn parse(args: &[String], raw_command_line: Option<&str>) -> Result<Command, CliError> {
    let Some(first) = args.first() else {
        return Ok(Command::NoArgs);
    };
    if first == SINGLE_ARGUMENT {
        let url = match raw_command_line.and_then(single_argument_rest) {
            Some(rest) => strip_one_pair_of_quotes(rest).to_string(),
            None => args[1..].join(" "),
        };
        return validate_url(&url).map(Command::Pick).map_err(CliError::Url);
    }
    if first == SETTINGS {
        return Ok(Command::Settings(args[1..].to_vec()));
    }
    let command = match first.as_str() {
        "--history" | "history" => Command::History,
        "--tray" => Command::Tray,
        "--tray-quit" => Command::TrayQuit,
        "--list" | "list" => Command::List,
        "install" => Command::Install,
        "uninstall" => Command::Uninstall,
        "-h" | "--help" | "/?" => Command::Help,
        "-V" | "--version" => Command::Version,
        other if other.starts_with('-') => return Err(CliError::Unknown(other.to_string())),
        other => Command::Pick(validate_url(other).map_err(CliError::Url)?),
    };
    if args.len() > 1 {
        return Err(CliError::TooMany);
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn single_argument_keeps_quotes_and_spaces() {
        let raw = r#""C:\Program Files\lp\link-picker.exe" --single-argument https://e.com/a"b c"#;
        assert_eq!(single_argument_rest(raw), Some(r#"https://e.com/a"b c"#));
    }

    #[test]
    fn single_argument_with_bare_program() {
        let raw = r"C:\lp\link-picker.exe --single-argument https://e.com";
        assert_eq!(single_argument_rest(raw), Some("https://e.com"));
    }

    #[test]
    fn single_argument_absent() {
        assert_eq!(single_argument_rest(r#""C:\lp.exe" https://e.com"#), None);
        assert_eq!(
            single_argument_rest(r#""C:\lp.exe" --single-argumentX https://e.com"#),
            None
        );
        assert_eq!(single_argument_rest(r#""C:\lp.exe""#), None);
    }

    #[test]
    fn parse_single_argument_uses_raw_rest() {
        let raw = r#""C:\lp.exe" --single-argument https://e.com/a"b c"#;
        let a = args(&["--single-argument", "https://e.com/ab", "c"]);
        assert_eq!(
            parse(&a, Some(raw)),
            Ok(Command::Pick(r#"https://e.com/a"b c"#.to_string()))
        );
    }

    #[test]
    fn parse_single_argument_strips_one_pair_of_quotes() {
        let raw = r#""C:\lp.exe" --single-argument "https://e.com/a b""#;
        let a = args(&["--single-argument", "https://e.com/a b"]);
        assert_eq!(
            parse(&a, Some(raw)),
            Ok(Command::Pick("https://e.com/a b".to_string()))
        );
    }

    #[test]
    fn parse_single_argument_without_raw_joins_args() {
        let a = args(&["--single-argument", "https://e.com/a", "b"]);
        assert_eq!(
            parse(&a, None),
            Ok(Command::Pick("https://e.com/a b".to_string()))
        );
    }

    #[test]
    fn parse_single_argument_rejects_bad_url() {
        let raw = r#""C:\lp.exe" --single-argument file:///C:/x"#;
        let a = args(&["--single-argument", "file:///C:/x"]);
        assert!(matches!(
            parse(&a, Some(raw)),
            Err(CliError::Url(UrlError::NotHttp(_)))
        ));
    }

    #[test]
    fn parse_commands() {
        assert_eq!(parse(&args(&[]), None), Ok(Command::NoArgs));
        assert_eq!(parse(&args(&["--history"]), None), Ok(Command::History));
        assert_eq!(parse(&args(&["history"]), None), Ok(Command::History));
        assert_eq!(parse(&args(&["--tray"]), None), Ok(Command::Tray));
        assert_eq!(parse(&args(&["--tray-quit"]), None), Ok(Command::TrayQuit));
        assert_eq!(parse(&args(&["--list"]), None), Ok(Command::List));
        assert_eq!(parse(&args(&["list"]), None), Ok(Command::List));
        assert_eq!(parse(&args(&["install"]), None), Ok(Command::Install));
        assert_eq!(parse(&args(&["uninstall"]), None), Ok(Command::Uninstall));
        assert_eq!(parse(&args(&["-h"]), None), Ok(Command::Help));
        assert_eq!(parse(&args(&["--help"]), None), Ok(Command::Help));
        assert_eq!(parse(&args(&["--version"]), None), Ok(Command::Version));
        assert_eq!(
            parse(&args(&["--settings"]), None),
            Ok(Command::Settings(vec![]))
        );
        assert_eq!(
            parse(&args(&["--settings", "set", "lang", "ja"]), None),
            Ok(Command::Settings(args(&["set", "lang", "ja"])))
        );
        assert_eq!(
            parse(&args(&["https://e.com"]), None),
            Ok(Command::Pick("https://e.com".to_string()))
        );
    }

    #[test]
    fn parse_errors() {
        assert_eq!(
            parse(&args(&["--bogus"]), None),
            Err(CliError::Unknown("--bogus".to_string()))
        );
        assert_eq!(
            parse(&args(&["https://a.com", "https://b.com"]), None),
            Err(CliError::TooMany)
        );
        assert_eq!(parse(&args(&["--list", "x"]), None), Err(CliError::TooMany));
        assert!(matches!(
            parse(&args(&["file:///x"]), None),
            Err(CliError::Url(UrlError::NotHttp(_)))
        ));
    }
}
