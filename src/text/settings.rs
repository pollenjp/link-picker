//! `link-picker --settings` の字 (設計 §6)。

use super::Lang;
use crate::settings::catalog::{Name, Usage};
use crate::settings::engine::{Change, Checked, Done, Info, Item, State, Why};

/// `--settings` の使い方。
pub fn usage(lang: Lang) -> String {
    match lang {
        Lang::En => "\
Usage: link-picker --settings <word> …

  link-picker --settings                          the settings window
  link-picker --settings help                     this text
  link-picker --settings list [--json]            every setting: its value now, its default, how it is
  link-picker --settings get <name> [--json]      the value of one setting now
  link-picker --settings set <name> <value>       make it so; also <name>=<value> …
  link-picker --settings check <name>=<value> … [--json]
                                                  compare: exit 0 the same, 1 different, 2 failed
  link-picker --settings forget-last              forget the saved choice (the last browser and profile)
  link-picker --settings open-default-apps        open Link Picker's page in the default apps settings
  link-picker --settings open-folder              open the folder of this exe

Settings
  registered        on | off   registered as a browser, with this exe
  default-browser   on | off   Link Picker is the default for http and https (read only: you choose it in
                               the default apps settings)
  lang              en | ja | default   the language of the windows and of this command line (default:
                               the display language of Windows)
  remember-last     on | off   select the last browser and profile in the window
  browser.<row>     on | off   show the row in the window (the rows: link-picker --settings list)
  browser-order     <row>,<row>,… | default   the rows to put first in the window
  start-menu        on | off   Link Picker (this settings window) in the Start menu

In PowerShell, add `| Out-String` to wait for it and see its output (it is a GUI program)."
            .to_string(),
        Lang::Ja => "\
使い方: link-picker --settings <語> …

  link-picker --settings                          設定の窓
  link-picker --settings help                     この文
  link-picker --settings list [--json]            すべての設定: 今の値・既定・今のようす
  link-picker --settings get <名前> [--json]      1 つの設定の今の値
  link-picker --settings set <名前> <値>          そうする。<名前>=<値> … も
  link-picker --settings check <名前>=<値> … [--json]
                                                  比べる: 終了コード 0 同じ・1 違う・2 失敗
  link-picker --settings forget-last              控え (前に開いたブラウザと profile) を消す
  link-picker --settings open-default-apps        既定のアプリの設定で Link Picker のページを開く
  link-picker --settings open-folder              この exe のフォルダを開く

設定
  registered        on | off   この exe でブラウザとして登録してある
  default-browser   on | off   http と https の既定が Link Picker (読むだけ。既定のアプリの設定で選ぶ)
  lang              en | ja | default   窓とこのコマンドの言葉 (default は Windows の表示言語)
  remember-last     on | off   選ぶ窓で、前に開いたブラウザと profile を選んでおく
  browser.<行>      on | off   選ぶ窓にその行を出す (行の名前は link-picker --settings list)
  browser-order     <行>,<行>,… | default   選ぶ窓で前に並べる行
  start-menu        on | off   スタートメニューに Link Picker (この設定の窓) を置く

PowerShell で出力を受けるときは `| Out-String` を付ける (GUI の exe なので、そのままだと待たない)。"
            .to_string(),
    }
}

/// 使い方の誤り。
pub fn usage_error(lang: Lang, usage: &Usage) -> String {
    match (lang, usage) {
        (Lang::En, Usage::UnknownWord(w)) => format!("--settings does not know {w}"),
        (Lang::Ja, Usage::UnknownWord(w)) => format!("--settings は {w} を知りません"),
        (Lang::En, Usage::UnknownName(n)) => {
            format!("There is no setting {n} (link-picker --settings list)")
        }
        (Lang::Ja, Usage::UnknownName(n)) => {
            format!("{n} という設定はありません (link-picker --settings list)")
        }
        (Lang::En, Usage::BadValue { name, value }) => format!("{name} does not take {value}"),
        (Lang::Ja, Usage::BadValue { name, value }) => {
            format!("{name} は {value} を受け付けません")
        }
        (Lang::En, Usage::ReadOnly(n)) => format!(
            "{n} can only be read: choose the default browser in the default apps settings (link-picker --settings open-default-apps)"
        ),
        (Lang::Ja, Usage::ReadOnly(n)) => format!(
            "{n} は読むだけです。既定のブラウザは、既定のアプリの設定で選んでください (link-picker --settings open-default-apps)"
        ),
        (Lang::En, Usage::NoValue(w)) => {
            format!("{w} needs more: a name and a value (name=value for check)")
        }
        (Lang::Ja, Usage::NoValue(w)) => {
            format!("{w} の後ろが足りません: 名前と値 (check は 名前=値)")
        }
        (Lang::En, Usage::Twice(n)) => format!("{n} is named twice"),
        (Lang::Ja, Usage::Twice(n)) => format!("{n} を 2 回書いています"),
        (Lang::En, Usage::Extra(a)) => format!("{a} is one argument too many"),
        (Lang::Ja, Usage::Extra(a)) => format!("{a} は余分な引数です"),
    }
}

