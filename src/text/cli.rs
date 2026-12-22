//! コマンドの字: 使い方・引数の誤り・`--list`・`install`・`uninstall`。

use super::Lang;
use crate::cli::CliError;
use crate::url::UrlError;

/// 使い方の文。
pub fn usage(lang: Lang) -> String {
    match lang {
        Lang::En => "\
Usage:
  link-picker <URL>      shows the window to pick a browser profile and a desktop, and opens the URL there
  link-picker --history  opens the link history window
  link-picker --tray     keeps link-picker in the system tray with the global shortcut
  link-picker --tray-quit
                         stops the running system tray instance
  link-picker --list     prints the browsers, profiles, desktops and browser windows it finds
  link-picker --settings …
                         the settings (link-picker --settings help)
  link-picker install    copies itself to %LOCALAPPDATA%\\Programs\\link-picker, registers that copy, adds
                         Link Picker to the Start menu and opens the default apps settings
  link-picker uninstall  removes the registration, the Start menu shortcut, the settings, the saved choice
                         and the copy
  link-picker --help     prints this usage
  link-picker --version  prints the version

Where the MSI installer installed link-picker, install and uninstall refuse: use the MSI instead.
In PowerShell, add `| Out-String` to wait for it and see its output (it is a GUI program)."
            .to_string(),
        Lang::Ja => "\
使い方:
  link-picker <URL>      開くブラウザ・profile と desktop を選ぶ窓を出して開く
  link-picker --history  開いたページの履歴ウィンドウを開く
  link-picker --tray     システムトレイに常駐し、グローバルショートカットで履歴を開く
  link-picker --tray-quit
                         常駐しているシステムトレイを終了する
  link-picker --list     見つけたブラウザ・profile・desktop・ブラウザの窓を出す
  link-picker --settings …
                         設定 (link-picker --settings help)
  link-picker install    %LOCALAPPDATA%\\Programs\\link-picker に置いて登録し、スタートメニューに置いて、
                         既定のアプリの設定を開く
  link-picker uninstall  登録・スタートメニューのショートカット・設定と控え・置いた exe を消す
  link-picker --help     この使い方を出す
  link-picker --version  版を出す

MSI のインストーラーで入れたときは、install と uninstall は断る (MSI を使う)。
PowerShell で出力を受けるときは `| Out-String` を付ける (GUI の exe なので、そのままだと待たない)。"
            .to_string(),
    }
}

/// 引数の誤り。
pub fn cli_error(lang: Lang, error: &CliError) -> String {
    match (lang, error) {
        (_, CliError::Url(e)) => url_error(lang, e),
        (Lang::En, CliError::Unknown(arg)) => format!("Unknown argument: {arg}"),
        (Lang::Ja, CliError::Unknown(arg)) => format!("知らない引数です: {arg}"),
        (Lang::En, CliError::TooMany) => "Too many arguments (one URL at most)".to_string(),
        (Lang::Ja, CliError::TooMany) => "引数が多すぎます (URL は 1 つだけ渡せます)".to_string(),
    }
}

/// URL を断ったわけ。
pub fn url_error(lang: Lang, error: &UrlError) -> String {
    match (lang, error) {
        (Lang::En, UrlError::Empty) => "The URL is empty".to_string(),
        (Lang::Ja, UrlError::Empty) => "URL が空です".to_string(),
        (Lang::En, UrlError::NotHttp(url)) => {
            format!("Not opened: not an http or https URL: {url}")
        }
        (Lang::Ja, UrlError::NotHttp(url)) => {
            format!("http・https の URL でないので開きません: {url}")
        }
        (Lang::En, UrlError::ControlChar) => {
            "Not opened: the URL contains a control character, such as a line break".to_string()
        }
        (Lang::Ja, UrlError::ControlChar) => {
            "URL に改行などの制御文字が入っているので開きません".to_string()
        }
    }
}

/// `--list` の字。
#[derive(Debug, PartialEq, Eq)]
pub struct ListingText {
    /// ブラウザの節の見出し (後ろに件数)。
    pub browsers: &'static str,
    /// Chromium 系でないブラウザの注。
    pub not_chromium: &'static str,
    /// profile の見つからないブラウザの注。
    pub no_profiles: &'static str,
    /// desktop の節の見出し (後ろに件数)。
    pub desktops: &'static str,
    /// 今の desktop の前に置く語。
    pub current: &'static str,
    /// 今の desktop の行の印。
    pub current_mark: &'static str,
    /// ブラウザの窓の節の見出し (後ろに件数)。
    pub windows: &'static str,
    /// profile の窓でない窓。
    pub not_profile_window: &'static str,
    /// AUMID の無い窓。
    pub no_aumid: &'static str,
    /// 最小化した窓の印。
    pub minimized: &'static str,
}

