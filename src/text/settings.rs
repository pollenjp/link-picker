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
  link-picker --settings open-history             open the link history window
  link-picker --settings clear-history            remove all saved link history

Settings
  registered        on | off   registered as a browser, with this exe
  default-browser   on | off   Link Picker is the default for http and https (read only: you choose it in
                               the default apps settings)
  lang              en | ja | default   the language of the windows and of this command line (default:
                               the display language of Windows)
  remember-last     on | off   select the last browser and profile in the window
  open-button-at-cursor
                    on | off   show the window with the mouse pointer on its Open button
  history           on | off | default   save opened URLs to history.json (default: on)
  history-limit     1..10000 | default   maximum number of history entries to keep (default: 500)
  history-hotkey    <keys> | off | default   global shortcut to open history (default: Ctrl+Alt+H)
  browser.<row>     on | off   show the row in the window (the rows: link-picker --settings list)
  browser-order     <row>,<row>,… | default   the rows to put first in the window
  start-menu        on | off   Link Picker (this settings window) in the Start menu
  tray              on | off   keep link-picker in the system tray (and start it at sign-in)

In PowerShell, add `| Out-String` to wait for it and see its output (it is a GUI program)."
            .to_string(),
        Lang::Ja => "\
使い方: link-picker --settings <コマンド> …

  link-picker --settings                          設定ウィンドウを開く
  link-picker --settings help                     この使い方を表示する
  link-picker --settings list [--json]            すべての設定の現在の値・既定値・状態を表示する
  link-picker --settings get <名前> [--json]      指定した設定の現在の値を表示する
  link-picker --settings set <名前> <値>          設定を変更する。<名前>=<値> … の形でも指定できる
  link-picker --settings check <名前>=<値> … [--json]
                                                  現在の値と比べる: 終了コード 0 一致・1 不一致・2 失敗
  link-picker --settings forget-last              前回の選択 (前回使ったブラウザとプロファイル) を消去する
  link-picker --settings open-default-apps        既定のアプリの設定で Link Picker のページを開く
  link-picker --settings open-folder              この exe のフォルダを開く
  link-picker --settings open-history             履歴ウィンドウを開く
  link-picker --settings clear-history            履歴をすべて消去する

設定
  registered        on | off   この exe をブラウザとして登録する
  default-browser   on | off   http と https の既定が Link Picker (読み取り専用。既定のアプリの設定で選ぶ)
  lang              en | ja | default   ウィンドウとコマンドの表示言語 (default は Windows の表示言語)
  remember-last     on | off   選択ウィンドウで、前回使ったブラウザとプロファイルを選んでおく
  open-button-at-cursor
                    on | off   選択ウィンドウを、「開く」ボタンの上にマウスカーソルが来るように表示する
  history           on | off | default   開いた URL を history.json に記録する (既定: on)
  history-limit     1..10000 | default   履歴の保存件数上限 (既定: 500)
  history-hotkey    <キー> | off | default   履歴を開くグローバルショートカット (既定: Ctrl+Alt+H)
  browser.<行>      on | off   選択ウィンドウにその行を表示する (行の名前は link-picker --settings list)
  browser-order     <行>,<行>,… | default   選択ウィンドウで先頭に並べる行
  start-menu        on | off   スタートメニューに Link Picker (この設定ウィンドウ) を追加する
  tray              on | off   システムトレイに常駐する (サインイン時に自動起動)

PowerShell で出力を受け取るには `| Out-String` を付ける (GUI のプログラムなので、付けないと終了を待たない)。"
            .to_string(),
    }
}

