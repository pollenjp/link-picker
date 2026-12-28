//! 設定の一覧: 名前・値の読み・値の字 (設計 §4)。

use crate::history::{DEFAULT_LIMIT, MAX_LIMIT, MIN_LIMIT};
use crate::hotkey::HotkeySetting;
use crate::model::same_id;

/// `browser.<行>` の名前の頭。
pub const BROWSER_PREFIX: &str = "browser.";

/// 設定の名前。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Name {
    /// `lang`。
    Lang,
    /// `remember-last`。
    RememberLast,
    /// `open-button-at-cursor`。
    OpenButtonAtCursor,
    /// `history`。
    History,
    /// `history-limit`。
    HistoryLimit,
    /// `history-hotkey`。
    HistoryHotkey,
    /// `browser.<行>` (行の名前)。
    Browser(String),
    /// `browser-order`。
    BrowserOrder,
    /// `registered`。
    Registered,
    /// `default-browser` (読むだけ)。
    DefaultBrowser,
    /// `start-menu`。
    StartMenu,
    /// `tray`。
    Tray,
}

impl Name {
    /// 名前を読む。
    pub fn parse(text: &str) -> Result<Name, Usage> {
        let text = text.trim();
        Ok(match text {
            "lang" => Name::Lang,
            "remember-last" => Name::RememberLast,
            "open-button-at-cursor" => Name::OpenButtonAtCursor,
            "history" => Name::History,
            "history-limit" => Name::HistoryLimit,
            "history-hotkey" => Name::HistoryHotkey,
            "browser-order" => Name::BrowserOrder,
            "registered" => Name::Registered,
            "default-browser" => Name::DefaultBrowser,
            "start-menu" => Name::StartMenu,
            "tray" => Name::Tray,
            other => match other.strip_prefix(BROWSER_PREFIX).map(str::trim) {
                Some(id) if !id.is_empty() => Name::Browser(id.to_string()),
                _ => return Err(Usage::UnknownName(other.to_string())),
            },
        })
    }

    /// 名前の字。
    pub fn text(&self) -> String {
        match self {
            Name::Lang => "lang".to_string(),
            Name::RememberLast => "remember-last".to_string(),
            Name::OpenButtonAtCursor => "open-button-at-cursor".to_string(),
            Name::History => "history".to_string(),
            Name::HistoryLimit => "history-limit".to_string(),
            Name::HistoryHotkey => "history-hotkey".to_string(),
            Name::Browser(id) => format!("{BROWSER_PREFIX}{id}"),
            Name::BrowserOrder => "browser-order".to_string(),
            Name::Registered => "registered".to_string(),
            Name::DefaultBrowser => "default-browser".to_string(),
            Name::StartMenu => "start-menu".to_string(),
            Name::Tray => "tray".to_string(),
        }
    }

    /// settings.json に置く設定か。
    pub fn is_file(&self) -> bool {
        matches!(
            self,
            Name::Lang
                | Name::RememberLast
                | Name::OpenButtonAtCursor
                | Name::History
                | Name::HistoryLimit
                | Name::HistoryHotkey
                | Name::Browser(_)
                | Name::BrowserOrder
        )
    }

    /// 同じ設定か (`browser.<行>` の行の名前は大文字小文字を区別しない)。
    pub fn same(&self, other: &Name) -> bool {
        match (self, other) {
            (Name::Browser(a), Name::Browser(b)) => same_id(a, b),
            _ => self == other,
        }
    }
}

/// `lang` の値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangChoice {
    /// 英語。
    En,
    /// 日本語。
    Ja,
    /// Windows の表示言語に合わせる。
    Default,
}

impl LangChoice {
    /// 値の字。
    pub fn code(self) -> &'static str {
        match self {
            LangChoice::En => "en",
            LangChoice::Ja => "ja",
            LangChoice::Default => "default",
        }
    }
}

/// 欲しい値。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Want {
    /// `lang`。
    Lang(LangChoice),
    /// `on` か `off` (`remember-last`・`open-button-at-cursor`・`history`・`browser.<行>`・`registered`・`default-browser`・
    /// `start-menu`・`tray`)。
    On(bool),
    /// `history-limit` (`1..=10000`)。
    Limit(usize),
    /// `history-hotkey`。
    Hotkey(HotkeySetting),
    /// `browser-order` (空は `default`)。
    Order(Vec<String>),
}