const LISTING_EN: ListingText = ListingText {
    browsers: "Browsers",
    not_chromium: "(not Chromium-based: no profiles read)",
    no_profiles: "(no profiles found)",
    desktops: "Desktops",
    current: "current:",
    current_mark: "← current",
    windows: "Browser windows",
    not_profile_window: "(not a profile's window)",
    no_aumid: "(no AUMID)",
    minimized: "minimized",
};

const LISTING_JA: ListingText = ListingText {
    browsers: "ブラウザ",
    not_chromium: "(Chromium 系でないので profile を読まない)",
    no_profiles: "(profile が見つからない)",
    desktops: "desktop",
    current: "今:",
    current_mark: "← 今",
    windows: "ブラウザの窓",
    not_profile_window: "(profile の窓でない)",
    no_aumid: "(AUMID なし)",
    minimized: "最小化",
};

/// `--list` の字。
pub fn listing(lang: Lang) -> &'static ListingText {
    match lang {
        Lang::En => &LISTING_EN,
        Lang::Ja => &LISTING_JA,
    }
}

/// 環境変数が無い。
pub fn env_missing(lang: Lang, name: &str) -> String {
    match lang {
        Lang::En => format!("The environment variable {name} is not set"),
        Lang::Ja => format!("環境変数 {name} がありません"),
    }
}

/// 環境変数が絶対パスでない。
pub fn env_not_absolute(lang: Lang, name: &str, value: &str) -> String {
    match lang {
        Lang::En => format!("The environment variable {name} is not an absolute path: '{value}'"),
        Lang::Ja => format!("環境変数 {name} が絶対パスでありません: '{value}'"),
    }
}

/// この exe の場所が分からない。
pub fn no_exe_path(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot tell where this exe is: {error}"),
        Lang::Ja => format!("この exe の場所が分かりません: {error}"),
    }
}

/// exe のパスをコマンドにできない。
pub fn exe_not_quotable(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot put the exe's path in a command: {error}"),
        Lang::Ja => format!("exe のパスをコマンドにできません: {error}"),
    }
}

/// レジストリのキーを作れない。
pub fn reg_cannot_create(lang: Lang, key: &str, error: &str) -> String {
    match lang {
        Lang::En => format!(r"Cannot make HKCU\{key}: {error}"),
        Lang::Ja => format!(r"HKCU\{key} を作れません: {error}"),
    }
}

/// レジストリの値を書けない。
pub fn reg_cannot_write(lang: Lang, key: &str, name: &str, error: &str) -> String {
    match lang {
        Lang::En => format!(r"Cannot write the value '{name}' of HKCU\{key}: {error}"),
        Lang::Ja => format!(r"HKCU\{key} の値 '{name}' を書けません: {error}"),
    }
}

/// レジストリのキーの値の名前 (行の中で使う)。
pub fn reg_value(lang: Lang, key: &str, name: &str) -> String {
    match lang {
        Lang::En => format!(r"the value {name} of HKCU\{key}"),
        Lang::Ja => format!(r"HKCU\{key} の {name}"),
    }
}

/// 消した。
pub fn removed(lang: Lang, what: &str) -> String {
    match lang {
        Lang::En => format!("Removed: {what}"),
        Lang::Ja => format!("消した: {what}"),
    }
}

/// 無かった。
pub fn not_there(lang: Lang, what: &str) -> String {
    match lang {
        Lang::En => format!("Not there: {what}"),
        Lang::Ja => format!("無い: {what}"),
    }
}

/// 消せなかった。
pub fn cannot_remove(lang: Lang, what: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot remove: {what} ({error})"),
        Lang::Ja => format!("消せない: {what} ({error})"),
    }
}

/// フォルダを作れない。
pub fn cannot_make_dir(lang: Lang, dir: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot make {dir}: {error}"),
        Lang::Ja => format!("{dir} を作れません: {error}"),
    }
}

