//! HKCU に書く登録 (自分をブラウザとして載せる) のキーと値。

use crate::browser::{exe_from_command, same_path};
use crate::cli::{SINGLE_ARGUMENT, TRAY};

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
/// MSI が印の値を書くキー (HKCU から)。MSI を外すと消える。
pub const MSI_KEY: &str = r"Software\pollenjp\link-picker";
/// MSI の置き場所 (`[INSTALLFOLDER]`。末尾に `\`) の値の名前。この値があれば、MSI で入れている。
pub const MSI_INSTALL_DIR: &str = "InstallDir";
/// サインイン時自動起動のキー (HKCU から)。
pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// サインイン時自動起動の値の名前。
pub const RUN_VALUE: &str = APP_KEY;

/// 書く値 1 つ。`name` が空なら既定の値。値はどれも REG_SZ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegValue {
    /// HKCU からのキー。
    pub key: String,
    /// 値の名前。
    pub name: String,
    /// 値。
    pub data: String,
    /// 働きにかかわる値か (リンクを開くコマンド・URL の結びつき・StartMenuInternet・RegisteredApplications)。
    /// 見せる名前・説明・アイコンは false で、登録の比べ方 (`registration_state`) で違いに数えない。
    pub essential: bool,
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

/// トレイ常駐を起こすコマンド (`"<exe>" --tray`)。`HKCU\...\Run` の `LinkPicker` に置く。
pub fn tray_command(exe: &str) -> Result<String, String> {
    winquote::msvcrt::join(exe, [TRAY]).map_err(|e| e.to_string())
}

/// `HKCU\...\Run` の `LinkPicker` 値のようす。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayRegState {
    /// 値が無い。
    Missing,
    /// この exe を `--tray` で起こす。
    Ok,
    /// ほかの exe を `--tray` で起こす (その exe)。
    OtherExe(String),
    /// link-picker の `--tray` ではない別の値 (触らない)。
    Foreign(String),
}

/// `Run` のコマンド文字列から `--tray` 起動の exe を取り出す (後ろが `--tray` のときだけ)。
fn tray_exe_from_command(command: &str) -> Option<String> {
    let s = command.trim();
    let (exe, rest) = match s.strip_prefix('"') {
        Some(after_open) => {
            let end = after_open.find('"')?;
            (&after_open[..end], after_open[end + 1..].trim())
        }
        None => {
            let lower = s.to_ascii_lowercase();
            let end = lower.find(".exe").map(|i| i + 4)?;
            (&s[..end], s[end..].trim())
        }
    };
    let exe = exe.trim();
    if exe.is_empty() || !rest.eq_ignore_ascii_case(TRAY) {
        return None;
    }
    Some(exe.to_string())
}

/// `HKCU\...\Run` の値から、トレイ自動起動のようすを決める。
pub fn tray_reg_state(exe: &str, value: Option<&str>) -> TrayRegState {
    let Some(raw) = value.map(str::trim).filter(|s| !s.is_empty()) else {
        return TrayRegState::Missing;
    };
    match tray_exe_from_command(raw) {
        Some(target) if same_path(&target, exe) => TrayRegState::Ok,
        Some(target) => TrayRegState::OtherExe(target),
        None => TrayRegState::Foreign(raw.to_string()),
    }
}

/// 書く値の並び。exe のパスをコマンドにできなければ、そのわけ。
pub fn registration(exe: &str) -> Result<Vec<RegValue>, String> {
    let open = open_command(exe)?;
    let launch = launch_command(exe)?;
    let icon = format!("{exe},0");
    let caps = format!(r"{CLIENT_KEY}\Capabilities");
    let value = |key: &str, name: &str, data: &str| RegValue {
        key: key.to_string(),
        name: name.to_string(),
        data: data.to_string(),
        essential: false,
    };
    let essential = |key: &str, name: &str, data: &str| RegValue {
        essential: true,
        ..value(key, name, data)
    };
    Ok(vec![
        value(CLIENT_KEY, "", DISPLAY_NAME),
        value(&caps, "ApplicationName", DISPLAY_NAME),
        value(&caps, "ApplicationDescription", DESCRIPTION),
        value(&caps, "ApplicationIcon", &icon),
        essential(&format!(r"{caps}\URLAssociations"), "http", PROG_ID),
        essential(&format!(r"{caps}\URLAssociations"), "https", PROG_ID),
        essential(&format!(r"{caps}\StartMenu"), "StartMenuInternet", APP_KEY),
        value(&format!(r"{CLIENT_KEY}\DefaultIcon"), "", &icon),
        essential(&format!(r"{CLIENT_KEY}\shell\open\command"), "", &launch),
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
        essential(&format!(r"{CLASS_KEY}\shell\open\command"), "", &open),
        essential(REGISTERED_APPS_KEY, APP_KEY, &caps),
    ])
}

/// 登録のようす。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegState {
    /// 働きにかかわる値が、どれもこの exe を指す。
    Ok,
    /// 働きにかかわる値が、どれも無い。
    Missing,
    /// リンクを開くコマンドが、ほかの exe を指す (その exe)。
    OtherExe(String),
    /// 値の一部だけがある・違う。
    Partial,
}