/// 誤りの後ろに添える案内。
pub fn see_help(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "link-picker --settings help: the words and the settings",
        Lang::Ja => "link-picker --settings help: 語と設定の一覧",
    }
}

/// `list` の見出し。
pub fn header(lang: Lang) -> [&'static str; 4] {
    match lang {
        Lang::En => ["Setting", "Now", "Default", "How it is"],
        Lang::Ja => ["設定", "今", "既定", "今のようす"],
    }
}

fn none_text(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "(none)",
        Lang::Ja => "(なし)",
    }
}

/// 設定のようすの文 (言うことが無ければ空)。
pub fn state(lang: Lang, item: &Item) -> String {
    let ja = lang == Lang::Ja;
    match &item.state {
        State::Ok => String::new(),
        State::Missing => match (&item.name, ja) {
            (Name::Registered, false) => "not registered".to_string(),
            (Name::Registered, true) => "登録していません".to_string(),
            (_, false) => "no shortcut".to_string(),
            (_, true) => "ショートカットはありません".to_string(),
        },
        State::Ignored(raw) => {
            if ja {
                format!("settings.json の {raw} は受け付けない値で、既定が効いています")
            } else {
                format!(
                    "settings.json has {raw}, which link-picker does not take: the default counts"
                )
            }
        }
        State::Broken => {
            if ja {
                "settings.json が JSON の object でないので、既定が効いています (次に変えるときに置き換えます)"
                    .to_string()
            } else {
                "settings.json is not a JSON object: the defaults count, and the next change replaces it"
                    .to_string()
            }
        }
        State::OtherExe(exe) => match (&item.name, ja) {
            (Name::Registered, false) => {
                format!("registered with {exe}: set registered on registers this exe")
            }
            (Name::Registered, true) => {
                format!("{exe} で登録してあります (set registered on でこの exe で登録し直します)")
            }
            (_, false) => format!("the shortcut starts {exe}: set start-menu on makes it again"),
            (_, true) => {
                format!("ショートカットは {exe} を起こします (set start-menu on で作り直します)")
            }
        },
        State::Partial => {
            if ja {
                "登録が欠けています (set registered on で登録し直します)".to_string()
            } else {
                "the registration is incomplete: set registered on makes it again".to_string()
            }
        }
        State::Foreign(target) => {
            if ja {
                format!("link-picker のものでないショートカットです (変えません): {target}")
            } else {
                format!("a shortcut that is not link-picker's (left alone): {target}")
            }
        }
        State::NotDefault { http, https } => {
            let h = http.as_deref().unwrap_or(none_text(lang));
            let s = https.as_deref().unwrap_or(none_text(lang));
            if ja {
                format!(
                    "http は {h}・https は {s}。既定のアプリの設定で Link Picker を選びます (open-default-apps)"
                )
            } else {
                format!(
                    "http: {h}, https: {s}: choose Link Picker in the default apps settings (open-default-apps)"
                )
            }
        }
        State::Unreadable(e) => {
            if ja {
                format!("読めません: {e}")
            } else {
                format!("cannot be read: {e}")
            }
        }
    }
}

/// `list` の最後の欄 (置き場所・行の名前・効いている言語と、ようす)。
pub fn how(lang: Lang, item: &Item, effective: Lang) -> String {
    let ja = lang == Lang::Ja;
    let mut parts: Vec<String> = Vec::new();
    match &item.name {
        Name::Registered | Name::StartMenu => {
            if !item.where_.is_empty() {
                parts.push(item.where_.clone());
            }
        }
        Name::DefaultBrowser => {
            if item.state == State::Ok {
                parts.push("Link Picker (http, https)".to_string());
            }
        }
        Name::Lang => parts.push(if ja {
            format!("効いている言語: {}", effective.code())
        } else {
            format!("in effect: {}", effective.code())
        }),
        Name::Browser(_) => parts.push(match (&item.label, ja) {
            (Some(label), _) => label.clone(),
            (None, false) => "(not here now)".to_string(),
            (None, true) => "(今は無い行)".to_string(),
        }),
        Name::RememberLast | Name::BrowserOrder => {}
    }
    let state = state(lang, item);
    if !state.is_empty() {
        parts.push(state);
    }
    parts.join(" · ")
}

