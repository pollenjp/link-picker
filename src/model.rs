//! 選ぶ窓に並べる行と、数字キー・初めの選択。

use crate::browser::{Browser, same_path};
use crate::desktop::{Desktop, Guid};
use crate::state::Choice;
use crate::text::Lang;
use crate::text::picker::this_desktop;

/// ブラウザの列の 1 行 (ブラウザと profile の組)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserRow {
    /// 見せる文。頭に数字キー (1〜9) が付く。
    pub label: String,
    /// `browsers` の何番目か。
    pub browser: usize,
    /// そのブラウザの `profiles` の何番目か (profile の分からないブラウザは None)。
    pub profile: Option<usize>,
}

/// ブラウザの列の行を作る。ブラウザごとに profile を 1 行ずつ並べ、profile の無いブラウザは 1 行。
pub fn browser_rows(browsers: &[Browser]) -> Vec<BrowserRow> {
    let mut rows: Vec<(String, usize, Option<usize>)> = Vec::new();
    for (bi, browser) in browsers.iter().enumerate() {
        if browser.profiles.is_empty() {
            rows.push((browser.name.clone(), bi, None));
            continue;
        }
        for (pi, profile) in browser.profiles.iter().enumerate() {
            let mut text = format!("{} · {}", browser.name, profile.name);
            if let Some(email) = &profile.email {
                text.push_str("  ");
                text.push_str(email);
            }
            rows.push((text, bi, Some(pi)));
        }
    }
    rows.into_iter()
        .enumerate()
        .map(|(i, (text, browser, profile))| BrowserRow {
            label: if i < 9 {
                format!("{}  {text}", i + 1)
            } else {
                format!("    {text}")
            },
            browser,
            profile,
        })
        .collect()
}

/// ブラウザの列で数字キー (1〜9) が選ぶ行。
pub fn row_for_digit(len: usize, digit: u32) -> Option<usize> {
    let index = usize::try_from(digit).ok()?.checked_sub(1)?;
    (digit <= 9 && index < len).then_some(index)
}

/// 初めに選んでおく行。控えと exe・profile が合う行、無ければ同じブラウザの最初の行、無ければ 0。
pub fn initial_row(rows: &[BrowserRow], browsers: &[Browser], last: Option<&Choice>) -> usize {
    let Some(last) = last else {
        return 0;
    };
    let same_browser = |row: &BrowserRow| same_path(&browsers[row.browser].exe, &last.browser_exe);
    let profile_dir = |row: &BrowserRow| {
        row.profile
            .map(|pi| browsers[row.browser].profiles[pi].dir.as_str())
    };
    rows.iter()
        .position(|row| same_browser(row) && profile_dir(row) == last.profile.as_deref())
        .or_else(|| rows.iter().position(same_browser))
        .unwrap_or(0)
}

/// 選んだ行を控えの形にする。
pub fn choice_for(row: &BrowserRow, browsers: &[Browser]) -> Choice {
    let browser = &browsers[row.browser];
    Choice {
        browser_exe: browser.exe.clone(),
        profile: row.profile.map(|pi| browser.profiles[pi].dir.clone()),
    }
}

/// desktop の列の 1 行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopRow {
    /// 見せる文。頭に desktop の番号 (数字キー) が付く。
    pub label: String,
    /// `desktops` の何番目か (desktop の分からない「この desktop」は None)。
    pub desktop: Option<usize>,
    /// 今の desktop の行か。
    pub is_current: bool,
}

/// desktop の列の行を作る。「この desktop」を先頭に、ほかを Task View の順に並べる。
pub fn desktop_rows(desktops: &[Desktop], current: Option<Guid>, lang: Lang) -> Vec<DesktopRow> {
    let current_index = current.and_then(|id| desktops.iter().position(|d| d.id == id));
    let mut rows = vec![match current_index {
        Some(i) => DesktopRow {
            label: format!(
                "{}  {}",
                desktops[i].number,
                this_desktop(lang, Some(&desktops[i].label(lang)))
            ),
            desktop: Some(i),
            is_current: true,
        },
        None => DesktopRow {
            label: this_desktop(lang, None),
            desktop: None,
            is_current: true,
        },
    }];
    rows.extend(
        desktops
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != current_index)
            .map(|(i, d)| DesktopRow {
                label: format!("{}  {}", d.number, d.label(lang)),
                desktop: Some(i),
                is_current: false,
            }),
    );
    rows
}

