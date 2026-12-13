//! 窓の AppUserModelID (AUMID) から profile を見分ける。
//!
//! Chromium 系のブラウザは、profile ごとに窓の AUMID を変える。既定の User Data の `Default` は
//! `<base>` (`Chrome`・`MSEdge` など)、ほかは `<base>.UserData.<フォルダ名から英数字と . だけを残したもの>`
//! (`Chrome.UserData.Profile1`)。PWA の窓は `<base>._crx_<id>...` のように間に部品が入る。
//! base はブラウザごとに違うので、exe で見分けた後、AUMID は形だけで読む。

use crate::profile::Profile;

/// フォルダ名から AUMID に入る形を作る (英数字と `.` だけを残す)。
pub fn profile_id(dir: &str) -> String {
    dir.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect()
}

/// AUMID の形。
#[derive(Debug, PartialEq, Eq)]
pub enum AumidKind<'a> {
    /// `<base>` だけ (既定の User Data の Default)。
    Default,
    /// `<base>.UserData.<id>`。
    Profile(&'a str),
    /// ほか (PWA・別の User Data など)。
    Other,
}

/// AUMID の形を読む。
pub fn classify(aumid: &str) -> AumidKind<'_> {
    let parts: Vec<&str> = aumid.split('.').collect();
    match parts.as_slice() {
        [base] if !base.is_empty() => AumidKind::Default,
        [base, user_data, id]
            if !base.is_empty() && user_data.eq_ignore_ascii_case("UserData") && !id.is_empty() =>
        {
            AumidKind::Profile(id)
        }
        _ => AumidKind::Other,
    }
}

/// AUMID の窓が、どの profile の窓か (フォルダ名) を返す。profile の窓でなければ None。
pub fn profile_dir_for<'a>(aumid: &str, profiles: &'a [Profile]) -> Option<&'a str> {
    let found = match classify(aumid) {
        AumidKind::Default => profiles.iter().find(|p| p.dir == "Default"),
        AumidKind::Profile(id) => profiles
            .iter()
            .find(|p| profile_id(&p.dir).eq_ignore_ascii_case(id)),
        AumidKind::Other => None,
    };
    found.map(|p| p.dir.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profiles() -> Vec<Profile> {
        ["Default", "Profile 1", "Profile 2"]
            .iter()
            .map(|d| Profile {
                dir: d.to_string(),
                name: d.to_string(),
                email: None,
            })
            .collect()
    }

    #[test]
    fn profile_id_strips_spaces_and_symbols() {
        assert_eq!(profile_id("Profile 1"), "Profile1");
        assert_eq!(profile_id("Guest Profile"), "GuestProfile");
        assert_eq!(profile_id("a_b-c.d"), "abc.d");
    }

    #[test]
    fn chrome_profile_window() {
        let ps = profiles();
        assert_eq!(
            profile_dir_for("Chrome.UserData.Profile1", &ps),
            Some("Profile 1")
        );
        assert_eq!(
            profile_dir_for("chrome.userdata.profile2", &ps),
            Some("Profile 2")
        );
    }

    #[test]
    fn default_window() {
        let ps = profiles();
        assert_eq!(profile_dir_for("Chrome", &ps), Some("Default"));
        assert_eq!(profile_dir_for("MSEdge", &ps), Some("Default"));
    }

    #[test]
    fn pwa_window_is_not_a_profile_window() {
        let ps = profiles();
        assert_eq!(
            profile_dir_for("Chrome._crx_abcdefg.UserData.Profile1", &ps),
            None
        );
        assert_eq!(profile_dir_for("Chrome._crx_abcdefg", &ps), None);
        assert_eq!(classify("Chrome._crx_abcdefg"), AumidKind::Other);
    }

    #[test]
    fn unknown_or_empty_is_none() {
        let ps = profiles();
        assert_eq!(profile_dir_for("Chrome.UserData.Profile9", &ps), None);
        assert_eq!(profile_dir_for("Chrome.Other.Profile1", &ps), None);
        assert_eq!(profile_dir_for("", &ps), None);
        assert_eq!(profile_dir_for("Chrome", &[]), None);
    }
}
