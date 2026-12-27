//! ブラウザの見分け。
//!
//! StartMenuInternet に載ったブラウザを、exe のパスの終わりで「知っているブラウザ」(Chromium 系) に
//! 当てる。当たらないもの (Firefox など) は profile なしのブラウザとして扱う。

use crate::profile::Profile;

/// 知っている (Chromium 系の) ブラウザ。
#[derive(Debug, PartialEq, Eq)]
pub struct KnownBrowser {
    /// 見せる名前。
    pub name: &'static str,
    /// 設定の行の名前に使う短い名前 (`chrome` など)。
    pub id: &'static str,
    /// exe のパスの終わり (小文字、`\` 区切り)。
    pub exe_suffix: &'static str,
    /// User Data のフォルダ (`%LOCALAPPDATA%` から)。
    pub user_data: &'static str,
}

const fn known(
    name: &'static str,
    id: &'static str,
    exe_suffix: &'static str,
    user_data: &'static str,
) -> KnownBrowser {
    KnownBrowser {
        name,
        id,
        exe_suffix,
        user_data,
    }
}

/// 知っているブラウザ。一覧の並びもこの順。
pub const KNOWN_BROWSERS: &[KnownBrowser] = &[
    known(
        "Google Chrome",
        "chrome",
        r"\google\chrome\application\chrome.exe",
        r"Google\Chrome\User Data",
    ),
    known(
        "Google Chrome Beta",
        "chrome-beta",
        r"\google\chrome beta\application\chrome.exe",
        r"Google\Chrome Beta\User Data",
    ),
    known(
        "Google Chrome Dev",
        "chrome-dev",
        r"\google\chrome dev\application\chrome.exe",
        r"Google\Chrome Dev\User Data",
    ),
    known(
        "Google Chrome Canary",
        "chrome-canary",
        r"\google\chrome sxs\application\chrome.exe",
        r"Google\Chrome SxS\User Data",
    ),
    known(
        "Microsoft Edge",
        "edge",
        r"\microsoft\edge\application\msedge.exe",
        r"Microsoft\Edge\User Data",
    ),
    known(
        "Microsoft Edge Beta",
        "edge-beta",
        r"\microsoft\edge beta\application\msedge.exe",
        r"Microsoft\Edge Beta\User Data",
    ),
    known(
        "Microsoft Edge Dev",
        "edge-dev",
        r"\microsoft\edge dev\application\msedge.exe",
        r"Microsoft\Edge Dev\User Data",
    ),
    known(
        "Microsoft Edge Canary",
        "edge-canary",
        r"\microsoft\edge sxs\application\msedge.exe",
        r"Microsoft\Edge SxS\User Data",
    ),
    known(
        "Brave",
        "brave",
        r"\bravesoftware\brave-browser\application\brave.exe",
        r"BraveSoftware\Brave-Browser\User Data",
    ),
    known(
        "Brave Beta",
        "brave-beta",
        r"\bravesoftware\brave-browser-beta\application\brave.exe",
        r"BraveSoftware\Brave-Browser-Beta\User Data",
    ),
    known(
        "Brave Nightly",
        "brave-nightly",
        r"\bravesoftware\brave-browser-nightly\application\brave.exe",
        r"BraveSoftware\Brave-Browser-Nightly\User Data",
    ),
    known(
        "Vivaldi",
        "vivaldi",
        r"\vivaldi\application\vivaldi.exe",
        r"Vivaldi\User Data",
    ),
    known(
        "Chromium",
        "chromium",
        r"\chromium\application\chrome.exe",
        r"Chromium\User Data",
    ),
];

fn normalize(path: &str) -> String {
    path.trim().replace('/', r"\").to_lowercase()
}

/// 2 つのパスが同じか (大文字小文字と `/`・`\` の違いを無視する)。
pub fn same_path(a: &str, b: &str) -> bool {
    normalize(a) == normalize(b)
}

/// exe のパスから知っているブラウザを引く。
pub fn identify(exe: &str) -> Option<&'static KnownBrowser> {
    let path = normalize(exe);
    KNOWN_BROWSERS.iter().find(|b| path.ends_with(b.exe_suffix))
}

/// 登録のコマンド (`shell\open\command`) の最初の語 (exe のパス) を取る。
///
/// 引用されていれば次の `"` まで。引用されていなければ `.exe` まで、無ければ最初の空白まで。
pub fn exe_from_command(command: &str) -> Option<String> {
    let s = command.trim();
    let exe = match s.strip_prefix('"') {
        Some(rest) => &rest[..rest.find('"')?],
        None => match s.to_ascii_lowercase().find(".exe") {
            Some(end) => &s[..end + 4],
            None => s.split_whitespace().next()?,
        },
    };
    let exe = exe.trim();
    (!exe.is_empty()).then(|| exe.to_string())
}

