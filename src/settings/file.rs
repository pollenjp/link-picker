//! settings.json (`%APPDATA%\link-picker\settings.json`) の読み書き (設計 §5)。
//!
//! 読む人は知っているフィールドだけを `v` によらずに読み、書く人は知らないフィールドと `v` を残す (版の違う
//! link-picker が同じファイルを代わる代わる書いても、互いのフィールドを消さないように)。

use serde_json::{Map, Value};

use crate::history::{DEFAULT_LIMIT, MAX_LIMIT, MIN_LIMIT};
use crate::hotkey::HotkeySetting;
use crate::model::same_id;
use crate::settings::catalog::LangChoice;
use crate::text::Lang;

/// フィールドの名前。
pub const LANG: &str = "lang";
/// フィールドの名前。
pub const REMEMBER_LAST: &str = "rememberLast";
/// フィールドの名前。
pub const OPEN_BUTTON_AT_CURSOR: &str = "openButtonAtCursor";
/// フィールドの名前。
pub const HISTORY: &str = "history";
/// フィールドの名前。
pub const HISTORY_LIMIT: &str = "historyLimit";
/// フィールドの名前。
pub const HISTORY_HOTKEY: &str = "historyHotkey";
/// フィールドの名前。
pub const HIDDEN: &str = "hidden";
/// フィールドの名前。
pub const ORDER: &str = "order";

/// 設定の値 (無いフィールドは既定)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefs {
    /// `lang`。
    pub lang: LangChoice,
    /// `remember-last`。
    pub remember_last: bool,
    /// `open-button-at-cursor` (選ぶ窓を、「開く」がカーソルの下に来るように出すか)。
    pub open_button_at_cursor: bool,
    /// `history` (開いたページの履歴を記録するか)。
    pub history: bool,
    /// `history-limit` (保存件数上限)。
    pub history_limit: usize,
    /// `history-hotkey` (履歴を開くグローバルショートカット)。
    pub history_hotkey: HotkeySetting,
    /// 選ぶ窓に出さない行。
    pub hidden: Vec<String>,
    /// 行の並び (空は今の並び)。
    pub order: Vec<String>,
}

impl Default for Prefs {
    fn default() -> Prefs {
        Prefs {
            lang: LangChoice::Default,
            remember_last: true,
            open_button_at_cursor: true,
            history: true,
            history_limit: DEFAULT_LIMIT,
            history_hotkey: HotkeySetting::default(),
            hidden: Vec::new(),
            order: Vec::new(),
        }
    }
}

impl Prefs {
    /// その行を隠すか。
    pub fn is_hidden(&self, id: &str) -> bool {
        self.hidden.iter().any(|h| same_id(h, id))
    }
}

/// 読んだ settings.json。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parsed {
    /// 値 (受け付けない値は既定)。
    pub prefs: Prefs,
    /// 受け付けなかったフィールドとその値 (JSON の字)。
    pub ignored: Vec<(&'static str, String)>,
    /// JSON の object でなかった。
    pub not_object: bool,
}

/// JSON の object として読む (頭の BOM は飛ばす。PowerShell 5.1 の `Set-Content -Encoding UTF8` が付ける)。
fn object(text: &str) -> Option<Map<String, Value>> {
    serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}'))
        .ok()
        .and_then(|v| v.as_object().cloned())
}

/// settings.json の中身を読む。`None` (ファイルが無い) は全部が既定。
pub fn parse(text: Option<&str>) -> Parsed {
    let mut parsed = Parsed::default();
    let Some(text) = text else {
        return parsed;
    };
    let Some(obj) = object(text) else {
        parsed.not_object = true;
        return parsed;
    };
    let prefs = &mut parsed.prefs;
    if let Some(v) = obj.get(LANG) {
        match v.as_str() {
            Some("en") => prefs.lang = LangChoice::En,
            Some("ja") => prefs.lang = LangChoice::Ja,
            _ => parsed.ignored.push((LANG, v.to_string())),
        }
    }
    if let Some(v) = obj.get(REMEMBER_LAST) {
        match v.as_bool() {
            Some(b) => prefs.remember_last = b,
            None => parsed.ignored.push((REMEMBER_LAST, v.to_string())),
        }
    }
    if let Some(v) = obj.get(OPEN_BUTTON_AT_CURSOR) {
        match v.as_bool() {
            Some(b) => prefs.open_button_at_cursor = b,
            None => parsed.ignored.push((OPEN_BUTTON_AT_CURSOR, v.to_string())),
        }
    }
    if let Some(v) = obj.get(HISTORY) {
        match v.as_bool() {
            Some(b) => prefs.history = b,
            None => parsed.ignored.push((HISTORY, v.to_string())),
        }
    }
    if let Some(v) = obj.get(HISTORY_LIMIT) {
        let valid = v
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| (MIN_LIMIT..=MAX_LIMIT).contains(n));
        match valid {
            Some(n) => prefs.history_limit = n,
            None => parsed.ignored.push((HISTORY_LIMIT, v.to_string())),
        }
    }
    if let Some(v) = obj.get(HISTORY_HOTKEY) {
        match v.as_str().and_then(HotkeySetting::parse_json_value) {
            Some(hk) => prefs.history_hotkey = hk,
            None => parsed.ignored.push((HISTORY_HOTKEY, v.to_string())),
        }
    }
    for (field, list) in [(HIDDEN, &mut prefs.hidden), (ORDER, &mut prefs.order)] {
        if let Some(v) = obj.get(field) {
            match string_list(v) {
                Some(items) => *list = items,
                None => parsed.ignored.push((field, v.to_string())),
            }
        }
    }
    parsed
}

