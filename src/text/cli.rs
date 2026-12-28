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
  link-picker <URL>      選択ウィンドウを表示し、選んだブラウザ・プロファイルとデスクトップで URL を開く
  link-picker --history  開いたページの履歴ウィンドウを開く
  link-picker --tray     システムトレイに常駐し、グローバルショートカットで履歴を開く
  link-picker --tray-quit
                         システムトレイへの常駐を終了する
  link-picker --list     見つかったブラウザ・プロファイル・デスクトップ・ブラウザのウィンドウを表示する
  link-picker --settings …
                         設定 (link-picker --settings help)
  link-picker install    %LOCALAPPDATA%\\Programs\\link-picker にコピーして登録し、スタートメニューに追加して、
                         既定のアプリの設定を開く
  link-picker uninstall  登録・スタートメニューのショートカット・設定・前回の選択・コピーした exe を削除する
  link-picker --help     この使い方を表示する
  link-picker --version  バージョンを表示する

MSI インストーラーでインストールした場合、install と uninstall は使えない (代わりに MSI を使う)。
PowerShell で出力を受け取るには `| Out-String` を付ける (GUI のプログラムなので、付けないと終了を待たない)。"
            .to_string(),
    }
}

/// 引数の誤り。
pub fn cli_error(lang: Lang, error: &CliError) -> String {
    match (lang, error) {
        (_, CliError::Url(e)) => url_error(lang, e),
        (Lang::En, CliError::Unknown(arg)) => format!("Unknown argument: {arg}"),
        (Lang::Ja, CliError::Unknown(arg)) => format!("不明な引数です: {arg}"),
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
            format!("http・https の URL ではないため、開きません: {url}")
        }
        (Lang::En, UrlError::ControlChar) => {
            "Not opened: the URL contains a control character, such as a line break".to_string()
        }
        (Lang::Ja, UrlError::ControlChar) => {
            "URL に改行などの制御文字が含まれているため、開きません".to_string()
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
    not_chromium: "(Chromium 系ではないため、プロファイルは読み取りません)",
    no_profiles: "(プロファイルが見つかりません)",
    desktops: "デスクトップ",
    current: "現在:",
    current_mark: "← 現在",
    windows: "ブラウザのウィンドウ",
    not_profile_window: "(プロファイルのウィンドウではない)",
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
        Lang::Ja => format!("環境変数 {name} が設定されていません"),
    }
}

/// 環境変数が絶対パスでない。
pub fn env_not_absolute(lang: Lang, name: &str, value: &str) -> String {
    match lang {
        Lang::En => format!("The environment variable {name} is not an absolute path: '{value}'"),
        Lang::Ja => format!("環境変数 {name} が絶対パスではありません: '{value}'"),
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
        Lang::Ja => format!("exe のパスをコマンドラインに含められません: {error}"),
    }
}

/// レジストリのキーを作れない。
pub fn reg_cannot_create(lang: Lang, key: &str, error: &str) -> String {
    match lang {
        Lang::En => format!(r"Cannot make HKCU\{key}: {error}"),
        Lang::Ja => format!(r"HKCU\{key} を作成できません: {error}"),
    }
}

/// レジストリの値を書けない。
pub fn reg_cannot_write(lang: Lang, key: &str, name: &str, error: &str) -> String {
    match lang {
        Lang::En => format!(r"Cannot write the value '{name}' of HKCU\{key}: {error}"),
        Lang::Ja => format!(r"HKCU\{key} の値 '{name}' を書き込めません: {error}"),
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
        Lang::Ja => format!("削除しました: {what}"),
    }
}

/// 無かった。
pub fn not_there(lang: Lang, what: &str) -> String {
    match lang {
        Lang::En => format!("Not there: {what}"),
        Lang::Ja => format!("ありませんでした: {what}"),
    }
}

/// 消せなかった。
pub fn cannot_remove(lang: Lang, what: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot remove: {what} ({error})"),
        Lang::Ja => format!("削除できません: {what} ({error})"),
    }
}

/// フォルダを作れない。
pub fn cannot_make_dir(lang: Lang, dir: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot make {dir}: {error}"),
        Lang::Ja => format!("{dir} を作成できません: {error}"),
    }
}

/// 動いている exe が置き場所にあるので写さない。
pub fn not_copied_same(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => format!("Not copied: this exe is already there: {target}"),
        Lang::Ja => {
            format!("この exe はすでにインストール先にあるため、コピーしませんでした: {target}")
        }
    }
}

/// 写せない。
pub fn cannot_copy(lang: Lang, target: &str, error: &str) -> String {
    match lang {
        Lang::En => format!(
            "Cannot copy to {target}: {error}\nClose link-picker's window, if one is open, and try again"
        ),
        Lang::Ja => {
            format!(
                "{target} にコピーできません: {error}\nlink-picker のウィンドウが開いていれば、閉じてからもう一度実行してください"
            )
        }
    }
}

/// 写した。
pub fn copied(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => format!("Copied: {target}"),
        Lang::Ja => format!("コピーしました: {target}"),
    }
}

/// 登録した。
pub fn registered(lang: Lang, client: &str, class: &str, apps: &str, app: &str) -> String {
    match lang {
        Lang::En => {
            format!(r"Registered: HKCU\{client}, HKCU\{class} and the value {app} of HKCU\{apps}")
        }
        Lang::Ja => format!(r"登録しました: HKCU\{client}・HKCU\{class}・HKCU\{apps} の {app}"),
    }
}

