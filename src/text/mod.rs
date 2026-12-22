//! 利用者に見せる字 (英語と日本語)。
//!
//! 字はここに集め、言語 (`Lang`) を渡して引く。設定の名前・値・JSON の符号は言語によらない。

pub mod cli;
pub mod history;
pub mod picker;
pub mod settings;

/// 字の言語。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// 英語。
    En,
    /// 日本語。
    Ja,
}

/// Windows の LANGID の主言語の日本語 (`LANG_JAPANESE`)。
const LANG_JAPANESE: u16 = 0x11;

impl Lang {
    /// 設定に書く符号 (`en`・`ja`)。
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ja => "ja",
        }
    }

    /// Windows の表示言語 (`GetUserDefaultUILanguage` の LANGID) から決める。主言語が日本語なら日本語、ほかは英語。
    pub fn from_ui_langid(langid: u16) -> Lang {
        if langid & 0x3ff == LANG_JAPANESE {
            Lang::Ja
        } else {
            Lang::En
        }
    }
}

/// 端末での字の幅。東アジアの幅の広い字 (かな・漢字・全角の記号) を 2、ほかを 1 と数える。
pub fn display_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

fn char_width(c: char) -> usize {
    let u = c as u32;
    let wide = matches!(
        u,
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x20000..=0x3FFFD
    );
    if wide { 2 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_langid_japanese_is_ja() {
        assert_eq!(Lang::from_ui_langid(0x0411), Lang::Ja);
        assert_eq!(Lang::from_ui_langid(0x0011), Lang::Ja);
        assert_eq!(Lang::from_ui_langid(0x0409), Lang::En);
        assert_eq!(Lang::from_ui_langid(0x0809), Lang::En);
        assert_eq!(Lang::from_ui_langid(0x0804), Lang::En);
    }

    #[test]
    fn codes() {
        assert_eq!(Lang::En.code(), "en");
        assert_eq!(Lang::Ja.code(), "ja");
    }

    #[test]
    fn wide_chars_count_twice() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("設定"), 4);
        assert_eq!(display_width("a · b"), 5);
        assert_eq!(display_width("ＡＢ"), 4);
    }
}