/// 使い方の誤り。
pub fn usage_error(lang: Lang, usage: &Usage) -> String {
    match (lang, usage) {
        (Lang::En, Usage::UnknownWord(w)) => format!("--settings does not know {w}"),
        (Lang::Ja, Usage::UnknownWord(w)) => {
            format!("--settings に {w} というコマンドはありません")
        }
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
            "{n} は読み取り専用です。既定のブラウザは、既定のアプリの設定で選んでください (link-picker --settings open-default-apps)"
        ),
        (Lang::En, Usage::NoValue(w)) => {
            format!("{w} needs more: a name and a value (name=value for check)")
        }
        (Lang::Ja, Usage::NoValue(w)) => {
            format!("{w} の引数が足りません: 名前と値を指定してください (check では 名前=値)")
        }
        (Lang::En, Usage::Twice(n)) => format!("{n} is named twice"),
        (Lang::Ja, Usage::Twice(n)) => format!("{n} が 2 回指定されています"),
        (Lang::En, Usage::Extra(a)) => format!("{a} is one argument too many"),
        (Lang::Ja, Usage::Extra(a)) => format!("{a} は余分な引数です"),
    }
}

/// 誤りの後ろに添える案内。
pub fn see_help(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "link-picker --settings help: the words and the settings",
        Lang::Ja => "link-picker --settings help: コマンドと設定の一覧",
    }
}

