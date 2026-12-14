//! `--list` の文。見つけたブラウザ・profile・desktop・今の desktop・ブラウザの窓を出す。
//! 窓の題はページの題が混ざるので出さない。

use std::fmt::Write as _;

use crate::aumid::profile_dir_for;
use crate::browser::{Browser, same_path};
use crate::desktop::{Desktop, Guid};

/// ブラウザの窓 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    /// 窓のハンドル。
    pub hwnd: isize,
    /// 窓のプロセスの exe。
    pub exe: String,
    /// 窓の AUMID。
    pub aumid: Option<String>,
    /// 窓の desktop。
    pub desktop: Option<Guid>,
    /// 最小化しているか。
    pub minimized: bool,
}

/// 窓の profile を見せる文。
pub fn window_profile(window: &WindowInfo, browser: Option<&Browser>) -> String {
    match (browser, window.aumid.as_deref()) {
        (Some(b), _) if b.profiles.is_empty() => "-".to_string(),
        (Some(b), Some(aumid)) => profile_dir_for(aumid, &b.profiles)
            .map(str::to_string)
            .unwrap_or_else(|| "(profile の窓でない)".to_string()),
        (Some(_), None) => "(AUMID なし)".to_string(),
        (None, _) => "-".to_string(),
    }
}

/// 一覧の文を作る。
pub fn format_listing(
    version: &str,
    browsers: &[Browser],
    desktops: &[Desktop],
    current: Option<Guid>,
    windows: &[WindowInfo],
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "link-picker {version}");

    let _ = writeln!(out, "\nブラウザ ({})", browsers.len());
    for b in browsers {
        let _ = writeln!(out, "  {}  {}", b.name, b.exe);
        if b.known.is_none() {
            let _ = writeln!(out, "    (Chromium 系でないので profile を読まない)");
        } else if b.profiles.is_empty() {
            let _ = writeln!(out, "    (profile が見つからない)");
        }
        for p in &b.profiles {
            let email = p.email.as_deref().unwrap_or("");
            let _ = writeln!(out, "    {:<10}  {}  {email}", p.dir, p.name);
        }
    }

    let number_of = |id: Guid| desktops.iter().find(|d| d.id == id).map(|d| d.number);
    let current_text = match current {
        Some(id) => number_of(id)
            .map(|n| n.to_string())
            .unwrap_or_else(|| id.to_string()),
        None => "?".to_string(),
    };
    let _ = writeln!(out, "\ndesktop ({})  今: {current_text}", desktops.len());
    for d in desktops {
        let mark = if Some(d.id) == current {
            "  ← 今"
        } else {
            ""
        };
        let _ = writeln!(out, "  {}  {}  {}{mark}", d.number, d.id, d.label());
    }

    let _ = writeln!(out, "\nブラウザの窓 ({})", windows.len());
    for w in windows {
        let browser = browsers.iter().find(|b| same_path(&b.exe, &w.exe));
        let name = browser.map(|b| b.name.as_str()).unwrap_or(&w.exe);
        let desktop = match w.desktop {
            Some(id) => number_of(id)
                .map(|n| n.to_string())
                .unwrap_or_else(|| id.to_string()),
            None => "?".to_string(),
        };
        let aumid = w.aumid.as_deref().unwrap_or("-");
        let minimized = if w.minimized { "  最小化" } else { "" };
        let _ = writeln!(
            out,
            "  {:#010x}  {name}  profile={}  desktop={desktop}  aumid={aumid}{minimized}",
            w.hwnd,
            window_profile(w, browser),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::KNOWN_BROWSERS;
    use crate::profile::Profile;

    #[test]
    fn listing_mentions_profiles_desktops_and_windows() {
        let chrome = Browser {
            name: "Google Chrome".to_string(),
            exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
            known: Some(&KNOWN_BROWSERS[0]),
            profiles: vec![
                Profile {
                    dir: "Default".to_string(),
                    name: "Home".to_string(),
                    email: None,
                },
                Profile {
                    dir: "Profile 1".to_string(),
                    name: "Work".to_string(),
                    email: Some("a@example.com".to_string()),
                },
            ],
        };
        let desktops = vec![
            Desktop {
                id: Guid(1),
                number: 1,
                name: None,
            },
            Desktop {
                id: Guid(2),
                number: 2,
                name: None,
            },
        ];
        let windows = vec![
            WindowInfo {
                hwnd: 0x1234,
                exe: r"c:\program files\google\chrome\application\chrome.exe".to_string(),
                aumid: Some("Chrome.UserData.Profile1".to_string()),
                desktop: Some(Guid(2)),
                minimized: false,
            },
            WindowInfo {
                hwnd: 0x5678,
                exe: chrome.exe.clone(),
                aumid: Some("Chrome._crx_abc".to_string()),
                desktop: Some(Guid(1)),
                minimized: true,
            },
        ];
        let text = format_listing("0.1.0", &[chrome], &desktops, Some(Guid(2)), &windows);
        assert!(text.contains("Profile 1   Work  a@example.com"), "{text}");
        assert!(text.contains("desktop (2)  今: 2"), "{text}");
        assert!(text.contains("デスクトップ 2  ← 今"), "{text}");
        assert!(
            text.contains(
                "0x00001234  Google Chrome  profile=Profile 1  desktop=2  aumid=Chrome.UserData.Profile1"
            ),
            "{text}"
        );
        assert!(
            text.contains("profile=(profile の窓でない)  desktop=1  aumid=Chrome._crx_abc  最小化"),
            "{text}"
        );
    }
}
