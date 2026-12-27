//! 開いたページの履歴 (`%APPDATA%\link-picker\history.json`) のデータ型と操作。
//!
//! Windows に依らない芯として、JSON の読み書き・破損耐性・件数上限の切り捨て・絞り込み・
//! UTC RFC3339 の読み書き・元のブラウザ/profile の解決を持つ。

use serde_json::{Value, json};

use crate::browser::{Browser, same_path};
use crate::model::{row_id, same_id};
use crate::profile::Profile;

/// 履歴ファイルの形の版。
pub const VERSION: u32 = 1;
/// 履歴の保存件数上限の既定値。
pub const DEFAULT_LIMIT: usize = 500;
/// 履歴の保存件数上限の最小値。
pub const MIN_LIMIT: usize = 1;
/// 履歴の保存件数上限の最大値。
pub const MAX_LIMIT: usize = 10_000;

/// 開いたページ 1 件の記録。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    /// 開いた日時 (UTC RFC3339 `YYYY-MM-DDTHH:MM:SSZ`)。
    pub opened_at: String,
    /// 開いた URL。
    pub url: String,
    /// 行の名前 (`chrome/Profile 1` など)。
    pub browser_id: String,
    /// ブラウザの exe のパス。
    pub browser_exe: String,
    /// profile のフォルダ名 (profile の無いブラウザは None)。
    pub profile: Option<String>,
    /// ブラウザと profile の見せる名前 (`Google Chrome · Work` など)。
    pub browser_label: String,
    /// 開いた desktop の名前 (分からなければ None)。
    pub desktop_name: Option<String>,
}

/// 履歴ファイルの中身。`entries` は新しい順 (先頭が最新)。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HistoryFile {
    /// 開いた履歴 (新しい順)。
    pub entries: Vec<HistoryEntry>,
}

/// 日時 (UTC またはローカル)。外部 crate なしで RFC3339 と表示を扱う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTime {
    /// 年 (例: 2026)。
    pub year: u16,
    /// 月 (1..=12)。
    pub month: u8,
    /// 日 (1..=31)。
    pub day: u8,
    /// 時 (0..=23)。
    pub hour: u8,
    /// 分 (0..=59)。
    pub minute: u8,
    /// 秒 (0..=59)。
    pub second: u8,
}

impl DateTime {
    /// UTC RFC3339 (`YYYY-MM-DDTHH:MM:SSZ`) にする。
    pub fn format_utc_rfc3339(self) -> String {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }

    /// UTC RFC3339 (`YYYY-MM-DDTHH:MM:SSZ`) を読む。形や範囲が不正なら None。
    pub fn parse_utc_rfc3339(text: &str) -> Option<DateTime> {
        let b = text.trim().as_bytes();
        if b.len() != 20
            || b[4] != b'-'
            || b[7] != b'-'
            || (b[10] != b'T' && b[10] != b't')
            || b[13] != b':'
            || b[16] != b':'
            || (b[19] != b'Z' && b[19] != b'z')
        {
            return None;
        }
        let year: u16 = text.trim()[0..4].parse().ok()?;
        let month: u8 = text.trim()[5..7].parse().ok()?;
        let day: u8 = text.trim()[8..10].parse().ok()?;
        let hour: u8 = text.trim()[11..13].parse().ok()?;
        let minute: u8 = text.trim()[14..16].parse().ok()?;
        let second: u8 = text.trim()[17..19].parse().ok()?;
        if !(1..=12).contains(&month)
            || !(1..=days_in_month(year, month)).contains(&day)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return None;
        }
        Some(DateTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    /// 履歴一覧の時刻列の字。当日なら `HH:MM`、それ以外は `MM/DD HH:MM`。
    pub fn format_list_time(self, today: (u16, u8, u8)) -> String {
        if (self.year, self.month, self.day) == today {
            format!("{:02}:{:02}", self.hour, self.minute)
        } else {
            format!(
                "{:02}/{:02} {:02}:{:02}",
                self.month, self.day, self.hour, self.minute
            )
        }
    }
}

fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

impl HistoryFile {
    /// 新しい履歴を先頭へ積み、`limit` 件を超える古いものを末尾から捨てる。
    pub fn push(&mut self, entry: HistoryEntry, limit: usize) {
        self.entries.insert(0, entry);
        self.truncate(limit);
    }