/// `list` の見出し。
pub fn header(lang: Lang) -> [&'static str; 4] {
    match lang {
        Lang::En => ["Setting", "Now", "Default", "How it is"],
        Lang::Ja => ["設定", "現在の値", "既定値", "状態"],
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
            (Name::Registered, true) => "登録されていません".to_string(),
            (Name::Tray, false) => "not registered to start at sign-in".to_string(),
            (Name::Tray, true) => "サインイン時の自動起動は登録されていません".to_string(),
            (_, false) => "no shortcut".to_string(),
            (_, true) => "ショートカットはありません".to_string(),
        },
        State::Ignored(raw) => {
            if ja {
                format!("settings.json の {raw} は無効な値のため、既定値を使っています")
            } else {
                format!(
                    "settings.json has {raw}, which link-picker does not take: the default counts"
                )
            }
        }
        State::Broken => {
            if ja {
                "settings.json が JSON オブジェクトではないため、既定値を使っています (次に設定を変更したときに置き換えます)"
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
                format!("{exe} で登録されています (set registered on でこの exe に変更します)")
            }
            (Name::Tray, false) => {
                format!("Run entry starts {exe}: set tray on registers this exe")
            }
            (Name::Tray, true) => {
                format!("自動起動の対象は {exe} です (set tray on でこの exe に変更します)")
            }
            (_, false) => format!("the shortcut starts {exe}: set start-menu on makes it again"),
            (_, true) => {
                format!("ショートカットは {exe} を起動します (set start-menu on で作り直します)")
            }
        },
        State::Partial => {
            if ja {
                "登録が不完全です (set registered on で登録し直します)".to_string()
            } else {
                "the registration is incomplete: set registered on makes it again".to_string()
            }
        }
        State::Foreign(target) => match (&item.name, ja) {
            (Name::Tray, false) => {
                format!("a Run value that is not link-picker's (left alone): {target}")
            }
            (Name::Tray, true) => {
                format!("link-picker のものではない自動起動の値です (変更しません): {target}")
            }
            (_, true) => {
                format!("link-picker のものではないショートカットです (変更しません): {target}")
            }
            (_, false) => format!("a shortcut that is not link-picker's (left alone): {target}"),
        },
        State::NotDefault { http, https } => {
            let h = http.as_deref().unwrap_or(none_text(lang));
            let s = https.as_deref().unwrap_or(none_text(lang));
            if ja {
                format!(
                    "http は {h}、https は {s} です。既定のアプリの設定で Link Picker を選んでください (open-default-apps)"
                )
            } else {
                format!(
                    "http: {h}, https: {s}: choose Link Picker in the default apps settings (open-default-apps)"
                )
            }
        }
        State::Unreadable(e) => {
            if ja {
                format!("読み取れません: {e}")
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
        Name::Registered | Name::StartMenu | Name::Tray => {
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
            format!("使用中の言語: {}", effective.code())
        } else {
            format!("in effect: {}", effective.code())
        }),
        Name::Browser(_) => parts.push(match (&item.label, ja) {
            (Some(label), _) => label.clone(),
            (None, false) => "(not here now)".to_string(),
            (None, true) => "(現在は見つかりません)".to_string(),
        }),
        Name::RememberLast
        | Name::OpenButtonAtCursor
        | Name::History
        | Name::HistoryLimit
        | Name::HistoryHotkey
        | Name::BrowserOrder => {}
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
        Lang::Ja => format!("{name}: 読み取れません: {detail}"),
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
            Lang::Ja => format!("{name}: 一致: {value}"),
        };
    }
    let state = state(lang, &c.item);
    let mut line = match lang {
        Lang::En => format!("{name}: different: {value} now, wanted {}", c.wanted),
        Lang::Ja => format!("{name}: 不一致: 現在は {value}、指定は {}", c.wanted),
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
            format!("link-picker のものではないショートカットがあります: {t}")
        }
        (Lang::En, Why::ReadOnly) => "it can only be read".to_string(),
        (Lang::Ja, Why::ReadOnly) => "読み取り専用の設定です".to_string(),
        (Lang::En, Why::NotAsAsked) => "it is not as asked after the change".to_string(),
        (Lang::Ja, Why::NotAsAsked) => "変更後も、指定した状態になっていません".to_string(),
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
                ("forget-last", true, Lang::Ja) => {
                    "forget-last: 前回の選択を消去しました".to_string()
                }
                ("forget-last", false, Lang::En) => "forget-last: no saved choice".to_string(),
                ("forget-last", false, Lang::Ja) => {
                    "forget-last: 前回の選択はありません".to_string()
                }
                ("open-default-apps", _, Lang::En) => {
                    "open-default-apps: opened the default apps settings".to_string()
                }
                ("open-default-apps", _, Lang::Ja) => {
                    "open-default-apps: 既定のアプリの設定を開きました".to_string()
                }
                ("open-folder", _, Lang::En) => "open-folder: opened the folder".to_string(),
                ("open-folder", _, Lang::Ja) => "open-folder: フォルダを開きました".to_string(),
                ("open-history", _, Lang::En) => {
                    "open-history: opened the history window".to_string()
                }
                ("open-history", _, Lang::Ja) => {
                    "open-history: 履歴ウィンドウを開きました".to_string()
                }
                ("clear-history", true, Lang::En) => {
                    "clear-history: cleared the link history".to_string()
                }
                ("clear-history", true, Lang::Ja) => {
                    "clear-history: 履歴を消去しました".to_string()
                }
                ("clear-history", false, Lang::En) => {
                    "clear-history: history is already empty".to_string()
                }
                ("clear-history", false, Lang::Ja) => "clear-history: 履歴はありません".to_string(),
                (_, true, Lang::En) => format!("{what}: set to {}", c.to),
                (_, true, Lang::Ja) => format!("{what}: {} にしました", c.to),
                (_, false, Lang::En) => format!("{what}: already {}", c.to),
                (_, false, Lang::Ja) => format!("{what}: すでに {} です", c.to),
            }
        }
    }
}

/// `list` の後ろの行 (控え・履歴・版と exe・settings.json)。
pub fn info_lines(lang: Lang, info: &Info) -> Vec<String> {
    let last = match (&info.last, lang) {
        (Some(l), Lang::En) => format!("Saved choice: {l} ({})", info.state_where),
        (Some(l), Lang::Ja) => format!("前回の選択: {l} ({})", info.state_where),
        (None, Lang::En) => "Saved choice: none".to_string(),
        (None, Lang::Ja) => "前回の選択: なし".to_string(),
    };
    let history = match lang {
        Lang::En => format!(
            "History: {} entries ({})",
            info.history_count, info.history_where
        ),
        Lang::Ja => format!("履歴: {} 件 ({})", info.history_count, info.history_where),
    };
    let version = match lang {
        Lang::En => format!("Version {} · {}", info.version, info.exe),
        Lang::Ja => format!("バージョン {} · {}", info.version, info.exe),
    };
    let file = match lang {
        Lang::En => format!("Settings file: {}", info.settings_where),
        Lang::Ja => format!("設定ファイル: {}", info.settings_where),
    };
    vec![last, history, version, file]
}