/// 2 つの値が同じか (前後の空白と大文字小文字を区別しない。キーのパスも ProgID も大文字小文字を区別しない)。
fn same_value(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// 登録のようすを、`read(キー, 値の名前)` で読んだ値から決める。exe のパスをコマンドにできなければ、そのわけ。
///
/// 比べるのは働きにかかわる値 (`RegValue::essential`) だけ。見せる名前・説明・アイコンの違いは数えない。
pub fn registration_state(
    exe: &str,
    read: impl Fn(&str, &str) -> Option<String>,
) -> Result<RegState, String> {
    let expected = registration(exe)?;
    let essential: Vec<&RegValue> = expected.iter().filter(|v| v.essential).collect();
    let found: Vec<Option<String>> = essential.iter().map(|v| read(&v.key, &v.name)).collect();
    if found.iter().all(Option::is_none) {
        return Ok(RegState::Missing);
    }
    if essential
        .iter()
        .zip(&found)
        .all(|(v, f)| f.as_deref().is_some_and(|f| same_value(f, &v.data)))
    {
        return Ok(RegState::Ok);
    }
    let open_key = format!(r"{CLASS_KEY}\shell\open\command");
    if let Some(other) = read(&open_key, "").and_then(|c| exe_from_command(&c))
        && !same_path(&other, exe)
    {
        return Ok(RegState::OtherExe(other));
    }
    Ok(RegState::Partial)
}

/// 既定のアプリの設定画面で自分のページを開く URI。
pub fn settings_uri() -> String {
    format!("ms-settings:defaultapps?registeredAppUser={APP_KEY}")
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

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

    fn table(values: &[RegValue]) -> HashMap<(String, String), String> {
        values
            .iter()
            .map(|v| {
                (
                    (v.key.to_lowercase(), v.name.to_lowercase()),
                    v.data.clone(),
                )
            })
            .collect()
    }

    fn reader(t: &HashMap<(String, String), String>) -> impl Fn(&str, &str) -> Option<String> {
        |key: &str, name: &str| t.get(&(key.to_lowercase(), name.to_lowercase())).cloned()
    }

    #[test]
    fn registered_for_this_exe() {
        let t = table(&registration(EXE).unwrap());
        assert_eq!(registration_state(EXE, reader(&t)), Ok(RegState::Ok));
        let upper = EXE.to_uppercase();
        assert_eq!(
            registration_state(&upper, reader(&t)),
            Ok(RegState::Ok),
            "the case of the path does not count"
        );
    }

    #[test]
    fn old_japanese_description_is_registered() {
        let mut values = registration(EXE).unwrap();
        for v in &mut values {
            if v.name == "ApplicationDescription" {
                v.data = "リンクを開くブラウザ・profile と仮想デスクトップを選ぶ".to_string();
            }
        }
        values.retain(|v| !v.key.ends_with("DefaultIcon"));
        let t = table(&values);
        assert_eq!(registration_state(EXE, reader(&t)), Ok(RegState::Ok));
    }

    #[test]
    fn registration_states() {
        let empty = HashMap::new();
        assert_eq!(
            registration_state(EXE, reader(&empty)),
            Ok(RegState::Missing)
        );

        let other = r"D:\other\link-picker.exe";
        let t = table(&registration(other).unwrap());
        assert_eq!(
            registration_state(EXE, reader(&t)),
            Ok(RegState::OtherExe(other.to_string()))
        );

        let mut values = registration(EXE).unwrap();
        values.retain(|v| v.name != "https");
        let t = table(&values);
        assert_eq!(registration_state(EXE, reader(&t)), Ok(RegState::Partial));
    }

    #[test]
    fn essential_values() {
        let names: Vec<(String, String)> = registration(EXE)
            .unwrap()
            .into_iter()
            .filter(|v| v.essential)
            .map(|v| (v.key, v.name))
            .collect();
        assert_eq!(names.len(), 6);
        assert!(names.contains(&(REGISTERED_APPS_KEY.to_string(), APP_KEY.to_string())));
    }

    #[test]
    fn settings_uri_names_app() {
        assert_eq!(
            settings_uri(),
            "ms-settings:defaultapps?registeredAppUser=LinkPicker"
        );
    }

    #[test]
    fn tray_command_and_states() {
        let cmd = tray_command(EXE).unwrap();
        assert_eq!(
            cmd,
            r#""C:\Users\a b\AppData\Local\Programs\link-picker\link-picker.exe" --tray"#
        );
        assert_eq!(tray_reg_state(EXE, None), TrayRegState::Missing);
        assert_eq!(tray_reg_state(EXE, Some("   ")), TrayRegState::Missing);
        assert_eq!(tray_reg_state(EXE, Some(&cmd)), TrayRegState::Ok);
        assert_eq!(
            tray_reg_state(&EXE.to_uppercase(), Some(&cmd)),
            TrayRegState::Ok
        );
        assert_eq!(
            tray_reg_state(EXE, Some(r#""D:\old\link-picker.exe" --tray"#)),
            TrayRegState::OtherExe(r"D:\old\link-picker.exe".to_string())
        );
        assert_eq!(
            tray_reg_state(EXE, Some(r#""C:\other\app.exe" --minimized"#)),
            TrayRegState::Foreign(r#""C:\other\app.exe" --minimized"#.to_string())
        );
    }
}