/// StartMenuInternet に載ったブラウザ 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredBrowser {
    /// StartMenuInternet の下のキーの名前。
    pub key: String,
    /// キーの既定の値 (見せる名前)。
    pub name: Option<String>,
    /// `shell\open\command` の既定の値。
    pub command: String,
}

/// 選べるブラウザ 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Browser {
    /// 見せる名前。
    pub name: String,
    /// StartMenuInternet の下のキーの名前。
    pub key: String,
    /// exe のパス。
    pub exe: String,
    /// 知っているブラウザなら、その表の行。
    pub known: Option<&'static KnownBrowser>,
    /// profile の並び (知らないブラウザは空)。
    pub profiles: Vec<Profile>,
}

impl Browser {
    /// 設定の行の名前に使う名前。知っているブラウザは表の短い名前、ほかは StartMenuInternet のキー。
    pub fn id(&self) -> String {
        match self.known {
            Some(k) => k.id.to_string(),
            None => self.key.clone(),
        }
    }
}

fn is_ie(key: &str, exe: &str) -> bool {
    key.eq_ignore_ascii_case("IEXPLORE.EXE") || normalize(exe).ends_with(r"\iexplore.exe")
}

fn known_index(known: Option<&'static KnownBrowser>) -> usize {
    known
        .and_then(|k| KNOWN_BROWSERS.iter().position(|b| std::ptr::eq(b, k)))
        .unwrap_or(KNOWN_BROWSERS.len())
}