/// 設定の窓の決まった字。
#[derive(Debug, PartialEq, Eq)]
pub struct WindowText {
    /// 窓の題。
    pub title: &'static str,
    /// 登録の group の見出し。
    pub group_registration: &'static str,
    /// 既定のアプリの設定を開くボタン。
    pub open_default_apps: &'static str,
    /// 登録するボタン (登録が無いとき)。
    pub register: &'static str,
    /// 登録し直すボタン。
    pub register_again: &'static str,
    /// 登録を外すボタン。
    pub unregister: &'static str,
    /// 言語の group の見出し。
    pub group_language: &'static str,
    /// 言語の選び場所の札。
    pub language_label: &'static str,
    /// 選ぶ窓の group の見出し。
    pub group_picker: &'static str,
    /// `remember-last` のチェックボックス。
    pub remember_last: &'static str,
    /// 控えを消すボタン。
    pub forget_last: &'static str,
    /// `open-button-at-cursor` のチェックボックス。
    pub open_button_at_cursor: &'static str,
    /// ブラウザと profile の group の見出し。
    pub group_rows: &'static str,
    /// 行の注。
    pub rows_note: &'static str,
    /// 上へボタン。
    pub up: &'static str,
    /// 下へボタン。
    pub down: &'static str,
    /// 元の並びに戻すボタン。
    pub reset_order: &'static str,
    /// 履歴とトレイの group の見出し。
    pub group_history: &'static str,
    /// `tray` のチェックボックス。
    pub tray: &'static str,
    /// `history` のチェックボックス。
    pub history: &'static str,
    /// ホットキーの札。
    pub hotkey_label: &'static str,
    /// 適用ボタン。
    pub apply: &'static str,
    /// 無効化ボタン。
    pub disable: &'static str,
    /// 保存件数上限の札。
    pub limit_label: &'static str,
    /// 履歴を開くボタン。
    pub open_history: &'static str,
    /// 履歴を消去ボタン。
    pub clear_history: &'static str,
    /// スタートメニューと置き場所の group の見出し。
    pub group_start: &'static str,
    /// `start-menu` のチェックボックス。
    pub start_menu: &'static str,
    /// フォルダを開くボタン。
    pub open_folder: &'static str,
    /// 閉じるボタン。
    pub close: &'static str,
}

/// 英語の設定の窓。
pub const WINDOW_EN: WindowText = WindowText {
    title: "Link Picker settings",
    group_registration: "Registration",
    open_default_apps: "Open default apps settings",
    register: "Register",
    register_again: "Register again",
    unregister: "Unregister",
    group_language: "Language",
    language_label: "Language of the windows and commands",
    group_picker: "Picker window",
    remember_last: "Select the browser and profile I opened last",
    forget_last: "Forget",
    open_button_at_cursor: "Show it with the mouse pointer on its Open button (click again to open)",
    group_rows: "Browsers and profiles",
    rows_note: "Unchecked rows do not show in the window that picks a browser.",
    up: "Up",
    down: "Down",
    reset_order: "Reset order",
    group_history: "History and system tray",
    tray: "Keep in the system tray (start at sign-in)",
    history: "Save a history of opened links",
    hotkey_label: "Shortcut to open history",
    apply: "Apply",
    disable: "Disable",
    limit_label: "Max entries",
    open_history: "Open history",
    clear_history: "Clear history",
    group_start: "Start menu and location",
    start_menu: "Link Picker (this settings window) in the Start menu",
    open_folder: "Open folder",
    close: "Close",
};