/// 読めなかったときの行 (`get` と `check`)。
pub fn unreadable(lang: Lang, item: &Item) -> String {
    let name = item.name.text();
    let detail = match &item.state {
        State::Unreadable(e) => e.clone(),
        _ => state(lang, item),
    };
    match lang {
        Lang::En => format!("{name}: cannot be read: {detail}"),
        Lang::Ja => format!("{name}: 読めません: {detail}"),
    }
}

/// `check` の行。
pub fn checked(lang: Lang, c: &Checked) -> String {
    let name = c.item.name.text();
    let Some(value) = &c.item.value else {
        return unreadable(lang, &c.item);
    };
    if c.same {
        return match lang {
            Lang::En => format!("{name}: same: {value}"),
            Lang::Ja => format!("{name}: 同じ: {value}"),
        };
    }
    let state = state(lang, &c.item);
    let mut line = match lang {
        Lang::En => format!("{name}: different: {value} now, wanted {}", c.wanted),
        Lang::Ja => format!("{name}: 違う: 今は {value}、欲しいのは {}", c.wanted),
    };
    if !state.is_empty() {
        line.push_str(match lang {
            Lang::En => ": ",
            Lang::Ja => "。",
        });
        line.push_str(&state);
    }
    line
}

fn why(lang: Lang, why: &Why) -> String {
    match (lang, why) {
        (_, Why::Error(e)) => e.clone(),
        (Lang::En, Why::Foreign(t)) => {
            format!("a shortcut that is not link-picker's is there: {t}")
        }
        (Lang::Ja, Why::Foreign(t)) => {
            format!("link-picker のものでないショートカットがあります: {t}")
        }
        (Lang::En, Why::ReadOnly) => "it can only be read".to_string(),
        (Lang::Ja, Why::ReadOnly) => "読むだけの設定です".to_string(),
        (Lang::En, Why::NotAsAsked) => "it is not as asked after the change".to_string(),
        (Lang::Ja, Why::NotAsAsked) => "変えた後も、頼んだとおりになっていません".to_string(),
    }
}

/// `set` と操作の語の行。
pub fn change(lang: Lang, c: &Change) -> String {
    let what = c.what.as_str();
    match (&c.done, lang) {
        (Done::Failed(w), Lang::En) => format!("{what}: not done: {}", why(lang, w)),
        (Done::Failed(w), Lang::Ja) => format!("{what}: できませんでした: {}", why(lang, w)),
        (done, _) => {
            let changed = *done == Done::Changed;
            match (what, changed, lang) {
                ("forget-last", true, Lang::En) => {
                    "forget-last: forgot the saved choice".to_string()
                }
                ("forget-last", true, Lang::Ja) => "forget-last: 控えを消しました".to_string(),
                ("forget-last", false, Lang::En) => "forget-last: no saved choice".to_string(),
                ("forget-last", false, Lang::Ja) => "forget-last: 控えはありません".to_string(),
                ("open-default-apps", _, Lang::En) => {
                    "open-default-apps: opened the default apps settings".to_string()
                }
                ("open-default-apps", _, Lang::Ja) => {
                    "open-default-apps: 既定のアプリの設定を開きました".to_string()
                }
                ("open-folder", _, Lang::En) => "open-folder: opened the folder".to_string(),
                ("open-folder", _, Lang::Ja) => "open-folder: フォルダを開きました".to_string(),
                (_, true, Lang::En) => format!("{what}: set to {}", c.to),
                (_, true, Lang::Ja) => format!("{what}: {} にしました", c.to),
                (_, false, Lang::En) => format!("{what}: already {}", c.to),
                (_, false, Lang::Ja) => format!("{what}: 前から {} です", c.to),
            }
        }
    }
}

/// `list` の後ろの行 (控え・版と exe・settings.json)。
pub fn info_lines(lang: Lang, info: &Info) -> Vec<String> {
    let last = match (&info.last, lang) {
        (Some(l), Lang::En) => format!("Saved choice: {l} ({})", info.state_where),
        (Some(l), Lang::Ja) => format!("控え: {l} ({})", info.state_where),
        (None, Lang::En) => "Saved choice: none".to_string(),
        (None, Lang::Ja) => "控え: なし".to_string(),
    };
    let version = match lang {
        Lang::En => format!("Version {} · {}", info.version, info.exe),
        Lang::Ja => format!("版 {} · {}", info.version, info.exe),
    };
    let file = match lang {
        Lang::En => format!("Settings file: {}", info.settings_where),
        Lang::Ja => format!("設定のファイル: {}", info.settings_where),
    };
    vec![last, version, file]
}
