//! 選ぶ窓の UI 表示で使う Windows 非依存の補助ロジック (URL 分割・アバター頭文字・コントラスト・スクロール計算)。

use crate::browser::Browser;
use crate::desktop::Desktop;
use crate::model::DesktopRow;
use crate::profile::Profile;
use crate::text::Lang;
use crate::text::picker::this_desktop;

/// URL を色分け表示用に `scheme`・`host`・`rest` へ分割したスライス。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UrlParts<'a> {
    /// スキーム部分 (`https://` 等)。無ければ空。
    pub scheme: &'a str,
    /// ホスト (authority) 部分 (`example.com`・`localhost:8080` 等)。
    pub host: &'a str,
    /// パス・クエリ・フラグメント部分 (`/path?q=1#top` 等)。無ければ空。
    pub rest: &'a str,
}

/// URL を `scheme://` / `host` / `rest` に分ける。連結すると常に元の文字列に戻る。
pub fn split_url(url: &str) -> UrlParts<'_> {
    let Some(scheme_end) = url.find("://") else {
        return UrlParts {
            scheme: "",
            host: url,
            rest: "",
        };
    };
    let after_scheme = scheme_end + 3;
    let scheme = &url[..after_scheme];
    let tail = &url[after_scheme..];
    let host_end = tail.find(['/', '?', '#']).unwrap_or(tail.len());
    UrlParts {
        scheme,
        host: &tail[..host_end],
        rest: &tail[host_end..],
    }
}

/// アバターの中央に描く頭文字を 1 文字取り出す。
///
/// 空白を除いた先頭から英数字・文字を優先して選び、大文字化する。空なら `"?"`。
pub fn avatar_initial(name: &str) -> String {
    let trimmed = name.trim();
    let ch = trimmed
        .chars()
        .find(|c| c.is_alphanumeric())
        .or_else(|| trimmed.chars().next());
    match ch {
        Some(c) => c.to_uppercase().collect(),
        None => "?".to_string(),
    }
}

/// `0x00RRGGBB` の sRGB 色が明るいかどうか (暗い文字を載せるべきなら true)。
pub fn is_light_rgb(rgb: u32) -> bool {
    fn linearize(channel: u8) -> f32 {
        let c = f32::from(channel) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let r = linearize(((rgb >> 16) & 0xFF) as u8);
    let g = linearize(((rgb >> 8) & 0xFF) as u8);
    let b = linearize((rgb & 0xFF) as u8);
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    luminance > 0.40
}

/// `avatar_color` が未設定のときに使う落ち着いた既定カラー。名前から決定的に選ぶ。
pub fn default_avatar_color(seed: &str) -> u32 {
    const PALETTE: &[u32] = &[
        0x25_63EB, // blue
        0x0D_9488, // teal
        0x7C_3AED, // violet
        0x02_84C7, // sky
        0x4F_46E5, // indigo
        0x05_9669, // emerald
        0xB4_5309, // amber-dark
        0x47_5569, // slate
    ];
    let hash = seed.bytes().fold(2166136261u32, |acc, b| {
        acc.wrapping_mul(16777619) ^ u32::from(b)
    });
    PALETTE[(hash as usize) % PALETTE.len()]
}

/// ブラウザ行カードの 2 段テキスト `(1 段目: 主題, 2 段目: 補助)`。
pub fn browser_row_texts(browser: &Browser, profile: Option<&Profile>) -> (String, Option<String>) {
    let Some(profile) = profile else {
        return (browser.name.clone(), None);
    };
    let subtitle = match &profile.email {
        Some(email) => format!("{email} · {}", browser.name),
        None => browser.name.clone(),
    };
    (profile.name.clone(), Some(subtitle))
}

/// デスクトップ行カードの主テキスト。
pub fn desktop_row_title(row: &DesktopRow, desktops: &[Desktop], lang: Lang) -> String {
    match row.desktop {
        Some(i) => desktops[i].label(lang),
        None => this_desktop(lang, None),
    }
}

/// デスクトップ行カードの数字バッジ (`1`〜`9`)。
pub fn desktop_row_key_badge(row: &DesktopRow, desktops: &[Desktop]) -> Option<String> {
    let n = desktops[row.desktop?].number;
    (1..=9).contains(&n).then(|| n.to_string())
}

/// 現在のデスクトップ行に添える小ピルの文言。
pub fn current_desktop_badge(lang: Lang) -> &'static str {
    match lang {
        Lang::Ja => "いま",
        Lang::En => "Now",
    }
}

/// リスト全体の高さ (`count` 行・行高 `item_h`・行間 `gap`)。
pub fn list_content_height(count: usize, item_h: f32, gap: f32) -> f32 {
    if count == 0 {
        return 0.0;
    }
    count as f32 * item_h + (count - 1) as f32 * gap
}

/// スクロール位置を `[0, max_scroll]` に丸める。
pub fn clamp_scroll(scroll: f32, content_h: f32, viewport_h: f32) -> f32 {
    let max_scroll = (content_h - viewport_h).max(0.0);
    scroll.clamp(0.0, max_scroll)
}