/// 文字列の並び。並びでない・文字列でないものを含むなら None。前後の空白を捨て、空と重なりを飛ばす。
fn string_list(v: &Value) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for item in v.as_array()? {
        let id = item.as_str()?.trim();
        if !id.is_empty() && !out.iter().any(|o| same_id(o, id)) {
            out.push(id.to_string());
        }
    }
    Some(out)
}

/// 書く中身。`old` (今の中身) の知らないフィールドと `v` を残し、知っているフィールドを `prefs` にする
/// (既定の値は書かない)。`old` が object でなければ新しく作る。
pub fn render(old: Option<&str>, prefs: &Prefs) -> String {
    let mut obj: Map<String, Value> = old.and_then(object).unwrap_or_default();
    obj.entry("v").or_insert(Value::from(1));
    match prefs.lang {
        LangChoice::Default => {
            obj.remove(LANG);
        }
        choice => {
            obj.insert(LANG.into(), Value::from(choice.code()));
        }
    }
    if prefs.remember_last {
        obj.remove(REMEMBER_LAST);
    } else {
        obj.insert(REMEMBER_LAST.into(), Value::from(false));
    }
    if prefs.open_button_at_cursor {
        obj.remove(OPEN_BUTTON_AT_CURSOR);
    } else {
        obj.insert(OPEN_BUTTON_AT_CURSOR.into(), Value::from(false));
    }
    if prefs.history {
        obj.remove(HISTORY);
    } else {
        obj.insert(HISTORY.into(), Value::from(false));
    }
    if prefs.history_limit == DEFAULT_LIMIT {
        obj.remove(HISTORY_LIMIT);
    } else {
        obj.insert(
            HISTORY_LIMIT.into(),
            Value::from(prefs.history_limit as u64),
        );
    }
    if prefs.history_hotkey.is_default() {
        obj.remove(HISTORY_HOTKEY);
    } else {
        obj.insert(
            HISTORY_HOTKEY.into(),
            Value::from(prefs.history_hotkey.canonical()),
        );
    }
    for (field, list) in [(HIDDEN, &prefs.hidden), (ORDER, &prefs.order)] {
        if list.is_empty() {
            obj.remove(field);
        } else {
            obj.insert(field.into(), Value::from(list.clone()));
        }
    }
    format!("{:#}\n", Value::Object(obj))
}