/// 動いている exe が置き場所にあるので写さない。
pub fn not_copied_same(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => format!("Not copied: this exe is already there: {target}"),
        Lang::Ja => format!("この exe が置き場所にあるので写さない: {target}"),
    }
}

/// 写せない。
pub fn cannot_copy(lang: Lang, target: &str, error: &str) -> String {
    match lang {
        Lang::En => format!(
            "Cannot copy to {target}: {error}\nClose link-picker's window, if one is open, and try again"
        ),
        Lang::Ja => {
            format!("{target} に写せません: {error}\n選ぶ窓が開いていれば閉じてから打ち直す")
        }
    }
}

/// 写した。
pub fn copied(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => format!("Copied: {target}"),
        Lang::Ja => format!("写した: {target}"),
    }
}

/// 登録した。
pub fn registered(lang: Lang, client: &str, class: &str, apps: &str, app: &str) -> String {
    match lang {
        Lang::En => {
            format!(r"Registered: HKCU\{client}, HKCU\{class} and the value {app} of HKCU\{apps}")
        }
        Lang::Ja => format!(r"登録した: HKCU\{client}・HKCU\{class}・HKCU\{apps} の {app}"),
    }
}

/// 既定のアプリの設定を開いた。
pub fn opened_default_apps(lang: Lang) -> &'static str {
    match lang {
        Lang::En => {
            "Opened the default apps settings: choose Link Picker for HTTP and HTTPS there (only you can make it the default)"
        }
        Lang::Ja => {
            "既定のアプリの設定を開いた。Link Picker を選び、http と https の既定にする (既定にするのはユーザー)"
        }
    }
}

/// 既定のアプリの設定を開けなかった。
pub fn could_not_open_default_apps(lang: Lang, uri: &str) -> String {
    match lang {
        Lang::En => format!(
            "Could not open the default apps settings: choose Link Picker in Settings → Apps → Default apps ({uri})"
        ),
        Lang::Ja => format!(
            "既定のアプリの設定を開けなかった。設定 → アプリ → 既定のアプリ で Link Picker を選ぶ ({uri})"
        ),
    }
}

/// ショートカットを置いた。
pub fn shortcut_placed(lang: Lang, path: &str) -> String {
    match lang {
        Lang::En => {
            format!("Placed the Start menu shortcut (it opens the settings window): {path}")
        }
        Lang::Ja => format!("スタートメニューのショートカット (設定の窓を開く) を置いた: {path}"),
    }
}

/// ショートカットを置けなかった。
pub fn shortcut_not_placed(lang: Lang, path: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Could not place the Start menu shortcut {path}: {error}"),
        Lang::Ja => format!("スタートメニューのショートカット {path} を置けなかった: {error}"),
    }
}

/// link-picker のものでないショートカットを残した。
pub fn shortcut_foreign(lang: Lang, path: &str, target: &str) -> String {
    match lang {
        Lang::En => format!("Left alone: {path} is not link-picker's ({target})"),
        Lang::Ja => format!("残した: {path} は link-picker のものでない ({target})"),
    }
}

/// ショートカットの置き場所が分からないので飛ばした。
pub fn shortcut_skipped(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Skipped the Start menu shortcut, whose folder is unknown: {error}"),
        Lang::Ja => {
            format!("置き場所が分からないので、スタートメニューのショートカットを飛ばした: {error}")
        }
    }
}

/// 試験の口があるので、設定の画面を開かなかった。
pub fn test_not_opened(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Did not open the default apps settings: LINK_PICKER_TEST_REGISTRY is set",
        Lang::Ja => "LINK_PICKER_TEST_REGISTRY があるので、既定のアプリの設定を開かなかった",
    }
}

/// 置き場所が分からないので飛ばした。
pub fn skipped_install_dir(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Skipped the install folder, which is unknown: {error}"),
        Lang::Ja => format!("置き場所が分からないので飛ばした: {error}"),
    }
}

/// 外した後に既定のブラウザを戻す案内。
pub fn choose_default_again(lang: Lang) -> &'static str {
    match lang {
        Lang::En => {
            "Choose your default browser (HTTP, HTTPS) again in Settings → Apps → Default apps"
        }
        Lang::Ja => {
            "既定のブラウザ (http・https) は、設定 → アプリ → 既定のアプリ で元のブラウザに戻す"
        }
    }
}