/// `index` 番目の行がビューポート内に収まるようにスクロール位置を調整する。
pub fn ensure_row_visible(
    scroll: f32,
    index: usize,
    item_h: f32,
    gap: f32,
    viewport_h: f32,
    count: usize,
) -> f32 {
    let content_h = list_content_height(count, item_h, gap);
    if count == 0 || index >= count {
        return clamp_scroll(scroll, content_h, viewport_h);
    }
    let row_top = index as f32 * (item_h + gap);
    let row_bottom = row_top + item_h;
    let mut next = scroll;
    if row_top < next {
        next = row_top;
    } else if row_bottom > next + viewport_h {
        next = row_bottom - viewport_h;
    }
    clamp_scroll(next, content_h, viewport_h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::KNOWN_BROWSERS;
    use crate::desktop::Guid;

    #[test]
    fn splits_url_into_scheme_host_rest() {
        let p = split_url("https://github.com/example/project/pull/42?w=1#top");
        assert_eq!(p.scheme, "https://");
        assert_eq!(p.host, "github.com");
        assert_eq!(p.rest, "/example/project/pull/42?w=1#top");

        let p2 = split_url("http://localhost:8080");
        assert_eq!(p2.scheme, "http://");
        assert_eq!(p2.host, "localhost:8080");
        assert_eq!(p2.rest, "");

        let p3 = split_url("https://example.com?q=test");
        assert_eq!(p3.scheme, "https://");
        assert_eq!(p3.host, "example.com");
        assert_eq!(p3.rest, "?q=test");

        let p4 = split_url("example.com/no-scheme");
        assert_eq!(p4.scheme, "");
        assert_eq!(p4.host, "example.com/no-scheme");
        assert_eq!(p4.rest, "");
    }

    #[test]
    fn extracts_avatar_initials() {
        assert_eq!(avatar_initial("Work"), "W");
        assert_eq!(avatar_initial("work"), "W");
        assert_eq!(avatar_initial("仕事"), "仕");
        assert_eq!(avatar_initial("  個人  "), "個");
        assert_eq!(avatar_initial("[Test]"), "T");
        assert_eq!(avatar_initial("   "), "?");
    }

    #[test]
    fn evaluates_contrast_for_rgb() {
        assert!(is_light_rgb(0xFF_FFFF));
        assert!(is_light_rgb(0xFD_E047)); // bright yellow
        assert!(is_light_rgb(0xE8_F1FF)); // light blue tint
        assert!(!is_light_rgb(0x00_0000));
        assert!(!is_light_rgb(0x1E_2128)); // dark slate
        assert!(!is_light_rgb(0x25_63EB)); // royal blue
        assert!(!is_light_rgb(0x5B_21B6)); // deep violet
    }

    #[test]
    fn formats_browser_row_two_lines() {
        let chrome = Browser {
            name: "Google Chrome".to_string(),
            key: "Google Chrome".to_string(),
            exe: r"C:\chrome.exe".to_string(),
            known: Some(&KNOWN_BROWSERS[0]),
            profiles: vec![
                Profile {
                    dir: "Default".to_string(),
                    name: "Work".to_string(),
                    email: Some("alex@example.com".to_string()),
                    picture_file: None,
                    avatar_color: None,
                },
                Profile {
                    dir: "Profile 1".to_string(),
                    name: "Test".to_string(),
                    email: None,
                    picture_file: None,
                    avatar_color: None,
                },
            ],
        };
        assert_eq!(
            browser_row_texts(&chrome, Some(&chrome.profiles[0])),
            (
                "Work".to_string(),
                Some("alex@example.com · Google Chrome".to_string())
            )
        );
        assert_eq!(
            browser_row_texts(&chrome, Some(&chrome.profiles[1])),
            ("Test".to_string(), Some("Google Chrome".to_string()))
        );
        assert_eq!(
            browser_row_texts(&chrome, None),
            ("Google Chrome".to_string(), None)
        );
    }

    #[test]
    fn formats_desktop_row_titles_and_badges() {
        let desktops = vec![
            Desktop {
                id: Guid(1),
                number: 1,
                name: None,
            },
            Desktop {
                id: Guid(2),
                number: 2,
                name: Some("Dev".to_string()),
            },
            Desktop {
                id: Guid(10),
                number: 10,
                name: None,
            },
        ];
        let row_cur = DesktopRow {
            label: String::new(),
            desktop: Some(1),
            is_current: true,
        };
        let row_unknown = DesktopRow {
            label: String::new(),
            desktop: None,
            is_current: true,
        };
        let row_ten = DesktopRow {
            label: String::new(),
            desktop: Some(2),
            is_current: false,
        };
        assert_eq!(desktop_row_title(&row_cur, &desktops, Lang::Ja), "Dev");
        assert_eq!(
            desktop_row_title(&row_unknown, &desktops, Lang::Ja),
            "この desktop"
        );
        assert_eq!(
            desktop_row_title(&row_unknown, &desktops, Lang::En),
            "This desktop"
        );
        assert_eq!(
            desktop_row_key_badge(&row_cur, &desktops).as_deref(),
            Some("2")
        );
        assert_eq!(desktop_row_key_badge(&row_unknown, &desktops), None);
        assert_eq!(desktop_row_key_badge(&row_ten, &desktops), None);
        assert_eq!(current_desktop_badge(Lang::Ja), "いま");
        assert_eq!(current_desktop_badge(Lang::En), "Now");
    }

    #[test]
    fn scroll_visibility_tracks_selection() {
        // 10 items, item_h=52, gap=5, stride=57, content_h=565, viewport=223 (4 items)
        let vh = list_content_height(4, 52.0, 5.0);
        assert_eq!(vh, 223.0);
        assert_eq!(ensure_row_visible(0.0, 0, 52.0, 5.0, vh, 10), 0.0);
        assert_eq!(ensure_row_visible(0.0, 3, 52.0, 5.0, vh, 10), 0.0);
        assert_eq!(ensure_row_visible(0.0, 4, 52.0, 5.0, vh, 10), 57.0);
        assert_eq!(ensure_row_visible(57.0, 0, 52.0, 5.0, vh, 10), 0.0);
        assert_eq!(
            ensure_row_visible(0.0, 9, 52.0, 5.0, vh, 10),
            list_content_height(10, 52.0, 5.0) - vh
        );
    }
}
