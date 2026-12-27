//! 窓の AppUserModelID (AUMID) から profile を見分ける。
//!
//! Chromium 系のブラウザは、profile ごとに窓の AUMID を変える。既定の User Data の `Default` は
//! `<base>` (`Chrome`・`MSEdge` など)、ほかは `<base>.UserData.<フォルダ名から英数字と . だけを残したもの>`
//! (`Chrome.UserData.Profile1`)。per-user の install (Chrome Canary など) は base の後ろに
//! `.<利用者の SID の MD5 を base32 にした 26 字>` が付く (長いと真ん中が切られる)。PWA の窓は
//! `<base>._crx_<id>...` のように間に部品が入る。
//! base はブラウザごとに違うので、exe で見分けた後、AUMID は右から形だけで読む。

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
    /// `<base>` か `<base>.<per-user の接尾辞>` (既定の User Data の Default)。
    Default,
    /// `<base>[.<per-user の接尾辞>].UserData.<id>`。
    Profile(&'a str),
    /// ほか (PWA・別の User Data など)。
    Other,
}

/// per-user の install の接尾辞 (base32 の大文字と 2〜7) か。
fn is_user_suffix(part: &str) -> bool {
    part.bytes()
        .all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b))
}

/// PWA などのアプリの部品 (`_crx_<id>`) か。
fn is_app_part(part: &str) -> bool {
    part.get(..5)
        .is_some_and(|head| head.eq_ignore_ascii_case("_crx_"))
}

/// AUMID の形を読む。
pub fn classify(aumid: &str) -> AumidKind<'_> {
    let parts: Vec<&str> = aumid.split('.').collect();
    if parts.iter().any(|p| p.is_empty() || is_app_part(p)) {
        return AumidKind::Other;
    }
    match parts.as_slice() {
        [_base] => AumidKind::Default,
        [_base, suffix] if is_user_suffix(suffix) => AumidKind::Default,
        [_base, .., user_data, id] if user_data.eq_ignore_ascii_case("UserData") => {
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
                picture_file: None,
                avatar_color: None,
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
    fn per_user_default_window() {
        let ps = profiles();
        assert_eq!(
            profile_dir_for("Chrome.ABCDEFGHIJKLMNOPQRSTUVWX23", &ps),
            Some("Default")
        );
        assert_eq!(classify("Chrome.abcdef"), AumidKind::Other);
    }

    #[test]
    fn per_user_profile_window() {
        let ps = profiles();
        assert_eq!(
            profile_dir_for("ChromeCanary.ABCDEFGHWX234567QR.UserData.Profile1", &ps),
            Some("Profile 1")
        );
        assert_eq!(
            profile_dir_for("Chrome.ABCDEFGH._crx_abcdefg.UserData.Profile1", &ps),
            None
        );
    }

    #[test]
    fn other_user_data_dir_is_none() {
        let ps = profiles();
        assert_eq!(profile_dir_for("Chrome.MyData.Default", &ps), None);
        assert_eq!(profile_dir_for("Chrome..UserData.Profile1", &ps), None);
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