/// 日本語の設定の窓。
pub const WINDOW_JA: WindowText = WindowText {
    title: "Link Picker の設定",
    group_registration: "登録",
    open_default_apps: "既定のアプリの設定を開く",
    register: "登録する",
    register_again: "登録し直す",
    unregister: "登録を解除する",
    group_language: "言語",
    language_label: "ウィンドウとコマンドの表示言語",
    group_picker: "選択ウィンドウ",
    remember_last: "前回使ったブラウザとプロファイルを選んでおく",
    forget_last: "前回の選択を消去",
    open_button_at_cursor: "「開く」ボタンの上にマウスカーソルが来るように表示する (もう一度クリックで開けます)",
    group_rows: "ブラウザとプロファイル",
    rows_note: "チェックを外した行は、選択ウィンドウに表示されません。",
    up: "上へ",
    down: "下へ",
    reset_order: "元の並びに戻す",
    group_history: "履歴とトレイ",
    tray: "システムトレイに常駐する (サインイン時に自動起動)",
    history: "開いた URL の履歴を記録する",
    hotkey_label: "履歴を開くショートカット",
    apply: "適用",
    disable: "無効にする",
    limit_label: "保存件数上限",
    open_history: "履歴を開く",
    clear_history: "履歴を消去",
    group_start: "スタートメニューとファイルの場所",
    start_menu: "スタートメニューに Link Picker (この設定ウィンドウ) を追加する",
    open_folder: "フォルダを開く",
    close: "閉じる",
};

/// 設定の窓の字。
pub fn window(lang: Lang) -> &'static WindowText {
    match lang {
        Lang::En => &WINDOW_EN,
        Lang::Ja => &WINDOW_JA,
    }
}

/// 言語の選び場所の項目 (`en`・`ja`・`default` の順)。`default` には Windows の表示言語を添える。
pub fn language_items(lang: Lang, ui: Lang) -> [String; 3] {
    let ui_name = match ui {
        Lang::En => "English",
        Lang::Ja => "日本語",
    };
    let default = match lang {
        Lang::En => format!("Same as Windows ({ui_name})"),
        Lang::Ja => format!("Windows の表示言語に合わせる ({ui_name})"),
    };
    ["English".to_string(), "日本語".to_string(), default]
}

/// 登録の行 (`registered` のようす)。
pub fn registration_line(lang: Lang, item: &Item) -> String {
    let ja = lang == Lang::Ja;
    let body = match &item.state {
        State::Ok => {
            if ja {
                "この exe で登録済み".to_string()
            } else {
                "registered with this exe".to_string()
            }
        }
        State::OtherExe(exe) => {
            if ja {
                format!("別の exe で登録済み ({exe})")
            } else {
                format!("registered with another exe ({exe})")
            }
        }
        State::Missing => {
            if ja {
                "未登録".to_string()
            } else {
                "not registered".to_string()
            }
        }
        _ => state(lang, item),
    };
    if ja {
        format!("ブラウザとしての登録: {body}")
    } else {
        format!("As a browser: {body}")
    }
}

/// 既定のブラウザの行 (`default-browser` のようすと、Link Picker でないときの案内)。
pub fn default_line(lang: Lang, item: &Item) -> String {
    let ja = lang == Lang::Ja;
    match (&item.state, ja) {
        (State::Ok, false) => "Default browser: Link Picker (http, https)".to_string(),
        (State::Ok, true) => "既定のブラウザ: Link Picker (http・https)".to_string(),
        (State::NotDefault { .. }, false) => {
            "Default browser: not Link Picker. To make it the default, open the default apps settings and choose Link Picker for HTTP and HTTPS.".to_string()
        }
        (State::NotDefault { .. }, true) => {
            "既定のブラウザ: Link Picker ではありません。既定にするには、既定のアプリの設定を開き、http と https に Link Picker を選びます。".to_string()
        }
        (_, false) => format!("Default browser: {}", state(lang, item)),
        (_, true) => format!("既定のブラウザ: {}", state(lang, item)),
    }
}