/// MSI で入れているので、`install` を断る。
pub fn install_left_to_msi(lang: Lang, dir: &str) -> String {
    match lang {
        Lang::En => format!(
            "Not done: link-picker is installed with its MSI installer, in {dir}\n\
             To update it, run a newer MSI. To add or remove its parts, use Modify in Settings → Apps → Installed apps \
             (Link Picker). To register it again, use the settings (link-picker --settings set registered on)"
        ),
        Lang::Ja => format!(
            "しなかった: link-picker は MSI のインストーラーで {dir} に入っている\n\
             上げるときは新しい MSI を入れる。部品を足す・外すときは、設定 → アプリ → インストールされているアプリ の \
             Link Picker の「変更」を使う。登録し直すときは設定を使う (link-picker --settings set registered on)"
        ),
    }
}

/// MSI で入れているので、`uninstall` を断る。
pub fn uninstall_left_to_msi(lang: Lang, dir: &str) -> String {
    match lang {
        Lang::En => format!(
            "Not done: link-picker is installed with its MSI installer, in {dir}\n\
             Uninstall it in Settings → Apps → Installed apps (Link Picker), or with msiexec /x and the MSI you \
             installed. The settings and the saved choice in %APPDATA%\\link-picker stay"
        ),
        Lang::Ja => format!(
            "しなかった: link-picker は MSI のインストーラーで {dir} に入っている\n\
             外すときは、設定 → アプリ → インストールされているアプリ の Link Picker の「アンインストール」か、入れた MSI \
             で msiexec /x を使う。設定と控え (%APPDATA%\\link-picker) は残る"
        ),
    }
}

/// 動いている exe を動かせない。
pub fn cannot_move_running(lang: Lang, aside: &str, error: &str, dir: &str) -> String {
    match lang {
        Lang::En => {
            format!("Cannot move the running exe to {aside}: {error}\nRemove {dir} by hand")
        }
        Lang::Ja => format!("動いている exe を {aside} へ動かせません: {error}\n{dir} は手で消す"),
    }
}

/// 動いている exe を動かした。
pub fn moved_running(lang: Lang, aside: &str) -> String {
    match lang {
        Lang::En => format!("Moved the running exe: {aside}"),
        Lang::Ja => format!("動いている exe を動かした: {aside}"),
    }
}

/// 常駐トレイを止めた。
pub fn tray_stopped(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Stopped the running system tray instance",
        Lang::Ja => "常駐していたシステムトレイを終了した",
    }
}

/// 常駐トレイを再起動した。
pub fn tray_restarted(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Restarted the system tray instance",
        Lang::Ja => "システムトレイを再起動した",
    }
}

/// 常駐トレイを再起動できなかった。
pub fn tray_not_restarted(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Could not restart the system tray instance: {error}"),
        Lang::Ja => format!("システムトレイを再起動できなかった: {error}"),
    }
}

/// link-picker のものでない自動起動の値を残した。
pub fn run_foreign(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => {
            format!("Left alone: HKCU\\...\\Run\\LinkPicker is not link-picker's ({target})")
        }
        Lang::Ja => {
            format!("残した: HKCU\\...\\Run\\LinkPicker は link-picker のものでない ({target})")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_in_both_languages() {
        assert_eq!(
            cli_error(Lang::Ja, &CliError::Unknown("--x".into())),
            "知らない引数です: --x"
        );
        assert_eq!(
            cli_error(Lang::En, &CliError::Unknown("--x".into())),
            "Unknown argument: --x"
        );
        assert_eq!(
            cli_error(Lang::En, &CliError::Url(UrlError::Empty)),
            "The URL is empty"
        );
        assert!(usage(Lang::En).starts_with("Usage:"));
        assert!(usage(Lang::Ja).starts_with("使い方:"));
    }

    #[test]
    fn msi_refusals_name_the_folder() {
        let dir = r"C:\Users\a b\AppData\Local\Programs\link-picker";
        for lang in [Lang::En, Lang::Ja] {
            for text in [
                install_left_to_msi(lang, dir),
                uninstall_left_to_msi(lang, dir),
            ] {
                assert!(text.contains(dir), "{text}");
                assert!(text.contains("MSI"), "{text}");
            }
        }
        assert!(uninstall_left_to_msi(Lang::En, dir).contains(r"%APPDATA%\link-picker stay"));
        assert!(install_left_to_msi(Lang::Ja, dir).contains("「変更」"));
    }
}