    /// 件数上限に合わせて末尾から切る。
    pub fn truncate(&mut self, limit: usize) {
        let cap = limit.clamp(MIN_LIMIT, MAX_LIMIT);
        self.entries.truncate(cap);
    }

    /// 指定位置の履歴を 1 件消す。消せたら true。
    pub fn remove_at(&mut self, index: usize) -> bool {
        if index < self.entries.len() {
            self.entries.remove(index);
            true
        } else {
            false
        }
    }

    /// 日時と URL が一致する最初の 1 件を消す (別プロセスが先頭へ追記しても狙った行を消せる)。
    pub fn remove_matching(&mut self, opened_at: &str, url: &str) -> bool {
        if let Some(pos) = self
            .entries
            .iter()
            .position(|e| e.opened_at == opened_at && e.url == url)
        {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }

    /// すべての履歴を消す。1 件以上消したら true。
    pub fn clear(&mut self) -> bool {
        let had = !self.entries.is_empty();
        self.entries.clear();
        had
    }

    /// 絞り込み語に合う履歴の index を新しい順に返す。
    pub fn filter_indices(&self, query: &str) -> Vec<usize> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| matches_query(e, query))
            .map(|(i, _)| i)
            .collect()
    }
}

/// 履歴 1 件が絞り込み語に合うか (大文字小文字無視の部分一致: URL・`browserLabel`・`desktopName`)。
pub fn matches_query(entry: &HistoryEntry, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    if entry.url.to_lowercase().contains(&needle)
        || entry.browser_label.to_lowercase().contains(&needle)
    {
        return true;
    }
    entry
        .desktop_name
        .as_deref()
        .is_some_and(|d| d.to_lowercase().contains(&needle))
}

fn parse_entry(v: &Value) -> Option<HistoryEntry> {
    let obj = v.as_object()?;
    let opened_at = obj.get("openedAt")?.as_str()?.trim().to_string();
    let url = obj.get("url")?.as_str()?.trim().to_string();
    let browser_exe = obj.get("browserExe")?.as_str()?.trim().to_string();
    if opened_at.is_empty() || url.is_empty() || browser_exe.is_empty() {
        return None;
    }
    let browser_id = obj
        .get("browserId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let profile = obj
        .get("profile")
        .and_then(Value::as_str)
        .map(str::to_string);
    let browser_label = obj
        .get("browserLabel")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if !browser_id.is_empty() {
                browser_id.clone()
            } else {
                browser_exe.clone()
            }
        });
    let desktop_name = obj
        .get("desktopName")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string);
    Some(HistoryEntry {
        opened_at,
        url,
        browser_id,
        browser_exe,
        profile,
        browser_label,
        desktop_name,
    })
}

/// `history.json` を読む。ファイルが無い・壊れているときは空。不正なエントリは飛ばして読めるものだけ残す。
pub fn parse_history(text: Option<&str>) -> HistoryFile {
    let Some(text) = text else {
        return HistoryFile::default();
    };
    let Ok(root) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) else {
        return HistoryFile::default();
    };
    let Some(entries) = root.get("entries").and_then(Value::as_array) else {
        return HistoryFile::default();
    };
    HistoryFile {
        entries: entries.iter().filter_map(parse_entry).collect(),
    }
}

/// `history.json` の中身 (BOM なし UTF-8 JSON)。
pub fn render_history(history: &HistoryFile) -> String {
    let entries: Vec<Value> = history
        .entries
        .iter()
        .map(|e| {
            json!({
                "openedAt": e.opened_at,
                "url": e.url,
                "browserId": e.browser_id,
                "browserExe": e.browser_exe,
                "profile": e.profile,
                "browserLabel": e.browser_label,
                "desktopName": e.desktop_name,
            })
        })
        .collect();
    let root = json!({
        "v": VERSION,
        "entries": entries,
    });
    format!("{root:#}\n")
}