/// コマンドの誤り。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Usage {
    /// 知らない語。
    UnknownWord(String),
    /// 知らない設定の名前。
    UnknownName(String),
    /// 受け付けない値。
    BadValue {
        /// 設定の名前。
        name: String,
        /// 値。
        value: String,
    },
    /// 読むだけの設定を `set` に渡した。
    ReadOnly(String),
    /// 後ろが足りない。
    NoValue(String),
    /// 同じ設定を 2 度書いた。
    Twice(String),
    /// 余分な引数。
    Extra(String),
}

/// 値を読む。`check` にも使うので、読むだけの `default-browser` も `on`・`off` を読む (`set` は [`settable`] で断る)。
pub fn want(name: &Name, value: &str) -> Result<Want, Usage> {
    let bad = || Usage::BadValue {
        name: name.text(),
        value: value.to_string(),
    };
    let v = value.trim();
    match name {
        Name::Lang => match v {
            "en" => Ok(Want::Lang(LangChoice::En)),
            "ja" => Ok(Want::Lang(LangChoice::Ja)),
            "default" => Ok(Want::Lang(LangChoice::Default)),
            _ => Err(bad()),
        },
        Name::RememberLast | Name::OpenButtonAtCursor | Name::History | Name::Browser(_) => match v
        {
            "on" | "default" => Ok(Want::On(true)),
            "off" => Ok(Want::On(false)),
            _ => Err(bad()),
        },
        Name::HistoryLimit => {
            if v == "default" {
                return Ok(Want::Limit(DEFAULT_LIMIT));
            }
            let n = v.parse::<usize>().map_err(|_| bad())?;
            if (MIN_LIMIT..=MAX_LIMIT).contains(&n) {
                Ok(Want::Limit(n))
            } else {
                Err(bad())
            }
        }
        Name::HistoryHotkey => HotkeySetting::parse(v).map(Want::Hotkey).ok_or_else(bad),
        Name::BrowserOrder => {
            if v == "default" {
                return Ok(Want::Order(Vec::new()));
            }
            let list = parse_order(v);
            if list.is_empty() {
                Err(bad())
            } else {
                Ok(Want::Order(list))
            }
        }
        Name::Registered | Name::DefaultBrowser | Name::StartMenu | Name::Tray => match v {
            "on" => Ok(Want::On(true)),
            "off" => Ok(Want::On(false)),
            _ => Err(bad()),
        },
    }
}

/// `set` に渡せる設定か (読むだけの `default-browser` は断る)。
pub fn settable(name: &Name) -> Result<(), Usage> {
    match name {
        Name::DefaultBrowser => Err(Usage::ReadOnly(name.text())),
        _ => Ok(()),
    }
}

/// `browser-order` の値を読む: `,` で割り、前後の空白を捨て、空を飛ばし、同じ行は前のものだけを残す。
pub fn parse_order(value: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in value.split(',') {
        let id = part.trim();
        if !id.is_empty() && !out.iter().any(|o| same_id(o, id)) {
            out.push(id.to_string());
        }
    }
    out
}

/// 行の並びの字 (空は `default`)。
pub fn order_text(order: &[String]) -> String {
    if order.is_empty() {
        "default".to_string()
    } else {
        order.join(",")
    }
}