/// 既定のアプリの設定を開いた。
pub fn opened_default_apps(lang: Lang) -> &'static str {
    match lang {
        Lang::En => {
            "Opened the default apps settings: choose Link Picker for HTTP and HTTPS there (only you can make it the default)"
        }
        Lang::Ja => {
            "既定のアプリの設定を開きました。HTTP と HTTPS の既定を Link Picker にしてください (既定のアプリを変更できるのはユーザーだけです)"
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
            "既定のアプリの設定を開けませんでした。設定 → アプリ → 既定のアプリ で Link Picker を選んでください ({uri})"
        ),
    }
}

/// ショートカットを置いた。
pub fn shortcut_placed(lang: Lang, path: &str) -> String {
    match lang {
        Lang::En => {
            format!("Placed the Start menu shortcut (it opens the settings window): {path}")
        }
        Lang::Ja => {
            format!("スタートメニューに、設定ウィンドウを開くショートカットを作成しました: {path}")
        }
    }
}

/// ショートカットを置けなかった。
pub fn shortcut_not_placed(lang: Lang, path: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Could not place the Start menu shortcut {path}: {error}"),
        Lang::Ja => {
            format!("スタートメニューのショートカット {path} を作成できませんでした: {error}")
        }
    }
}

/// link-picker のものでないショートカットを残した。
pub fn shortcut_foreign(lang: Lang, path: &str, target: &str) -> String {
    match lang {
        Lang::En => format!("Left alone: {path} is not link-picker's ({target})"),
        Lang::Ja => format!("残しました: {path} は link-picker のものではありません ({target})"),
    }
}

/// ショートカットの置き場所が分からないので飛ばした。
pub fn shortcut_skipped(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Skipped the Start menu shortcut, whose folder is unknown: {error}"),
        Lang::Ja => {
            format!(
                "スタートメニューのフォルダが分からないため、ショートカットの処理を省略しました: {error}"
            )
        }
    }
}

/// 試験の口があるので、設定の画面を開かなかった。
pub fn test_not_opened(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Did not open the default apps settings: LINK_PICKER_TEST_REGISTRY is set",
        Lang::Ja => {
            "LINK_PICKER_TEST_REGISTRY が設定されているため、既定のアプリの設定は開きませんでした"
        }
    }
}

/// 置き場所が分からないので飛ばした。
pub fn skipped_install_dir(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Skipped the install folder, which is unknown: {error}"),
        Lang::Ja => {
            format!("インストール先のフォルダが分からないため、処理を省略しました: {error}")
        }
    }
}

/// 外した後に既定のブラウザを戻す案内。
pub fn choose_default_again(lang: Lang) -> &'static str {
    match lang {
        Lang::En => {
            "Choose your default browser (HTTP, HTTPS) again in Settings → Apps → Default apps"
        }
        Lang::Ja => {
            "既定のブラウザ (http・https) は、設定 → アプリ → 既定のアプリ で選び直してください"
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
            "実行しませんでした: link-picker は MSI インストーラーで {dir} にインストールされています\n\
             更新するには、新しい MSI を実行してください。機能を追加・削除するには、設定 → アプリ → インストールされているアプリ の \
             Link Picker の「変更」を使ってください。登録し直すには、設定を使ってください (link-picker --settings set registered on)"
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
            "実行しませんでした: link-picker は MSI インストーラーで {dir} にインストールされています\n\
             アンインストールするには、設定 → アプリ → インストールされているアプリ の Link Picker の「アンインストール」か、\
             インストールに使った MSI で msiexec /x を使ってください。設定と前回の選択 (%APPDATA%\\link-picker) は残ります"
        ),
    }
}

/// 動いている exe を動かせない。
pub fn cannot_move_running(lang: Lang, aside: &str, error: &str, dir: &str) -> String {
    match lang {
        Lang::En => {
            format!("Cannot move the running exe to {aside}: {error}\nRemove {dir} by hand")
        }
        Lang::Ja => format!(
            "実行中の exe を {aside} へ移動できません: {error}\n{dir} は手動で削除してください"
        ),
    }
}

/// 動いている exe を動かした。
pub fn moved_running(lang: Lang, aside: &str) -> String {
    match lang {
        Lang::En => format!("Moved the running exe: {aside}"),
        Lang::Ja => format!("実行中の exe を移動しました: {aside}"),
    }
}

/// 常駐トレイを止めた。
pub fn tray_stopped(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Stopped the running system tray instance",
        Lang::Ja => "システムトレイへの常駐を終了しました",
    }
}

/// 常駐トレイを再起動した。
pub fn tray_restarted(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Restarted the system tray instance",
        Lang::Ja => "システムトレイへの常駐を再開しました",
    }
}

/// 常駐トレイを再起動できなかった。
pub fn tray_not_restarted(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Could not restart the system tray instance: {error}"),
        Lang::Ja => format!("システムトレイへの常駐を再開できませんでした: {error}"),
    }
}

/// link-picker のものでない自動起動の値を残した。
pub fn run_foreign(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => {
            format!("Left alone: HKCU\\...\\Run\\LinkPicker is not link-picker's ({target})")
        }
        Lang::Ja => {
            format!(
                "残しました: HKCU\\...\\Run\\LinkPicker は link-picker のものではありません ({target})"
            )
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
            "不明な引数です: --x"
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
