//! 選ぶ窓の字と、リンクを開くときの誤りの文。
//!
//! README の図の script (`docs/images/make_readme_svgs.py`) は、`PICKER_EN`・`PICKER_JA` の字と desktop の名前の形を
//! この file から写して突き合わせる。

use super::Lang;

/// 選ぶ窓の字。
#[derive(Debug, PartialEq, Eq)]
pub struct PickerText {
    /// 窓の題。
    pub title: &'static str,
    /// 左の列 (ブラウザと profile) の見出し。
    pub head_browser: &'static str,
    /// 右の列 (desktop) の見出し。
    pub head_desktop: &'static str,
    /// キーの案内。
    pub hint: &'static str,
    /// 開くボタン。
    pub ok: &'static str,
    /// やめるボタン。
    pub cancel: &'static str,
}

/// 英語の選ぶ窓。
pub const PICKER_EN: PickerText = PickerText {
    title: "Open a link — link-picker",
    head_browser: "Browser and profile",
    head_desktop: "Desktop",
    hint: "↑↓ select   Tab, ←→ other list   digit: that row   Enter open   Esc cancel",
    ok: "Open",
    cancel: "Cancel",
};

/// 日本語の選ぶ窓。
pub const PICKER_JA: PickerText = PickerText {
    title: "リンクを開く — link-picker",
    head_browser: "開くブラウザ",
    head_desktop: "開く desktop",
    hint: "↑↓ 選ぶ　Tab・←→ 列を移る　数字 その番号の行を選ぶ　Enter 開く　Esc やめる",
    ok: "開く",
    cancel: "やめる",
};

/// 選ぶ窓の字。
pub fn texts(lang: Lang) -> &'static PickerText {
    match lang {
        Lang::En => &PICKER_EN,
        Lang::Ja => &PICKER_JA,
    }
}

/// フォーカスのある列の見出しの頭の印。
pub const FOCUS_MARK: &str = "▶ ";

/// desktop の列の先頭の行 (今の desktop)。名前が分からなければ名前を付けない。
pub fn this_desktop(lang: Lang, name: Option<&str>) -> String {
    match (lang, name) {
        (Lang::En, Some(name)) => format!("This desktop ({name})"),
        (Lang::En, None) => "This desktop".to_string(),
        (Lang::Ja, Some(name)) => format!("この desktop ({name})"),
        (Lang::Ja, None) => "この desktop".to_string(),
    }
}

/// 名前の無い desktop の名前。
pub fn desktop_n(lang: Lang, n: usize) -> String {
    match lang {
        Lang::En => format!("Desktop {n}"),
        Lang::Ja => format!("デスクトップ {n}"),
    }
}

/// 開けるブラウザが無いとき。
pub fn no_browsers(lang: Lang) -> &'static str {
    match lang {
        Lang::En => {
            "No browser to open the link in (no browser is registered under StartMenuInternet)"
        }
        Lang::Ja => {
            "開けるブラウザが見つかりません (StartMenuInternet に載ったブラウザがありません)"
        }
    }
}

/// 選ぶ窓を作れないとき。
pub fn window_failed(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot make the window: {error}"),
        Lang::Ja => format!("選ぶ窓を作れません: {error}"),
    }
}

/// 仮想デスクトップの API が無いとき。
pub fn no_desktop_api(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "The virtual desktop API is not available: cannot switch to another desktop",
        Lang::Ja => "仮想デスクトップの API を使えないので、ほかの desktop へ移れません",
    }
}

/// 選ぶ窓をほかの desktop へ動かせないとき。
pub fn cannot_move_window(lang: Lang, desktop: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot move the window to {desktop}: {error}"),
        Lang::Ja => format!("選ぶ窓を{desktop}へ動かせません: {error}"),
    }
}

/// ほかの desktop へ移れなかったとき。
pub fn could_not_switch(lang: Lang, desktop: &str) -> String {
    match lang {
        Lang::En => format!("Could not switch to {desktop}"),
        Lang::Ja => format!("{desktop}へ移れませんでした"),
    }
}

/// ブラウザを起こせないとき。
pub fn cannot_start(lang: Lang, browser: &str, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot start {browser}: {error}"),
        Lang::Ja => format!("{browser} を起こせません: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_names() {
        assert_eq!(desktop_n(Lang::Ja, 2), "デスクトップ 2");
        assert_eq!(desktop_n(Lang::En, 2), "Desktop 2");
        assert_eq!(
            this_desktop(Lang::En, Some("Desktop 2")),
            "This desktop (Desktop 2)"
        );
        assert_eq!(
            this_desktop(Lang::Ja, Some("デスクトップ 2")),
            "この desktop (デスクトップ 2)"
        );
        assert_eq!(this_desktop(Lang::Ja, None), "この desktop");
        assert_eq!(this_desktop(Lang::En, None), "This desktop");
    }

    #[test]
    fn picker_texts_ja_are_the_old_ones() {
        let t = texts(Lang::Ja);
        assert_eq!(t.title, "リンクを開く — link-picker");
        assert_eq!(t.head_browser, "開くブラウザ");
        assert_eq!(t.head_desktop, "開く desktop");
        assert_eq!(
            t.hint,
            "↑↓ 選ぶ　Tab・←→ 列を移る　数字 その番号の行を選ぶ　Enter 開く　Esc やめる"
        );
        assert_eq!((t.ok, t.cancel), ("開く", "やめる"));
    }

    #[test]
    fn picker_texts_en() {
        let t = texts(Lang::En);
        assert_eq!(t.title, "Open a link — link-picker");
        assert_eq!(t.head_browser, "Browser and profile");
        assert_eq!(t.head_desktop, "Desktop");
        assert_eq!((t.ok, t.cancel), ("Open", "Cancel"));
    }
}
