//! 受け取った URL の確かめ。http・https だけを受ける。

use std::fmt;

/// URL を断るわけ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlError {
    /// 空。
    Empty,
    /// http・https の URL でない。
    NotHttp(String),
    /// 改行などの制御文字を含む。
    ControlChar,
}

impl fmt::Display for UrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UrlError::Empty => write!(f, "URL が空です"),
            UrlError::NotHttp(url) => {
                write!(f, "http・https の URL でないので開きません: {url}")
            }
            UrlError::ControlChar => {
                write!(f, "URL に改行などの制御文字が入っているので開きません")
            }
        }
    }
}

/// URL を確かめ、前後の空白を除いたものを返す。
pub fn validate_url(raw: &str) -> Result<String, UrlError> {
    let url = raw.trim();
    if url.is_empty() {
        return Err(UrlError::Empty);
    }
    if url.chars().any(char::is_control) {
        return Err(UrlError::ControlChar);
    }
    let rest = strip_prefix_ignore_ascii_case(url, "https://")
        .or_else(|| strip_prefix_ignore_ascii_case(url, "http://"));
    match rest {
        Some(host_and_more) if !host_and_more.is_empty() && !host_and_more.starts_with('/') => {
            Ok(url.to_string())
        }
        _ => Err(UrlError::NotHttp(url.to_string())),
    }
}

fn strip_prefix_ignore_ascii_case<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let head = s.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &s[prefix.len()..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert_eq!(
            validate_url("HTTPS://example.com/a?b=c"),
            Ok("HTTPS://example.com/a?b=c".to_string())
        );
        assert_eq!(
            validate_url("http://example.com"),
            Ok("http://example.com".to_string())
        );
    }

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(
            validate_url("  https://e.com  "),
            Ok("https://e.com".to_string())
        );
    }

    #[test]
    fn keeps_spaces_and_quotes_inside() {
        assert_eq!(
            validate_url(r#"https://e.com/a b"c"#),
            Ok(r#"https://e.com/a b"c"#.to_string())
        );
    }

    #[test]
    fn rejects_other_schemes() {
        for u in [
            "file:///C:/x",
            "javascript:alert(1)",
            "--new-window",
            "ftp://x",
            "https://",
            "https:/e.com",
            "mailto:a@example.com",
        ] {
            assert!(
                matches!(validate_url(u), Err(UrlError::NotHttp(_))),
                "{u} を断らなかった"
            );
        }
    }

    #[test]
    fn rejects_control_chars() {
        assert_eq!(
            validate_url("https://e.com/\n--x"),
            Err(UrlError::ControlChar)
        );
        assert_eq!(
            validate_url("https://e.com/\u{7f}"),
            Err(UrlError::ControlChar)
        );
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(validate_url("   "), Err(UrlError::Empty));
    }
}