/// 言語を決める: `en`・`ja` ならそれ、`default` なら Windows の表示言語 (`ui`)。
pub fn resolve_lang(choice: LangChoice, ui: Lang) -> Lang {
    match choice {
        LangChoice::En => Lang::En,
        LangChoice::Ja => Lang::Ja,
        LangChoice::Default => ui,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_defaults() {
        assert_eq!(parse(None), Parsed::default());
        assert!(parse(None).prefs.remember_last);
    }

    #[test]
    fn broken_file_is_defaults_and_ignored() {
        for text in ["[1]", "", "{", "\"x\""] {
            let p = parse(Some(text));
            assert!(p.not_object, "{text}");
            assert_eq!(p.prefs, Prefs::default());
        }
        let p = parse(Some(
            r#"{"lang":"fr","rememberLast":"no","hidden":"x","order":[1]}"#,
        ));
        assert!(!p.not_object);
        assert_eq!(p.prefs, Prefs::default());
        let fields: Vec<&str> = p.ignored.iter().map(|(f, _)| *f).collect();
        assert_eq!(fields, [LANG, REMEMBER_LAST, HIDDEN, ORDER]);
        assert_eq!(p.ignored[0].1, "\"fr\"");
    }

    #[test]
    fn reads_values_whatever_v_says() {
        let p = parse(Some(
            r#"{"v":7,"lang":"ja","rememberLast":false,"hidden":[" a ","A",""],"order":["b","a"]}"#,
        ));
        assert_eq!(p.prefs.lang, LangChoice::Ja);
        assert!(!p.prefs.remember_last);
        assert_eq!(p.prefs.hidden, ["a"]);
        assert_eq!(p.prefs.order, ["b", "a"]);
        assert!(p.prefs.is_hidden("A"));
        assert!(p.ignored.is_empty());
    }

    #[test]
    fn render_keeps_unknown_fields() {
        let old = r#"{"v":1,"x":{"y":1},"lang":"en","rememberLast":false}"#;
        let prefs = Prefs {
            lang: LangChoice::Ja,
            ..Prefs::default()
        };
        let text = render(Some(old), &prefs);
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["x"]["y"], 1);
        assert_eq!(v["lang"], "ja");
        assert_eq!(v["v"], 1);
        assert!(v.get(REMEMBER_LAST).is_none(), "the default is not written");
        assert!(text.ends_with('\n'));
        assert_eq!(parse(Some(&text)).prefs, prefs);
    }

    #[test]
    fn render_keeps_v_and_replaces_a_broken_file() {
        let text = render(Some(r#"{"v":2}"#), &Prefs::default());
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["v"], 2);
        let prefs = Prefs {
            hidden: vec!["chrome/Profile 1".into()],
            order: vec!["edge/Default".into()],
            remember_last: false,
            lang: LangChoice::Default,
            ..Prefs::default()
        };
        let text = render(Some("[broken"), &prefs);
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v["hidden"][0], "chrome/Profile 1");
        assert_eq!(v["order"][0], "edge/Default");
        assert_eq!(v[REMEMBER_LAST], false);
        assert!(v.get(LANG).is_none());
        assert_eq!(parse(Some(&text)).prefs, prefs);
    }

    #[test]
    fn bom_is_skipped() {
        let p = parse(Some("\u{feff}{\"lang\":\"ja\",\"x\":1}"));
        assert!(!p.not_object);
        assert_eq!(p.prefs.lang, LangChoice::Ja);
        let text = render(Some("\u{feff}{\"x\":1}"), &Prefs::default());
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["x"], 1);
    }

    #[test]
    fn languages() {
        assert_eq!(resolve_lang(LangChoice::En, Lang::Ja), Lang::En);
        assert_eq!(resolve_lang(LangChoice::Ja, Lang::En), Lang::Ja);
        assert_eq!(resolve_lang(LangChoice::Default, Lang::Ja), Lang::Ja);
        assert_eq!(resolve_lang(LangChoice::Default, Lang::En), Lang::En);
    }

    #[test]
    fn open_button_at_cursor_is_on_unless_the_file_says_false() {
        assert!(parse(None).prefs.open_button_at_cursor);
        assert!(parse(Some(r#"{"v":1}"#)).prefs.open_button_at_cursor);
        let off = parse(Some(r#"{"v":1,"openButtonAtCursor":false}"#)).prefs;
        assert!(!off.open_button_at_cursor);

        let text = render(None, &off);
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v[OPEN_BUTTON_AT_CURSOR], false);
        assert_eq!(parse(Some(&text)).prefs, off);
        let text = render(Some(&text), &Prefs::default());
        let v: Value = serde_json::from_str(&text).unwrap();
        assert!(
            v.get(OPEN_BUTTON_AT_CURSOR).is_none(),
            "the default is not written"
        );

        let bad = parse(Some(r#"{"openButtonAtCursor":"no"}"#));
        assert!(bad.prefs.open_button_at_cursor);
        assert_eq!(bad.ignored, [(OPEN_BUTTON_AT_CURSOR, "\"no\"".to_string())]);
    }

    #[test]
    fn history_fields_roundtrip_and_validation() {
        let p = parse(Some(
            r#"{"history":false,"historyLimit":250,"historyHotkey":"win+alt+h"}"#,
        ));
        assert!(!p.prefs.history);
        assert_eq!(p.prefs.history_limit, 250);
        assert_eq!(p.prefs.history_hotkey.canonical(), "Alt+Win+H");
        assert!(p.ignored.is_empty());

        let text = render(None, &p.prefs);
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v[HISTORY], false);
        assert_eq!(v[HISTORY_LIMIT], 250);
        assert_eq!(v[HISTORY_HOTKEY], "Alt+Win+H");
        assert_eq!(parse(Some(&text)).prefs, p.prefs);

        // Defaults are omitted
        let def_text = render(Some(&text), &Prefs::default());
        let def_v: Value = serde_json::from_str(&def_text).unwrap();
        assert!(def_v.get(HISTORY).is_none());
        assert!(def_v.get(HISTORY_LIMIT).is_none());
        assert!(def_v.get(HISTORY_HOTKEY).is_none());

        // Invalid values are ignored
        let bad = parse(Some(
            r#"{"history":"yes","historyLimit":0,"historyHotkey":"H"}"#,
        ));
        assert_eq!(bad.prefs, Prefs::default());
        let fields: Vec<&str> = bad.ignored.iter().map(|(f, _)| *f).collect();
        assert_eq!(fields, [HISTORY, HISTORY_LIMIT, HISTORY_HOTKEY]);
    }
}
