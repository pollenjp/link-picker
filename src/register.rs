//! HKCU に書く登録 (自分をブラウザとして載せる) のキーと値。

use crate::cli::SINGLE_ARGUMENT;

/// StartMenuInternet の下のキーの名前と、RegisteredApplications の値の名前。
pub const APP_KEY: &str = "LinkPicker";
/// http・https を結ぶ ProgID。
pub const PROG_ID: &str = "LinkPickerURL";
/// 既定のアプリの画面などに出る名前。
pub const DISPLAY_NAME: &str = "Link Picker";
/// 説明。英語の 1 つに決める (言語によらず同じ値を書き、MSI の書く値とそろえる)。
pub const DESCRIPTION: &str = "Asks which browser profile and virtual desktop to open each link in";
/// StartMenuInternet の自分のキー (HKCU から)。
pub const CLIENT_KEY: &str = r"Software\Clients\StartMenuInternet\LinkPicker";
/// ProgID のキー (HKCU から)。
pub const CLASS_KEY: &str = r"Software\Classes\LinkPickerURL";
/// RegisteredApplications のキー (HKCU から)。
pub const REGISTERED_APPS_KEY: &str = r"Software\RegisteredApplications";

/// 書く値 1 つ。`name` が空なら既定の値。値はどれも REG_SZ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegValue {
    /// HKCU からのキー。
    pub key: String,
    /// 値の名前。
    pub name: String,
    /// 値。
    pub data: String,
}

/// リンクを開くコマンド (`"<exe>" --single-argument %1`)。exe のパスをコマンドにできなければ、そのわけ。
pub fn open_command(exe: &str) -> Result<String, String> {
    let head = winquote::msvcrt::join(exe, [SINGLE_ARGUMENT]).map_err(|e| e.to_string())?;
    Ok(format!("{head} %1"))
}

/// URL なしで起こすコマンド (`"<exe>"`)。StartMenuInternet の `shell\open\command` に置く。
pub fn launch_command(exe: &str) -> Result<String, String> {
    winquote::msvcrt::join(exe, std::iter::empty::<&str>()).map_err(|e| e.to_string())
}

/// 書く値の並び。
pub fn registration(exe: &str) -> Result<Vec<RegValue>, String> {
    let open = open_command(exe)?;
    let launch = launch_command(exe)?;
    let icon = format!("{exe},0");
    let caps = format!(r"{CLIENT_KEY}\Capabilities");
    let value = |key: &str, name: &str, data: &str| RegValue {
        key: key.to_string(),
        name: name.to_string(),
        data: data.to_string(),
    };
    Ok(vec![
        value(CLIENT_KEY, "", DISPLAY_NAME),
        value(&caps, "ApplicationName", DISPLAY_NAME),
        value(&caps, "ApplicationDescription", DESCRIPTION),
        value(&caps, "ApplicationIcon", &icon),
        value(&format!(r"{caps}\URLAssociations"), "http", PROG_ID),
        value(&format!(r"{caps}\URLAssociations"), "https", PROG_ID),
        value(&format!(r"{caps}\StartMenu"), "StartMenuInternet", APP_KEY),
        value(&format!(r"{CLIENT_KEY}\DefaultIcon"), "", &icon),
        value(&format!(r"{CLIENT_KEY}\shell\open\command"), "", &launch),
        value(CLASS_KEY, "", "Link Picker URL"),
        value(CLASS_KEY, "URL Protocol", ""),
        value(&format!(r"{CLASS_KEY}\DefaultIcon"), "", &icon),
        value(
            &format!(r"{CLASS_KEY}\Application"),
            "ApplicationName",
            DISPLAY_NAME,
        ),
        value(
            &format!(r"{CLASS_KEY}\Application"),
            "ApplicationDescription",
            DESCRIPTION,
        ),
        value(
            &format!(r"{CLASS_KEY}\Application"),
            "ApplicationIcon",
            &icon,
        ),
        value(&format!(r"{CLASS_KEY}\shell\open\command"), "", &open),
        value(REGISTERED_APPS_KEY, APP_KEY, &caps),
    ])
}

/// 既定のアプリの設定画面で自分のページを開く URI。
pub fn settings_uri() -> String {
    format!("ms-settings:defaultapps?registeredAppUser={APP_KEY}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\Users\a b\AppData\Local\Programs\link-picker\link-picker.exe";

    fn find<'a>(values: &'a [RegValue], key: &str, name: &str) -> Option<&'a str> {
        values
            .iter()
            .find(|v| v.key == key && v.name == name)
            .map(|v| v.data.as_str())
    }

    #[test]
    fn open_command_quotes_exe_and_uses_single_argument() {
        assert_eq!(
            open_command(EXE).unwrap(),
            r#""C:\Users\a b\AppData\Local\Programs\link-picker\link-picker.exe" --single-argument %1"#
        );
    }

    #[test]
    fn open_command_refuses_quote_in_path() {
        assert!(open_command(r#"C:\a"b.exe"#).is_err());
    }

    #[test]
    fn registration_has_url_associations() {
        let values = registration(EXE).unwrap();
        let assoc = r"Software\Clients\StartMenuInternet\LinkPicker\Capabilities\URLAssociations";
        assert_eq!(find(&values, assoc, "http"), Some("LinkPickerURL"));
        assert_eq!(find(&values, assoc, "https"), Some("LinkPickerURL"));
        assert_eq!(
            find(&values, r"Software\RegisteredApplications", "LinkPicker"),
            Some(r"Software\Clients\StartMenuInternet\LinkPicker\Capabilities")
        );
        assert_eq!(
            find(
                &values,
                r"Software\Classes\LinkPickerURL\shell\open\command",
                ""
            ),
            Some(open_command(EXE).unwrap().as_str())
        );
        assert_eq!(
            find(
                &values,
                r"Software\Clients\StartMenuInternet\LinkPicker\shell\open\command",
                ""
            ),
            Some(r#""C:\Users\a b\AppData\Local\Programs\link-picker\link-picker.exe""#)
        );
    }

    #[test]
    fn settings_uri_names_app() {
        assert_eq!(
            settings_uri(),
            "ms-settings:defaultapps?registeredAppUser=LinkPicker"
        );
    }
}