/// 登録の並びから選べるブラウザの並びを作る。
///
/// 自分 (キーが `self_key` か exe が `self_exe`) と IE を除き、同じ exe は最初のものだけを残す。
/// 並びは知っているブラウザの表の順、その後に知らないブラウザを名前の順。
pub fn collect_browsers(
    entries: Vec<RegisteredBrowser>,
    self_key: &str,
    self_exe: &str,
    load_profiles: impl Fn(&'static KnownBrowser) -> Vec<Profile>,
) -> Vec<Browser> {
    let mut browsers: Vec<Browser> = Vec::new();
    for entry in entries {
        let Some(exe) = exe_from_command(&entry.command) else {
            continue;
        };
        if entry.key.eq_ignore_ascii_case(self_key)
            || same_path(&exe, self_exe)
            || is_ie(&entry.key, &exe)
            || browsers.iter().any(|b| same_path(&b.exe, &exe))
        {
            continue;
        }
        let known = identify(&exe);
        let name = match (known, entry.name.as_deref().map(str::trim)) {
            (Some(k), _) => k.name.to_string(),
            (None, Some(name)) if !name.is_empty() && !name.starts_with('@') => name.to_string(),
            (None, _) => entry.key.clone(),
        };
        let profiles = known.map(&load_profiles).unwrap_or_default();
        browsers.push(Browser {
            name,
            key: entry.key.clone(),
            exe,
            known,
            profiles,
        });
    }
    browsers.sort_by_cached_key(|b| (known_index(b.known), b.name.to_lowercase()));
    browsers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, name: Option<&str>, command: &str) -> RegisteredBrowser {
        RegisteredBrowser {
            key: key.to_string(),
            name: name.map(str::to_string),
            command: command.to_string(),
        }
    }

    #[test]
    fn identify_known_paths() {
        let name = |p: &str| identify(p).map(|b| b.name);
        assert_eq!(
            name(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            Some("Google Chrome")
        );
        assert_eq!(
            name(r"C:\Users\u\AppData\Local\Google\Chrome\Application\chrome.exe"),
            Some("Google Chrome")
        );
        assert_eq!(
            name(r"C:\PROGRAM FILES (X86)\MICROSOFT\EDGE\APPLICATION\MSEDGE.EXE"),
            Some("Microsoft Edge")
        );
        assert_eq!(
            name("C:/Program Files/BraveSoftware/Brave-Browser/Application/brave.exe"),
            Some("Brave")
        );
        assert_eq!(name(r"C:\Program Files\Mozilla Firefox\firefox.exe"), None);
    }

    #[test]
    fn beta_is_not_stable() {
        assert_eq!(
            identify(r"C:\Program Files\Google\Chrome Beta\Application\chrome.exe")
                .unwrap()
                .name,
            "Google Chrome Beta"
        );
        assert_eq!(
            identify(r"C:\Users\u\AppData\Local\Chromium\Application\chrome.exe")
                .unwrap()
                .name,
            "Chromium"
        );
    }

    #[test]
    fn exe_from_command_cases() {
        assert_eq!(
            exe_from_command(r#""C:\Program Files\x\a.exe" --flag"#).as_deref(),
            Some(r"C:\Program Files\x\a.exe")
        );
        assert_eq!(
            exe_from_command(r"C:\Program Files\x\a.exe --flag").as_deref(),
            Some(r"C:\Program Files\x\a.exe")
        );
        assert_eq!(
            exe_from_command(r"C:\x\a.EXE").as_deref(),
            Some(r"C:\x\a.EXE")
        );
        assert_eq!(exe_from_command(r#""C:\x\a.exe"#), None);
        assert_eq!(exe_from_command("   "), None);
    }

    #[test]
    fn collect_skips_self_ie_and_duplicates() {
        let entries = vec![
            entry(
                "Firefox-308046B0AF4A39CB",
                Some("Mozilla Firefox"),
                r#""C:\Program Files\Mozilla Firefox\firefox.exe""#,
            ),
            entry(
                "Google Chrome",
                Some("Google Chrome"),
                r#""C:\Program Files\Google\Chrome\Application\chrome.exe""#,
            ),
            entry(
                "IEXPLORE.EXE",
                Some("Internet Explorer"),
                r#""C:\Program Files\Internet Explorer\iexplore.exe""#,
            ),
            entry(
                "LinkPicker",
                Some("Link Picker"),
                r#""C:\Users\u\AppData\Local\Programs\link-picker\link-picker.exe""#,
            ),
            entry(
                "Microsoft Edge",
                Some("@C:\\x.dll,-1"),
                r#""C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe""#,
            ),
            entry(
                "Google Chrome.ABC",
                Some("Google Chrome"),
                r#""c:\program files\google\chrome\application\CHROME.EXE""#,
            ),
            entry("Broken", None, ""),
            entry("Unnamed", Some("@C:\\y.dll,-2"), r#""C:\Tools\other.exe""#),
        ];
        let browsers = collect_browsers(
            entries,
            "LinkPicker",
            r"C:\elsewhere\link-picker.exe",
            |k| {
                vec![Profile {
                    dir: "Default".to_string(),
                    name: k.name.to_string(),
                    email: None,
                    picture_file: None,
                    avatar_color: None,
                }]
            },
        );
        let names: Vec<&str> = browsers.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Google Chrome",
                "Microsoft Edge",
                "Mozilla Firefox",
                "Unnamed"
            ]
        );
        assert_eq!(browsers[0].profiles.len(), 1);
        assert!(browsers[2].profiles.is_empty());
        assert_eq!(browsers[2].known, None);
    }

    #[test]
    fn known_ids_are_unique() {
        let mut ids: Vec<&str> = KNOWN_BROWSERS.iter().map(|b| b.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), KNOWN_BROWSERS.len());
        assert!(
            ids.iter()
                .all(|id| !id.is_empty() && !id.contains(['/', ',', '=']))
        );
        assert_eq!(
            identify(r"C:\x\Google\Chrome\Application\chrome.exe")
                .unwrap()
                .id,
            "chrome"
        );
    }

    #[test]
    fn browser_id_is_short_name_or_key() {
        let browsers = collect_browsers(
            vec![
                entry(
                    "Google Chrome",
                    None,
                    r#""C:\Program Files\Google\Chrome\Application\chrome.exe""#,
                ),
                entry(
                    "Firefox-308046B0AF4A39CB",
                    Some("Mozilla Firefox"),
                    r#""C:\Program Files\Mozilla Firefox\firefox.exe""#,
                ),
            ],
            "LinkPicker",
            r"C:\lp\link-picker.exe",
            |_| vec![],
        );
        assert_eq!(browsers[0].id(), "chrome");
        assert_eq!(browsers[0].key, "Google Chrome");
        assert_eq!(browsers[1].id(), "Firefox-308046B0AF4A39CB");
    }

    #[test]
    fn collect_skips_self_by_exe() {
        let entries = vec![entry("SomethingElse", None, r#""C:\lp\link-picker.exe""#)];
        assert!(
            collect_browsers(entries, "LinkPicker", r"c:\LP\link-picker.exe", |_| vec![])
                .is_empty()
        );
    }
}
