//! Chromium 系のブラウザの profile。User Data の `Local State` (JSON) の `profile.info_cache` から読む。

use serde_json::Value;

/// profile 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// User Data の下のフォルダ名 (`Default`・`Profile 1` など)。`--profile-directory` に渡す。
    pub dir: String,
    /// 見せる名前。
    pub name: String,
    /// サインインしたアカウントのメール。
    pub email: Option<String>,
}

/// `Local State` の中身から profile の並びを作る。
///
/// 並びは `profile.profiles_order` の順で、そこに無いものは Default → Profile N (数の順) → ほか (名前の順)。
/// `is_ephemeral`・`is_omitted_from_profile_list` が true のものは除く。
pub fn parse_local_state(json: &str) -> Result<Vec<Profile>, String> {
    let root: Value =
        serde_json::from_str(json).map_err(|e| format!("Local State を読めません: {e}"))?;
    let Some(cache) = root
        .pointer("/profile/info_cache")
        .and_then(Value::as_object)
    else {
        return Ok(Vec::new());
    };
    let order: Vec<&str> = root
        .pointer("/profile/profiles_order")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut profiles: Vec<Profile> = cache
        .iter()
        .filter(|(_, info)| {
            !flag(info, "is_ephemeral") && !flag(info, "is_omitted_from_profile_list")
        })
        .map(|(dir, info)| Profile {
            dir: dir.clone(),
            name: display_name(dir, info),
            email: text(info, "user_name").map(str::to_string),
        })
        .collect();
    profiles.sort_by_cached_key(|p| sort_key(&order, &p.dir));
    Ok(profiles)
}

fn flag(info: &Value, key: &str) -> bool {
    info.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn text<'a>(info: &'a Value, key: &str) -> Option<&'a str> {
    info.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn display_name(dir: &str, info: &Value) -> String {
    if flag(info, "is_using_default_name") {
        if let Some(gaia) = text(info, "gaia_name") {
            return gaia.to_string();
        }
    }
    text(info, "name")
        .or_else(|| text(info, "shortcut_name"))
        .unwrap_or(dir)
        .to_string()
}

/// 並べる鍵: profiles_order にあるもの → Default → Profile N → ほか。
fn sort_key(order: &[&str], dir: &str) -> (u8, usize, String) {
    if let Some(pos) = order.iter().position(|d| *d == dir) {
        return (0, pos, String::new());
    }
    if dir == "Default" {
        return (1, 0, String::new());
    }
    if let Some(n) = dir
        .strip_prefix("Profile ")
        .and_then(|n| n.parse::<usize>().ok())
    {
        return (2, n, String::new());
    }
    (3, 0, dir.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs(ps: &[Profile]) -> Vec<&str> {
        ps.iter().map(|p| p.dir.as_str()).collect()
    }

    #[test]
    fn reads_info_cache_in_profiles_order() {
        let json = r#"{"profile": {
            "profiles_order": ["Profile 2", "Gone", "Default"],
            "info_cache": {
                "Default": {"name": "Home"},
                "Profile 1": {"name": "Side"},
                "Profile 2": {"name": "Work"}
            }
        }}"#;
        let ps = parse_local_state(json).unwrap();
        assert_eq!(dirs(&ps), ["Profile 2", "Default", "Profile 1"]);
        assert_eq!(ps[0].name, "Work");
    }

    #[test]
    fn orders_unlisted_profiles_naturally() {
        let json = r#"{"profile": {"info_cache": {
            "Profile 10": {"name": "a"},
            "Profile 2": {"name": "b"},
            "Other": {"name": "c"},
            "Default": {"name": "d"}
        }}}"#;
        let ps = parse_local_state(json).unwrap();
        assert_eq!(dirs(&ps), ["Default", "Profile 2", "Profile 10", "Other"]);
    }

    #[test]
    fn display_name_rules() {
        let json = r#"{"profile": {"info_cache": {
            "Default": {"name": "Home", "is_using_default_name": false, "gaia_name": "Alex Doe"},
            "Profile 1": {"name": "Person 1", "is_using_default_name": true, "gaia_name": "Sam Roe"},
            "Profile 2": {"name": "", "shortcut_name": "Short"},
            "Profile 3": {"name": " "}
        }}}"#;
        let ps = parse_local_state(json).unwrap();
        let names: Vec<&str> = ps.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Home", "Sam Roe", "Short", "Profile 3"]);
    }

    #[test]
    fn email_from_user_name() {
        let json = r#"{"profile": {"info_cache": {
            "Default": {"name": "a", "user_name": "a@example.com"},
            "Profile 1": {"name": "b", "user_name": ""}
        }}}"#;
        let ps = parse_local_state(json).unwrap();
        assert_eq!(ps[0].email.as_deref(), Some("a@example.com"));
        assert_eq!(ps[1].email, None);
    }

    #[test]
    fn skips_ephemeral_and_omitted() {
        let json = r#"{"profile": {"info_cache": {
            "Default": {"name": "a"},
            "Profile 1": {"name": "b", "is_ephemeral": true},
            "Profile 2": {"name": "c", "is_omitted_from_profile_list": true}
        }}}"#;
        assert_eq!(dirs(&parse_local_state(json).unwrap()), ["Default"]);
    }

    #[test]
    fn missing_info_cache_is_empty() {
        assert!(parse_local_state(r#"{"browser": {}}"#).unwrap().is_empty());
    }

    #[test]
    fn invalid_json_is_error() {
        assert!(parse_local_state("{").is_err());
    }
}