/// 欲しい値の字。
pub fn want_text(want: &Want) -> String {
    match want {
        Want::Lang(choice) => choice.code().to_string(),
        Want::On(true) => "on".to_string(),
        Want::On(false) => "off".to_string(),
        Want::Limit(n) => n.to_string(),
        Want::Hotkey(hk) => hk.canonical(),
        Want::Order(order) => order_text(order),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(Name::parse("lang"), Ok(Name::Lang));
        assert_eq!(
            Name::parse("browser.chrome/Profile 1"),
            Ok(Name::Browser("chrome/Profile 1".into()))
        );
        assert_eq!(
            Name::parse("browser."),
            Err(Usage::UnknownName("browser.".into()))
        );
        assert_eq!(
            Name::parse("browser.  "),
            Err(Usage::UnknownName("browser.".into()))
        );
        assert_eq!(Name::parse("nope"), Err(Usage::UnknownName("nope".into())));
        for name in [
            Name::Lang,
            Name::RememberLast,
            Name::OpenButtonAtCursor,
            Name::History,
            Name::HistoryLimit,
            Name::HistoryHotkey,
            Name::Browser("edge/Default".into()),
            Name::BrowserOrder,
            Name::Registered,
            Name::DefaultBrowser,
            Name::StartMenu,
            Name::Tray,
        ] {
            assert_eq!(Name::parse(&name.text()), Ok(name.clone()));
        }
        assert!(Name::Browser("A/b".into()).same(&Name::Browser("a/B".into())));
        assert!(Name::Lang.is_file() && Name::History.is_file() && !Name::Tray.is_file());
    }

    #[test]
    fn values() {
        assert_eq!(want(&Name::Lang, "ja"), Ok(Want::Lang(LangChoice::Ja)));
        assert_eq!(
            want(&Name::Lang, "fr"),
            Err(Usage::BadValue {
                name: "lang".into(),
                value: "fr".into()
            })
        );
        assert_eq!(want(&Name::RememberLast, "default"), Ok(Want::On(true)));
        assert_eq!(
            want(&Name::OpenButtonAtCursor, "default"),
            Ok(Want::On(true))
        );
        assert_eq!(want(&Name::OpenButtonAtCursor, "off"), Ok(Want::On(false)));
        assert!(matches!(
            want(&Name::OpenButtonAtCursor, "yes"),
            Err(Usage::BadValue { .. })
        ));
        assert_eq!(want(&Name::Browser("x".into()), "off"), Ok(Want::On(false)));
        assert_eq!(
            want(&Name::BrowserOrder, " a , b ,A "),
            Ok(Want::Order(vec!["a".into(), "b".into()]))
        );
        assert_eq!(
            want(&Name::BrowserOrder, "default"),
            Ok(Want::Order(vec![]))
        );
        assert!(matches!(
            want(&Name::BrowserOrder, ","),
            Err(Usage::BadValue { .. })
        ));
        assert!(matches!(
            want(&Name::Registered, "default"),
            Err(Usage::BadValue { .. })
        ));
        assert_eq!(want(&Name::DefaultBrowser, "on"), Ok(Want::On(true)));
        assert_eq!(
            settable(&Name::DefaultBrowser),
            Err(Usage::ReadOnly("default-browser".into()))
        );
        assert_eq!(settable(&Name::StartMenu), Ok(()));
        assert_eq!(settable(&Name::Tray), Ok(()));
        assert_eq!(want(&Name::History, "default"), Ok(Want::On(true)));
        assert_eq!(want(&Name::History, "off"), Ok(Want::On(false)));
        assert_eq!(
            want(&Name::HistoryLimit, "default"),
            Ok(Want::Limit(DEFAULT_LIMIT))
        );
        assert_eq!(want(&Name::HistoryLimit, "100"), Ok(Want::Limit(100)));
        assert!(matches!(
            want(&Name::HistoryLimit, "0"),
            Err(Usage::BadValue { .. })
        ));
        assert!(matches!(
            want(&Name::HistoryLimit, "10001"),
            Err(Usage::BadValue { .. })
        ));
        assert_eq!(
            want(&Name::HistoryHotkey, "off"),
            Ok(Want::Hotkey(HotkeySetting::Off))
        );
        assert_eq!(
            want(&Name::HistoryHotkey, "default"),
            Ok(Want::Hotkey(HotkeySetting::default()))
        );
        assert_eq!(
            want_text(&want(&Name::HistoryHotkey, "win+alt+h").unwrap()),
            "Alt+Win+H"
        );
        assert!(matches!(
            want(&Name::HistoryHotkey, "H"),
            Err(Usage::BadValue { .. })
        ));
        assert_eq!(want(&Name::Tray, "on"), Ok(Want::On(true)));
        assert!(matches!(
            want(&Name::Tray, "default"),
            Err(Usage::BadValue { .. })
        ));
    }

    #[test]
    fn value_texts() {
        assert_eq!(want_text(&Want::Lang(LangChoice::Default)), "default");
        assert_eq!(want_text(&Want::On(false)), "off");
        assert_eq!(want_text(&Want::Order(vec![])), "default");
        assert_eq!(
            want_text(&Want::Order(vec!["a".into(), "b c".into()])),
            "a,b c"
        );
    }
}