/// 履歴の 1 件から、今の PC にある元のブラウザと profile を探す (`Shift+Enter` 用)。
///
/// まず `browserId` (大文字小文字を区別しない) で探し、見つからなければ `browserExe` と `profile` で探す。
pub fn find_browser_for_entry<'a>(
    entry: &HistoryEntry,
    browsers: &'a [Browser],
) -> Option<(&'a Browser, Option<&'a Profile>)> {
    if !entry.browser_id.is_empty() {
        for browser in browsers {
            if browser.profiles.is_empty() {
                if same_id(&row_id(browser, None), &entry.browser_id) {
                    return Some((browser, None));
                }
            } else {
                for profile in &browser.profiles {
                    if same_id(&row_id(browser, Some(profile)), &entry.browser_id) {
                        return Some((browser, Some(profile)));
                    }
                }
            }
        }
    }
    let browser = browsers
        .iter()
        .find(|b| same_path(&b.exe, &entry.browser_exe))?;
    match entry.profile.as_deref() {
        Some(dir) => {
            let profile = browser
                .profiles
                .iter()
                .find(|p| p.dir.eq_ignore_ascii_case(dir))?;
            Some((browser, Some(profile)))
        }
        None if browser.profiles.is_empty() => Some((browser, None)),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::KNOWN_BROWSERS;

    fn sample(i: usize) -> HistoryEntry {
        HistoryEntry {
            opened_at: format!("2026-12-22T09:50:{:02}Z", i % 60),
            url: format!("https://example.com/page-{i}"),
            browser_id: "chrome/Profile 1".to_string(),
            browser_exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
            profile: Some("Profile 1".to_string()),
            browser_label: "Google Chrome · Work".to_string(),
            desktop_name: Some("Desktop 2".to_string()),
        }
    }

    #[test]
    fn roundtrip_and_bom() {
        let mut h = HistoryFile::default();
        h.push(sample(1), DEFAULT_LIMIT);
        h.push(sample(2), DEFAULT_LIMIT);
        let text = render_history(&h);
        assert!(text.ends_with('\n'));
        assert_eq!(parse_history(Some(&text)), h);
        let with_bom = format!("\u{feff}{text}");
        assert_eq!(parse_history(Some(&with_bom)), h);
    }

    #[test]
    fn corrupt_and_partial_entries() {
        assert!(parse_history(None).entries.is_empty());
        assert!(parse_history(Some("")).entries.is_empty());
        assert!(parse_history(Some("{broken")).entries.is_empty());
        assert!(
            parse_history(Some(r#"{"v":1,"entries":"bad"}"#))
                .entries
                .is_empty()
        );

        let mixed = r#"{
            "v": 1,
            "entries": [
                {"openedAt": "2026-12-22T01:02:03Z", "url": "https://example.com/ok", "browserId": "chrome/Default", "browserExe": "C:\\chrome.exe", "profile": "Default", "browserLabel": "Chrome · Home", "desktopName": null},
                {"openedAt": "", "url": "https://example.com/no-time", "browserExe": "C:\\chrome.exe"},
                "not an object",
                {"openedAt": "2026-12-22T01:00:00Z", "url": "https://example.com/no-exe"}
            ]
        }"#;
        let parsed = parse_history(Some(mixed));
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].url, "https://example.com/ok");
    }

    #[test]
    fn push_truncates_and_keeps_duplicates() {
        let mut h = HistoryFile::default();
        let e1 = sample(1);
        let mut e2 = sample(1);
        e2.opened_at = "2026-12-22T09:55:00Z".to_string();
        h.push(e1, 2);
        h.push(e2.clone(), 2);
        h.push(sample(3), 2);
        assert_eq!(h.entries.len(), 2);
        assert_eq!(h.entries[0].url, "https://example.com/page-3");
        assert_eq!(h.entries[1], e2);
    }

    #[test]
    fn remove_and_clear() {
        let mut h = HistoryFile::default();
        h.push(sample(1), 10);
        h.push(sample(2), 10);
        assert!(h.remove_matching("2026-12-22T09:50:01Z", "https://example.com/page-1"));
        assert!(!h.remove_matching("2026-12-22T09:50:01Z", "https://example.com/page-1"));
        assert_eq!(h.entries.len(), 1);
        assert!(h.clear());
        assert!(!h.clear());
    }

    #[test]
    fn filter_is_case_insensitive() {
        let mut h = HistoryFile::default();
        let mut second = sample(2);
        second.url = "https://docs.example.org/guide".to_string();
        second.browser_label = "Microsoft Edge · Personal".to_string();
        second.desktop_name = Some("Desktop 3".to_string());
        h.push(sample(1), 10);
        h.push(second, 10);
        assert_eq!(h.filter_indices(""), vec![0, 1]);
        assert_eq!(h.filter_indices("   "), vec![0, 1]);
        assert_eq!(h.filter_indices("GUIDE"), vec![0]);
        assert_eq!(h.filter_indices("work"), vec![1]);
        assert_eq!(h.filter_indices("desktop 3"), vec![0]);
        assert!(h.filter_indices("nonexistent").is_empty());
    }

    #[test]
    fn datetime_rfc3339_and_display() {
        let dt = DateTime {
            year: 2026,
            month: 12,
            day: 22,
            hour: 9,
            minute: 5,
            second: 3,
        };
        let s = dt.format_utc_rfc3339();
        assert_eq!(s, "2026-12-22T09:05:03Z");
        assert_eq!(DateTime::parse_utc_rfc3339(&s), Some(dt));
        assert_eq!(dt.format_list_time((2026, 12, 22)), "09:05");
        assert_eq!(dt.format_list_time((2026, 12, 23)), "12/22 09:05");

        assert!(DateTime::parse_utc_rfc3339("2024-02-29T00:00:00Z").is_some());
        assert_eq!(DateTime::parse_utc_rfc3339("2026-02-29T00:00:00Z"), None);
        assert_eq!(DateTime::parse_utc_rfc3339("2026-13-01T00:00:00Z"), None);
        assert_eq!(DateTime::parse_utc_rfc3339("not a date"), None);
    }

    #[test]
    fn find_browser_by_id_or_exe() {
        let browsers = vec![
            Browser {
                name: "Google Chrome".to_string(),
                key: "Google Chrome".to_string(),
                exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
                known: Some(&KNOWN_BROWSERS[0]),
                profiles: vec![
                    Profile {
                        dir: "Default".to_string(),
                        name: "Home".to_string(),
                        email: None,
                        picture_file: None,
                        avatar_color: None,
                    },
                    Profile {
                        dir: "Profile 1".to_string(),
                        name: "Work".to_string(),
                        email: None,
                        picture_file: None,
                        avatar_color: None,
                    },
                ],
            },
            Browser {
                name: "Mozilla Firefox".to_string(),
                key: "Firefox-123".to_string(),
                exe: r"C:\Program Files\Mozilla Firefox\firefox.exe".to_string(),
                known: None,
                profiles: vec![],
            },
        ];

        // Match by browserId (case-insensitive)
        let mut e = sample(1);
        e.browser_id = "CHROME/profile 1".to_string();
        let found = find_browser_for_entry(&e, &browsers).unwrap();
        assert_eq!(found.0.name, "Google Chrome");
        assert_eq!(found.1.unwrap().dir, "Profile 1");

        // Fallback to exe + profile when browserId is empty
        let mut e2 = sample(2);
        e2.browser_id.clear();
        let found2 = find_browser_for_entry(&e2, &browsers).unwrap();
        assert_eq!(found2.1.unwrap().dir, "Profile 1");

        // Plain browser without profiles
        let e3 = HistoryEntry {
            opened_at: "2026-12-22T09:50:00Z".to_string(),
            url: "https://example.com".to_string(),
            browser_id: "Firefox-123".to_string(),
            browser_exe: r"C:\Program Files\Mozilla Firefox\firefox.exe".to_string(),
            profile: None,
            browser_label: "Mozilla Firefox".to_string(),
            desktop_name: None,
        };
        let found3 = find_browser_for_entry(&e3, &browsers).unwrap();
        assert_eq!(found3.0.name, "Mozilla Firefox");
        assert!(found3.1.is_none());

        // Missing profile returns None (triggers picker fallback)
        let mut gone = sample(3);
        gone.browser_id = "chrome/Profile 9".to_string();
        gone.profile = Some("Profile 9".to_string());
        assert!(find_browser_for_entry(&gone, &browsers).is_none());
    }
}
