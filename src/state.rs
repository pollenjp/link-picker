//! 前に選んだものの控え (`%APPDATA%\link-picker\state.json`)。

use serde_json::{Value, json};

/// 前に選んだブラウザと profile。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// ブラウザの exe のパス。
    pub browser_exe: String,
    /// profile のフォルダ名 (profile の分からないブラウザは None)。
    pub profile: Option<String>,
}

/// 控えの JSON を読む。読めなければ None。
pub fn parse_state(json: &str) -> Option<Choice> {
    let root: Value = serde_json::from_str(json).ok()?;
    let last = root.get("last")?;
    let browser_exe = last.get("browser")?.as_str()?.to_string();
    let profile = last
        .get("profile")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(Choice {
        browser_exe,
        profile,
    })
}

/// 控えの JSON を作る。
pub fn state_json(choice: &Choice) -> String {
    let root = json!({
        "version": 1,
        "last": { "browser": choice.browser_exe, "profile": choice.profile },
    });
    format!("{root:#}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_roundtrip() {
        let choice = Choice {
            browser_exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
            profile: Some("Profile 1".to_string()),
        };
        assert_eq!(parse_state(&state_json(&choice)), Some(choice));
        let plain = Choice {
            browser_exe: r"C:\x\firefox.exe".to_string(),
            profile: None,
        };
        assert_eq!(parse_state(&state_json(&plain)), Some(plain));
    }

    #[test]
    fn broken_state_is_none() {
        assert_eq!(parse_state(""), None);
        assert_eq!(parse_state("{}"), None);
        assert_eq!(parse_state(r#"{"last": {"profile": "x"}}"#), None);
    }
}