/// desktop の列で数字キーが選ぶ行 (数字は desktop の番号)。
pub fn desktop_row_for_digit(
    rows: &[DesktopRow],
    desktops: &[Desktop],
    digit: u32,
) -> Option<usize> {
    rows.iter().position(|row| {
        row.desktop
            .is_some_and(|i| u32::try_from(desktops[i].number) == Ok(digit))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::KNOWN_BROWSERS;
    use crate::profile::Profile;

    fn profile(dir: &str, name: &str, email: Option<&str>) -> Profile {
        Profile {
            dir: dir.to_string(),
            name: name.to_string(),
            email: email.map(str::to_string),
        }
    }

    fn browsers() -> Vec<Browser> {
        vec![
            Browser {
                name: "Google Chrome".to_string(),
                exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
                known: Some(&KNOWN_BROWSERS[0]),
                profiles: vec![
                    profile("Default", "Home", None),
                    profile("Profile 1", "Work", Some("a@example.com")),
                ],
            },
            Browser {
                name: "Mozilla Firefox".to_string(),
                exe: r"C:\Program Files\Mozilla Firefox\firefox.exe".to_string(),
                known: None,
                profiles: vec![],
            },
        ]
    }

    fn desktops() -> Vec<Desktop> {
        (1..=3)
            .map(|n| Desktop {
                id: Guid(n as u128),
                number: n,
                name: None,
            })
            .collect()
    }

    #[test]
    fn row_label_with_email() {
        let rows = browser_rows(&browsers());
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "1  Google Chrome · Home",
                "2  Google Chrome · Work  a@example.com",
                "3  Mozilla Firefox",
            ]
        );
        assert_eq!(rows[1].browser, 0);
        assert_eq!(rows[1].profile, Some(1));
        assert_eq!(rows[2].profile, None);
    }

    #[test]
    fn rows_number_first_nine() {
        let mut b = browsers();
        b[0].profiles = (0..10)
            .map(|i| profile(&format!("Profile {i}"), &format!("P{i}"), None))
            .collect();
        let rows = browser_rows(&b);
        assert!(rows[0].label.starts_with("1  "));
        assert!(rows[8].label.starts_with("9  "));
        assert!(rows[9].label.starts_with(' '));
        assert_eq!(row_for_digit(rows.len(), 1), Some(0));
        assert_eq!(row_for_digit(rows.len(), 9), Some(8));
        assert_eq!(row_for_digit(rows.len(), 0), None);
        assert_eq!(row_for_digit(2, 3), None);
    }

    #[test]
    fn initial_row_uses_last_choice() {
        let b = browsers();
        let rows = browser_rows(&b);
        let work = Choice {
            browser_exe: r"c:\program files\google\chrome\application\CHROME.EXE".to_string(),
            profile: Some("Profile 1".to_string()),
        };
        assert_eq!(initial_row(&rows, &b, Some(&work)), 1);
        let firefox = Choice {
            browser_exe: r"C:\Program Files\Mozilla Firefox\firefox.exe".to_string(),
            profile: None,
        };
        assert_eq!(initial_row(&rows, &b, Some(&firefox)), 2);
        let gone_profile = Choice {
            browser_exe: b[0].exe.clone(),
            profile: Some("Profile 7".to_string()),
        };
        assert_eq!(initial_row(&rows, &b, Some(&gone_profile)), 0);
        let gone_browser = Choice {
            browser_exe: r"C:\x.exe".to_string(),
            profile: None,
        };
        assert_eq!(initial_row(&rows, &b, Some(&gone_browser)), 0);
        assert_eq!(initial_row(&rows, &b, None), 0);
        assert_eq!(choice_for(&rows[1], &b), work_with_exe(&b));
    }

    fn work_with_exe(b: &[Browser]) -> Choice {
        Choice {
            browser_exe: b[0].exe.clone(),
            profile: Some("Profile 1".to_string()),
        }
    }

    #[test]
    fn desktop_rows_current_first() {
        let ds = desktops();
        let rows = desktop_rows(&ds, Some(Guid(2)), Lang::Ja);
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "2  この desktop (デスクトップ 2)",
                "1  デスクトップ 1",
                "3  デスクトップ 3"
            ]
        );
        assert!(rows[0].is_current);
        assert_eq!(rows[0].desktop, Some(1));
        assert_eq!(rows[1].desktop, Some(0));
    }

    #[test]
    fn desktop_rows_current_first_en() {
        let ds = desktops();
        let rows = desktop_rows(&ds, Some(Guid(2)), Lang::En);
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "2  This desktop (Desktop 2)",
                "1  Desktop 1",
                "3  Desktop 3"
            ]
        );
        assert_eq!(desktop_rows(&[], None, Lang::En)[0].label, "This desktop");
    }

    #[test]
    fn desktop_digit_maps_to_number() {
        let ds = desktops();
        let rows = desktop_rows(&ds, Some(Guid(2)), Lang::Ja);
        assert_eq!(desktop_row_for_digit(&rows, &ds, 1), Some(1));
        assert_eq!(desktop_row_for_digit(&rows, &ds, 2), Some(0));
        assert_eq!(desktop_row_for_digit(&rows, &ds, 3), Some(2));
        assert_eq!(desktop_row_for_digit(&rows, &ds, 4), None);
    }

    #[test]
    fn no_desktops_gives_single_row() {
        let rows = desktop_rows(&[], None, Lang::Ja);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label, "この desktop");
        assert_eq!(rows[0].desktop, None);
        assert!(rows[0].is_current);
    }

    #[test]
    fn unknown_current_lists_all_desktops() {
        let ds = desktops();
        let rows = desktop_rows(&ds, Some(Guid(99)), Lang::Ja);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].desktop, None);
        assert_eq!(rows[1].label, "1  デスクトップ 1");
    }
}