/// 控えの行。
pub fn saved_line(lang: Lang, last: Option<&str>) -> String {
    match (last, lang) {
        (Some(l), Lang::En) => format!("Saved: {l}"),
        (Some(l), Lang::Ja) => format!("前回: {l}"),
        (None, Lang::En) => "Saved: none".to_string(),
        (None, Lang::Ja) => "前回: なし".to_string(),
    }
}

/// link-picker のものでないショートカットがあるときの、`start-menu` のチェックボックスの字。
pub fn start_menu_foreign(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => format!("A shortcut of that name that is not Link Picker's is there: {target}"),
        Lang::Ja => {
            format!("同じ名前の別のショートカットがあります: {target}")
        }
    }
}

/// link-picker のものでない自動起動の値があるときの、`tray` のチェックボックスの字。
pub fn tray_foreign(lang: Lang, target: &str) -> String {
    match lang {
        Lang::En => format!("Another app's Run entry named LinkPicker is there: {target}"),
        Lang::Ja => {
            format!("LinkPicker という名前で、別のアプリの自動起動が登録されています: {target}")
        }
    }
}

/// 履歴件数の表示。
pub fn history_count_line(lang: Lang, count: usize) -> String {
    match lang {
        Lang::En => format!("Saved: {count}"),
        Lang::Ja => format!("現在の件数: {count} 件"),
    }
}

/// トレイのショートカット登録が衝突しているときの知らせ。
pub fn hotkey_conflict_note(lang: Lang, hotkey: &str) -> String {
    match lang {
        Lang::En => {
            format!("{hotkey} is in use by another app. Choose another shortcut or disable it.")
        }
        Lang::Ja => format!(
            "{hotkey} は他のアプリと競合しています。別のショートカットに変更するか、無効にしてください。"
        ),
    }
}

/// 版と exe の行。
pub fn version_line(lang: Lang, version: &str, exe: &str) -> String {
    match lang {
        Lang::En => format!("Version {version} · {exe}"),
        Lang::Ja => format!("バージョン {version} · {exe}"),
    }
}

/// 設定の窓を開けないとき。
pub fn window_failed(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot open the settings window: {error}"),
        Lang::Ja => format!("設定ウィンドウを開けません: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::catalog::Name;

    fn item(name: Name, state: State) -> Item {
        Item {
            name,
            value: Some("off".into()),
            default: None,
            state,
            where_: String::new(),
            label: None,
            present: None,
        }
    }

    #[test]
    fn usage_names_every_setting() {
        for name in [
            Name::Registered,
            Name::DefaultBrowser,
            Name::Lang,
            Name::RememberLast,
            Name::OpenButtonAtCursor,
            Name::History,
            Name::HistoryLimit,
            Name::HistoryHotkey,
            Name::BrowserOrder,
            Name::StartMenu,
            Name::Tray,
        ] {
            let row = format!("\n  {}", name.text());
            for lang in [Lang::En, Lang::Ja] {
                assert!(usage(lang).contains(&row), "{lang:?}: {}", name.text());
            }
        }
    }

    #[test]
    fn window_lines() {
        let reg = item(
            Name::Registered,
            State::OtherExe(r"D:\x\link-picker.exe".into()),
        );
        assert_eq!(
            registration_line(Lang::En, &reg),
            r"As a browser: registered with another exe (D:\x\link-picker.exe)"
        );
        assert_eq!(
            registration_line(Lang::Ja, &item(Name::Registered, State::Missing)),
            "ブラウザとしての登録: 未登録"
        );
        let not_default = item(
            Name::DefaultBrowser,
            State::NotDefault {
                http: None,
                https: None,
            },
        );
        assert!(default_line(Lang::En, &not_default).contains("choose Link Picker"));
        assert_eq!(
            language_items(Lang::Ja, Lang::En)[2],
            "Windows の表示言語に合わせる (English)"
        );
        assert_eq!(saved_line(Lang::Ja, None), "前回: なし");
        assert_eq!(window(Lang::Ja).title, "Link Picker の設定");
    }
}
