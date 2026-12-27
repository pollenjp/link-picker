//! 設定の決めごと (設計 §4・§6): 今の値を読む・欲しい値と比べる・そうする。
//!
//! OS (レジストリ・ショートカット・既定のブラウザ・ファイル) は [`System`] の向こうに置き、何をするか・断るかを
//! ここで決める。Linux の `cargo test` では偽の `System` で確かめる。

use crate::browser::{Browser, same_path};
use crate::hotkey::DEFAULT_HOTKEY;
use crate::model::{RowRef, ordered_rows, same_id};
use crate::register::{PROG_ID, RegState, TrayRegState, registration_state};
use crate::settings::catalog::{LangChoice, Name, Want, order_text, parse_order, want_text};
use crate::settings::file::{
    self, HIDDEN, HISTORY, HISTORY_HOTKEY, HISTORY_LIMIT, LANG, OPEN_BUTTON_AT_CURSOR, ORDER,
    Parsed, REMEMBER_LAST,
};
use crate::state::Choice;
use crate::text::Lang;

/// 既定のブラウザの置き場所 (見せるだけ)。
pub const DEFAULTS_WHERE: &str =
    r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations";

/// 設定の外の物 (OS) を読み書きする口。
pub trait System {
    /// settings.json の置き場所。
    fn settings_where(&self) -> String;
    /// settings.json の中身。無ければ `Ok(None)`。
    fn read_settings(&self) -> Result<Option<String>, String>;
    /// settings.json を書く (一時ファイルに書いてから名前を替える)。
    fn write_settings(&self, text: &str) -> Result<(), String>;
    /// settings.json の書き手の mutex を持って `f` を走らせる (取れなければ持たずに走らせる)。
    fn with_settings_lock(&self, f: &mut dyn FnMut());
    /// 動いている exe のパス。
    fn exe(&self) -> String;
    /// 登録の置き場所 (見せるだけ)。
    fn reg_where(&self) -> String;
    /// 登録の値を読む (HKCU からのキー・値の名前)。無ければ None。
    fn read_reg(&self, key: &str, name: &str) -> Option<String>;
    /// `exe` で登録する。
    fn register(&self, exe: &str) -> Result<(), String>;
    /// 登録を消す。
    fn unregister(&self) -> Result<(), String>;
    /// `scheme` (`http`・`https`) の今の既定の ProgID。無ければ None。
    fn default_progid(&self, scheme: &str) -> Result<Option<String>, String>;
    /// スタートメニューのショートカットのようす。
    fn shortcut(&self) -> Result<ShortcutNow, String>;
    /// `exe` を `--settings` で起こすショートカットを置く。
    fn place_shortcut(&self, exe: &str) -> Result<(), String>;
    /// ショートカットを消す。
    fn remove_shortcut(&self) -> Result<(), String>;
    /// 今のブラウザ (行を作る)。
    fn browsers(&self) -> Vec<Browser>;
    /// 控え (前に選んだもの)。
    fn last_choice(&self) -> Option<Choice>;
    /// 控えの置き場所。
    fn state_where(&self) -> String;
    /// 控えを消す。消したら true、無ければ false。
    fn forget_last(&self) -> Result<bool, String>;
    /// 既定のアプリの設定で Link Picker のページを開く。
    fn open_default_apps(&self) -> Result<(), String>;
    /// exe のフォルダを開く。
    fn open_folder(&self) -> Result<(), String>;
    /// トレイ常駐 (`HKCU\...\Run` の `LinkPicker`) のようす。
    fn tray_run(&self) -> Result<TrayRunNow, String>;
    /// トレイ常駐を有効にする (`Run` に登録し、動いていなければ起こす)。
    fn set_tray_on(&self, exe: &str) -> Result<(), String>;
    /// トレイ常駐を無効にする (`Run` から消し、動いていれば止める)。
    fn set_tray_off(&self) -> Result<(), String>;
    /// 動いているトレイ常駐に設定の再読み込みを知らせる。
    fn notify_tray_reload(&self);
    /// 履歴の保存件数。
    fn history_count(&self) -> usize;
    /// 履歴ファイルの置き場所。
    fn history_where(&self) -> String;
    /// 履歴ウィンドウを開く。
    fn open_history(&self) -> Result<(), String>;
    /// 履歴を全消去する。消したら true、もともと空なら false。
    fn clear_history(&self) -> Result<bool, String>;
    /// Windows の表示言語。
    fn ui_lang(&self) -> Lang;
}

/// トレイ常駐 (`HKCU\...\Run`) のようすと置き場所。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayRunNow {
    /// ようす。
    pub state: TrayRegState,
    /// 置き場所 (見せるだけ)。
    pub where_: String,
}

/// スタートメニューのショートカットのようす。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutState {
    /// 無い。
    Missing,
    /// link-picker のもの (`link-picker.exe` を `--settings` で起こす)。起こす exe。
    Ours {
        /// 起こす exe。
        exe: String,
    },
    /// link-picker のものでない (対象と引数)。
    Foreign(String),
}

/// ショートカットのようすと置き場所。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutNow {
    /// ようす。
    pub state: ShortcutState,
    /// 置き場所。
    pub path: String,
}

/// 決めごとに渡すもの。
pub struct Ctx<'a> {
    /// OS の口。
    pub sys: &'a dyn System,
    /// link-picker の版。
    pub version: &'a str,
}

/// 設定の今のようす。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// 言うことは無い。
    Ok,
    /// 無い (登録・ショートカット)。
    Missing,
    /// settings.json の受け付けない値 (JSON の字)。既定が効いている。
    Ignored(String),
    /// settings.json が JSON の object でない。既定が効いている。
    Broken,
    /// ほかの exe を指している (その exe)。
    OtherExe(String),
    /// 登録の一部だけがある。
    Partial,
    /// link-picker のものでないショートカット (対象と引数)。
    Foreign(String),
    /// 既定のブラウザが Link Picker でない (http と https の今の ProgID)。
    NotDefault {
        /// http の既定。
        http: Option<String>,
        /// https の既定。
        https: Option<String>,
    },
    /// 読めない (わけ)。
    Unreadable(String),
}

/// 設定 1 つの今の値。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// 名前。
    pub name: Name,
    /// 今の値 (読めなければ None)。
    pub value: Option<String>,
    /// 既定 (無いものは None)。
    pub default: Option<&'static str>,
    /// ようす。
    pub state: State,
    /// 置き場所。
    pub where_: String,
    /// `browser.<行>`: 行の見せる名前 (ブラウザ · profile)。
    pub label: Option<String>,
    /// `browser.<行>`: 今その行があるか。
    pub present: Option<bool>,
}

/// ブラウザと profile の行 1 つ (選ぶ窓の並び)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowItem {
    /// 行の名前。
    pub id: String,
    /// 見せる名前 (ブラウザ · profile)。
    pub label: String,
    /// サインインしたアカウントのメール。
    pub email: Option<String>,
    /// 選ぶ窓に出すか。
    pub shown: bool,
}

/// 比べた結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// 今の値。
    pub item: Item,
    /// 欲しい値。
    pub wanted: String,
    /// 同じか。
    pub same: bool,
}

/// できなかったわけ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// OS や読み書きの誤り。
    Error(String),
    /// link-picker のものでないショートカット (対象と引数)。
    Foreign(String),
    /// 読むだけの設定。
    ReadOnly,
    /// した後に読み直すと、頼んだとおりになっていない。
    NotAsAsked,
}

/// したこと。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// 変えた (操作の語ではした)。
    Changed,
    /// 前からそうだった。
    Already,
    /// できなかった。
    Failed(Why),
}

/// 1 つの変更・操作の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// 設定の名前か操作の語。
    pub what: String,
    /// 欲しかった値 (操作の語では空)。
    pub to: String,
    /// したこと。
    pub done: Done,
}

/// `list` の後ろに出す情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// 控えのブラウザと profile の見せる名前 (無ければ None)。
    pub last: Option<String>,
    /// 控えの置き場所。
    pub state_where: String,
    /// 履歴の保存件数。
    pub history_count: usize,
    /// 履歴の置き場所。
    pub history_where: String,
    /// 版。
    pub version: String,
    /// 動いている exe。
    pub exe: String,
    /// settings.json の置き場所。
    pub settings_where: String,
}

/// settings.json を読む。
fn read_file(ctx: &Ctx<'_>) -> Result<Parsed, String> {
    ctx.sys
        .read_settings()
        .map(|text| file::parse(text.as_deref()))
}

/// 今の言語 (settings.json の `lang`、`default` なら Windows の表示言語)。
pub fn lang_now(ctx: &Ctx<'_>) -> Lang {
    let choice = read_file(ctx)
        .map(|p| p.prefs.lang)
        .unwrap_or(LangChoice::Default);
    file::resolve_lang(choice, ctx.sys.ui_lang())
}

/// file の設定の settings.json のフィールド。
fn field_of(name: &Name) -> Option<&'static str> {
    match name {
        Name::Lang => Some(LANG),
        Name::RememberLast => Some(REMEMBER_LAST),
        Name::OpenButtonAtCursor => Some(OPEN_BUTTON_AT_CURSOR),
        Name::History => Some(HISTORY),
        Name::HistoryLimit => Some(HISTORY_LIMIT),
        Name::HistoryHotkey => Some(HISTORY_HOTKEY),
        Name::Browser(_) => Some(HIDDEN),
        Name::BrowserOrder => Some(ORDER),
        _ => None,
    }
}

fn on_off(on: bool) -> String {
    if on { "on" } else { "off" }.to_string()
}

/// 行の見せる名前とメール。
fn label_of(browsers: &[Browser], row: &RowRef) -> (String, Option<String>) {
    let browser = &browsers[row.browser];
    match row.profile {
        Some(pi) => {
            let profile = &browser.profiles[pi];
            (
                format!("{} · {}", browser.name, profile.name),
                profile.email.clone(),
            )
        }
        None => (browser.name.clone(), None),
    }
}

/// 選ぶ窓の並びの行 (同じ名前の行は 1 つにする)。
fn unique_rows(browsers: &[Browser], order: &[String]) -> Vec<RowRef> {
    let mut out: Vec<RowRef> = Vec::new();
    for row in ordered_rows(browsers, order) {
        if !out.iter().any(|r| same_id(&r.id, &row.id)) {
            out.push(row);
        }
    }
    out
}

/// file の設定の今の値。
fn file_item(
    ctx: &Ctx<'_>,
    name: &Name,
    parsed: &Result<Parsed, String>,
    browsers: &[Browser],
) -> Item {
    let where_ = ctx.sys.settings_where();
    let default = match name {
        Name::Lang | Name::BrowserOrder => Some("default"),
        Name::HistoryLimit => Some("500"),
        Name::HistoryHotkey => Some(DEFAULT_HOTKEY),
        _ => Some("on"),
    };
    let mut item = Item {
        name: name.clone(),
        value: None,
        default,
        state: State::Ok,
        where_,
        label: None,
        present: None,
    };
    if let Name::Browser(id) = name {
        let order = parsed
            .as_ref()
            .map(|p| p.prefs.order.clone())
            .unwrap_or_default();
        let row = unique_rows(browsers, &order)
            .into_iter()
            .find(|r| same_id(&r.id, id));
        item.present = Some(row.is_some());
        item.label = row.map(|r| label_of(browsers, &r).0);
    }
    let parsed = match parsed {
        Ok(p) => p,
        Err(e) => {
            item.state = State::Unreadable(e.clone());
            return item;
        }
    };
    let prefs = &parsed.prefs;
    item.value = Some(match name {
        Name::Lang => prefs.lang.code().to_string(),
        Name::RememberLast => on_off(prefs.remember_last),
        Name::OpenButtonAtCursor => on_off(prefs.open_button_at_cursor),
        Name::History => on_off(prefs.history),
        Name::HistoryLimit => prefs.history_limit.to_string(),
        Name::HistoryHotkey => prefs.history_hotkey.canonical(),
        Name::Browser(id) => on_off(!prefs.is_hidden(id)),
        Name::BrowserOrder => order_text(&prefs.order),
        _ => unreachable!("not a file setting"),
    });
    if parsed.not_object {
        item.state = State::Broken;
    } else if let Some((_, raw)) = parsed
        .ignored
        .iter()
        .find(|(f, _)| Some(*f) == field_of(name))
    {
        item.state = State::Ignored(raw.clone());
    }
    item
}

fn registered_item(ctx: &Ctx<'_>) -> Item {
    let exe = ctx.sys.exe();
    let (value, state) = match registration_state(&exe, |k, n| ctx.sys.read_reg(k, n)) {
        Ok(RegState::Ok) => (Some(on_off(true)), State::Ok),
        Ok(RegState::Missing) => (Some(on_off(false)), State::Missing),
        Ok(RegState::OtherExe(other)) => (Some(on_off(false)), State::OtherExe(other)),
        Ok(RegState::Partial) => (Some(on_off(false)), State::Partial),
        Err(e) => (None, State::Unreadable(e)),
    };
    Item {
        name: Name::Registered,
        value,
        default: None,
        state,
        where_: ctx.sys.reg_where(),
        label: None,
        present: None,
    }
}

fn default_browser_item(ctx: &Ctx<'_>) -> Item {
    let is_ours = |p: &Option<String>| {
        p.as_deref()
            .is_some_and(|p| p.eq_ignore_ascii_case(PROG_ID))
    };
    let (value, state) = match (
        ctx.sys.default_progid("http"),
        ctx.sys.default_progid("https"),
    ) {
        (Ok(http), Ok(https)) => {
            if is_ours(&http) && is_ours(&https) {
                (Some(on_off(true)), State::Ok)
            } else {
                (Some(on_off(false)), State::NotDefault { http, https })
            }
        }
        (Err(e), _) | (_, Err(e)) => (None, State::Unreadable(e)),
    };
    Item {
        name: Name::DefaultBrowser,
        value,
        default: None,
        state,
        where_: DEFAULTS_WHERE.to_string(),
        label: None,
        present: None,
    }
}

fn start_menu_item(ctx: &Ctx<'_>) -> Item {
    let mut item = Item {
        name: Name::StartMenu,
        value: None,
        default: Some("off"),
        state: State::Ok,
        where_: String::new(),
        label: None,
        present: None,
    };
    match ctx.sys.shortcut() {
        Ok(now) => {
            item.where_ = now.path;
            let (on, state) = match now.state {
                ShortcutState::Missing => (false, State::Missing),
                ShortcutState::Ours { exe } if same_path(&exe, &ctx.sys.exe()) => (true, State::Ok),
                ShortcutState::Ours { exe } => (false, State::OtherExe(exe)),
                ShortcutState::Foreign(target) => (false, State::Foreign(target)),
            };
            item.value = Some(on_off(on));
            item.state = state;
        }
        Err(e) => item.state = State::Unreadable(e),
    }
    item
}

fn tray_item(ctx: &Ctx<'_>) -> Item {
    let mut item = Item {
        name: Name::Tray,
        value: None,
        default: Some("off"),
        state: State::Ok,
        where_: String::new(),
        label: None,
        present: None,
    };
    match ctx.sys.tray_run() {
        Ok(now) => {
            item.where_ = now.where_;
            let (on, state) = match now.state {
                TrayRegState::Missing => (false, State::Missing),
                TrayRegState::Ok => (true, State::Ok),
                TrayRegState::OtherExe(exe) => (false, State::OtherExe(exe)),
                TrayRegState::Foreign(target) => (false, State::Foreign(target)),
            };
            item.value = Some(on_off(on));
            item.state = state;
        }
        Err(e) => item.state = State::Unreadable(e),
    }
    item
}

/// 1 つの設定の今の値。
pub fn get(ctx: &Ctx<'_>, name: &Name) -> Item {
    match name {
        Name::Registered => registered_item(ctx),
        Name::DefaultBrowser => default_browser_item(ctx),
        Name::StartMenu => start_menu_item(ctx),
        Name::Tray => tray_item(ctx),
        _ => {
            let browsers = if matches!(name, Name::Browser(_)) {
                ctx.sys.browsers()
            } else {
                Vec::new()
            };
            file_item(ctx, name, &read_file(ctx), &browsers)
        }
    }
}

/// すべての設定の今の値。並びは registered・default-browser・lang・remember-last・open-button-at-cursor・history・
/// history-limit・history-hotkey・`browser.<行>` (選ぶ窓の並び)・browser-order・start-menu・tray。
pub fn list(ctx: &Ctx<'_>) -> Vec<Item> {
    let parsed = read_file(ctx);
    let browsers = ctx.sys.browsers();
    let order = parsed
        .as_ref()
        .map(|p| p.prefs.order.clone())
        .unwrap_or_default();
    let mut items = vec![
        registered_item(ctx),
        default_browser_item(ctx),
        file_item(ctx, &Name::Lang, &parsed, &browsers),
        file_item(ctx, &Name::RememberLast, &parsed, &browsers),
        file_item(ctx, &Name::OpenButtonAtCursor, &parsed, &browsers),
        file_item(ctx, &Name::History, &parsed, &browsers),
        file_item(ctx, &Name::HistoryLimit, &parsed, &browsers),
        file_item(ctx, &Name::HistoryHotkey, &parsed, &browsers),
    ];
    for row in unique_rows(&browsers, &order) {
        items.push(file_item(ctx, &Name::Browser(row.id), &parsed, &browsers));
    }
    items.push(file_item(ctx, &Name::BrowserOrder, &parsed, &browsers));
    items.push(start_menu_item(ctx));
    items.push(tray_item(ctx));
    items
}

/// ブラウザと profile の行 (選ぶ窓の並びで、隠した行も)。
pub fn rows(ctx: &Ctx<'_>) -> Vec<RowItem> {
    let prefs = read_file(ctx).map(|p| p.prefs).unwrap_or_default();
    let browsers = ctx.sys.browsers();
    unique_rows(&browsers, &prefs.order)
        .into_iter()
        .map(|row| {
            let (label, email) = label_of(&browsers, &row);
            RowItem {
                shown: !prefs.is_hidden(&row.id),
                id: row.id,
                label,
                email,
            }
        })
        .collect()
}

/// `list` の後ろに出す情報。
pub fn info(ctx: &Ctx<'_>) -> Info {
    let last = ctx.sys.last_choice().map(|choice| {
        let browsers = ctx.sys.browsers();
        let found = browsers
            .iter()
            .find(|b| same_path(&b.exe, &choice.browser_exe));
        match (found, choice.profile.as_deref()) {
            (Some(b), Some(dir)) => match b.profiles.iter().find(|p| p.dir == dir) {
                Some(p) => format!("{} · {}", b.name, p.name),
                None => format!("{} · {dir}", b.name),
            },
            (Some(b), None) => b.name.clone(),
            (None, Some(dir)) => format!("{} · {dir}", choice.browser_exe),
            (None, None) => choice.browser_exe.clone(),
        }
    });
    Info {
        last,
        state_where: ctx.sys.state_where(),
        history_count: ctx.sys.history_count(),
        history_where: ctx.sys.history_where(),
        version: ctx.version.to_string(),
        exe: ctx.sys.exe(),
        settings_where: ctx.sys.settings_where(),
    }
}

/// 欲しい値と今の値を比べる。
pub fn check(ctx: &Ctx<'_>, wants: &[(Name, Want)]) -> Vec<Checked> {
    wants
        .iter()
        .map(|(name, want)| {
            let item = get(ctx, name);
            let wanted = want_text(want);
            let same = match (&item.value, want) {
                (Some(value), Want::Order(order)) => {
                    let now = if value == "default" {
                        Vec::new()
                    } else {
                        parse_order(value)
                    };
                    now.len() == order.len() && now.iter().zip(order).all(|(a, b)| same_id(a, b))
                }
                (Some(value), _) => *value == wanted,
                (None, _) => false,
            };
            Checked { item, wanted, same }
        })
        .collect()
}

/// file の設定を 1 度に書く。結果は `wants` の並び。
fn set_file(ctx: &Ctx<'_>, wants: &[&(Name, Want)]) -> Vec<Change> {
    let mut out: Vec<Change> = Vec::new();
    ctx.sys.with_settings_lock(&mut || {
        let change = |name: &Name, want: &Want, done: Done| Change {
            what: name.text(),
            to: want_text(want),
            done,
        };
        let old = match ctx.sys.read_settings() {
            Ok(old) => old,
            Err(e) => {
                // 読めないファイルは上書きしない
                out = wants
                    .iter()
                    .map(|(n, w)| change(n, w, Done::Failed(Why::Error(e.clone()))))
                    .collect();
                return;
            }
        };
        let parsed = file::parse(old.as_deref());
        let mut prefs = parsed.prefs.clone();
        let mut changed: Vec<bool> = Vec::new();
        for (name, want) in wants {
            let before = prefs.clone();
            match (name, want) {
                (Name::Lang, Want::Lang(choice)) => prefs.lang = *choice,
                (Name::RememberLast, Want::On(on)) => prefs.remember_last = *on,
                (Name::OpenButtonAtCursor, Want::On(on)) => prefs.open_button_at_cursor = *on,
                (Name::History, Want::On(on)) => prefs.history = *on,
                (Name::HistoryLimit, Want::Limit(limit)) => prefs.history_limit = *limit,
                (Name::HistoryHotkey, Want::Hotkey(hk)) => prefs.history_hotkey = *hk,
                (Name::Browser(id), Want::On(true)) => prefs.hidden.retain(|h| !same_id(h, id)),
                (Name::Browser(id), Want::On(false)) => {
                    if !prefs.is_hidden(id) {
                        prefs.hidden.push(id.clone());
                    }
                }
                (Name::BrowserOrder, Want::Order(order)) => prefs.order = order.clone(),
                _ => {}
            }
            let was_ignored = parsed
                .ignored
                .iter()
                .any(|(f, _)| Some(*f) == field_of(name));
            changed.push(prefs != before || was_ignored || parsed.not_object);
        }
        let wrote = changed.iter().any(|c| *c);
        let result = if wrote {
            ctx.sys
                .write_settings(&file::render(old.as_deref(), &prefs))
        } else {
            Ok(())
        };
        if wrote && result.is_ok() {
            ctx.sys.notify_tray_reload();
        }
        out = wants
            .iter()
            .zip(&changed)
            .map(|((name, want), changed)| {
                let done = match (&result, changed) {
                    (Err(e), true) => Done::Failed(Why::Error(e.clone())),
                    (_, true) => Done::Changed,
                    (_, false) => Done::Already,
                };
                change(name, want, done)
            })
            .collect();
    });
    out
}

fn set_registered(ctx: &Ctx<'_>, on: bool) -> Done {
    let exe = ctx.sys.exe();
    let read = || registration_state(&exe, |k, n| ctx.sys.read_reg(k, n));
    let now = match read() {
        Ok(state) => state,
        Err(e) => return Done::Failed(Why::Error(e)),
    };
    let wanted = if on { RegState::Ok } else { RegState::Missing };
    if now == wanted {
        return Done::Already;
    }
    let result = if on {
        ctx.sys.register(&exe)
    } else {
        ctx.sys.unregister()
    };
    match (result, read()) {
        (Err(e), _) => Done::Failed(Why::Error(e)),
        (Ok(()), Ok(state)) if state == wanted => Done::Changed,
        (Ok(()), _) => Done::Failed(Why::NotAsAsked),
    }
}

fn set_start_menu(ctx: &Ctx<'_>, on: bool) -> Done {
    let exe = ctx.sys.exe();
    let is_this = |state: &ShortcutState| matches!(state, ShortcutState::Ours { exe: e } if same_path(e, &exe));
    let now = match ctx.sys.shortcut() {
        Ok(now) => now.state,
        Err(e) => return Done::Failed(Why::Error(e)),
    };
    let result = match (&now, on) {
        (ShortcutState::Foreign(target), true) => {
            return Done::Failed(Why::Foreign(target.clone()));
        }
        (ShortcutState::Foreign(_) | ShortcutState::Missing, false) => return Done::Already,
        (state, true) if is_this(state) => return Done::Already,
        (_, true) => ctx.sys.place_shortcut(&exe),
        (ShortcutState::Ours { .. }, false) => ctx.sys.remove_shortcut(),
    };
    match (result, ctx.sys.shortcut()) {
        (Err(e), _) => Done::Failed(Why::Error(e)),
        (Ok(()), Ok(after)) if on && is_this(&after.state) => Done::Changed,
        (Ok(()), Ok(after)) if !on && after.state == ShortcutState::Missing => Done::Changed,
        (Ok(()), _) => Done::Failed(Why::NotAsAsked),
    }
}

fn set_tray(ctx: &Ctx<'_>, on: bool) -> Done {
    let exe = ctx.sys.exe();
    let now = match ctx.sys.tray_run() {
        Ok(now) => now.state,
        Err(e) => return Done::Failed(Why::Error(e)),
    };
    let result = match (&now, on) {
        (TrayRegState::Foreign(target), true) => {
            return Done::Failed(Why::Foreign(target.clone()));
        }
        (TrayRegState::Foreign(_) | TrayRegState::Missing, false) => {
            // 動いているトレイがあれば止めておく
            if let Err(e) = ctx.sys.set_tray_off() {
                return Done::Failed(Why::Error(e));
            }
            return Done::Already;
        }
        (TrayRegState::Ok, true) => {
            // 登録は既にあるが、トレイが止まっている場合があるので起動を確実にする
            if let Err(e) = ctx.sys.set_tray_on(&exe) {
                return Done::Failed(Why::Error(e));
            }
            return Done::Already;
        }
        (_, true) => ctx.sys.set_tray_on(&exe),
        (TrayRegState::Ok | TrayRegState::OtherExe(_), false) => ctx.sys.set_tray_off(),
    };
    match (result, ctx.sys.tray_run()) {
        (Err(e), _) => Done::Failed(Why::Error(e)),
        (Ok(()), Ok(after)) if on && after.state == TrayRegState::Ok => Done::Changed,
        (Ok(()), Ok(after)) if !on && after.state == TrayRegState::Missing => Done::Changed,
        (Ok(()), _) => Done::Failed(Why::NotAsAsked),
    }
}

/// 欲しい値にする。名前の並びによらず、file の設定を 1 度に書いてから、registered、start-menu、tray の順にする。
/// 結果は `wants` の並び。
pub fn set(ctx: &Ctx<'_>, wants: &[(Name, Want)]) -> Vec<Change> {
    let mut results: Vec<Option<Change>> = vec![None; wants.len()];
    let file_wants: Vec<usize> = (0..wants.len()).filter(|&i| wants[i].0.is_file()).collect();
    if !file_wants.is_empty() {
        let refs: Vec<&(Name, Want)> = file_wants.iter().map(|&i| &wants[i]).collect();
        for (i, change) in file_wants.iter().zip(set_file(ctx, &refs)) {
            results[*i] = Some(change);
        }
    }
    for kind in [
        Name::Registered,
        Name::StartMenu,
        Name::Tray,
        Name::DefaultBrowser,
    ] {
        for (i, (name, want)) in wants.iter().enumerate() {
            if *name != kind {
                continue;
            }
            let done = match (name, want) {
                (Name::Registered, Want::On(on)) => set_registered(ctx, *on),
                (Name::StartMenu, Want::On(on)) => set_start_menu(ctx, *on),
                (Name::Tray, Want::On(on)) => set_tray(ctx, *on),
                _ => Done::Failed(Why::ReadOnly),
            };
            results[i] = Some(Change {
                what: name.text(),
                to: want_text(want),
                done,
            });
        }
    }
    results.into_iter().flatten().collect()
}

fn action(what: &str, result: Result<bool, String>) -> Vec<Change> {
    vec![Change {
        what: what.to_string(),
        to: String::new(),
        done: match result {
            Ok(true) => Done::Changed,
            Ok(false) => Done::Already,
            Err(e) => Done::Failed(Why::Error(e)),
        },
    }]
}

/// 控えを消す (`forget-last`)。
pub fn forget_last(ctx: &Ctx<'_>) -> Vec<Change> {
    action("forget-last", ctx.sys.forget_last())
}

/// 既定のアプリの設定を開く (`open-default-apps`)。
pub fn open_default_apps(ctx: &Ctx<'_>) -> Vec<Change> {
    action(
        "open-default-apps",
        ctx.sys.open_default_apps().map(|()| true),
    )
}

/// exe のフォルダを開く (`open-folder`)。
pub fn open_folder(ctx: &Ctx<'_>) -> Vec<Change> {
    action("open-folder", ctx.sys.open_folder().map(|()| true))
}

/// 履歴ウィンドウを開く (`open-history`)。
pub fn open_history(ctx: &Ctx<'_>) -> Vec<Change> {
    action("open-history", ctx.sys.open_history().map(|()| true))
}

/// 履歴を全消去する (`clear-history`)。
pub fn clear_history(ctx: &Ctx<'_>) -> Vec<Change> {
    action("clear-history", ctx.sys.clear_history())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::fake::{EXE, Fake};

    fn set1(f: &Fake, name: Name, want: Want) -> Done {
        set(&f.ctx(), &[(name, want)]).remove(0).done
    }

    #[test]
    fn set_file_settings_in_one_write() {
        let f = Fake::new();
        let wants = vec![
            (Name::Lang, Want::Lang(LangChoice::Ja)),
            (Name::RememberLast, Want::On(false)),
        ];
        let changes = set(&f.ctx(), &wants);
        assert!(
            changes.iter().all(|c| c.done == Done::Changed),
            "{changes:?}"
        );
        assert_eq!(f.writes.get(), 1);
        let again = set(&f.ctx(), &wants);
        assert!(again.iter().all(|c| c.done == Done::Already), "{again:?}");
        assert_eq!(f.writes.get(), 1, "nothing written the second time");
        assert_eq!(get(&f.ctx(), &Name::Lang).value.as_deref(), Some("ja"));
        assert_eq!(lang_now(&f.ctx()), Lang::Ja);
    }

    #[test]
    fn open_button_at_cursor_is_on_by_default_and_can_be_off() {
        let f = Fake::new();
        let item = get(&f.ctx(), &Name::OpenButtonAtCursor);
        assert_eq!(
            (item.value.as_deref(), item.default),
            (Some("on"), Some("on"))
        );
        assert_eq!(
            set1(&f, Name::OpenButtonAtCursor, Want::On(false)),
            Done::Changed
        );
        assert_eq!(
            get(&f.ctx(), &Name::OpenButtonAtCursor).value.as_deref(),
            Some("off")
        );
        assert_eq!(
            set1(&f, Name::OpenButtonAtCursor, Want::On(false)),
            Done::Already
        );
        assert_eq!(
            set1(&f, Name::OpenButtonAtCursor, Want::On(true)),
            Done::Changed
        );

        let f = Fake::new().with_settings(r#"{"openButtonAtCursor":0}"#);
        let item = get(&f.ctx(), &Name::OpenButtonAtCursor);
        assert_eq!(
            (item.value.as_deref(), item.state),
            (Some("on"), State::Ignored("0".into()))
        );
    }

    #[test]
    fn set_order_of_effects() {
        let f = Fake::new();
        let wants = vec![
            (Name::Tray, Want::On(true)),
            (Name::StartMenu, Want::On(true)),
            (Name::Registered, Want::On(true)),
            (Name::Lang, Want::Lang(LangChoice::En)),
        ];
        let changes = set(&f.ctx(), &wants);
        assert_eq!(
            f.effects.borrow().as_slice(),
            [
                "write-settings",
                "notify-tray-reload",
                "register",
                "place-shortcut",
                "set-tray-on"
            ]
        );
        let whats: Vec<&str> = changes.iter().map(|c| c.what.as_str()).collect();
        assert_eq!(
            whats,
            ["tray", "start-menu", "registered", "lang"],
            "in the order asked"
        );
    }

    #[test]
    fn registered_on_writes_for_this_exe() {
        let f = Fake::new();
        assert_eq!(get(&f.ctx(), &Name::Registered).state, State::Missing);
        assert_eq!(set1(&f, Name::Registered, Want::On(true)), Done::Changed);
        let item = get(&f.ctx(), &Name::Registered);
        assert_eq!(
            (item.value.as_deref(), &item.state),
            (Some("on"), &State::Ok)
        );
        assert_eq!(set1(&f, Name::Registered, Want::On(true)), Done::Already);
    }

    #[test]
    fn registered_off_removes_any_exe() {
        let f = Fake::new().registered_for(r"D:\other\link-picker.exe");
        let item = get(&f.ctx(), &Name::Registered);
        assert_eq!(
            item.state,
            State::OtherExe(r"D:\other\link-picker.exe".to_string())
        );
        assert_eq!(item.value.as_deref(), Some("off"));
        assert_eq!(set1(&f, Name::Registered, Want::On(false)), Done::Changed);
        assert_eq!(get(&f.ctx(), &Name::Registered).state, State::Missing);
        assert_eq!(set1(&f, Name::Registered, Want::On(false)), Done::Already);
    }

    #[test]
    fn foreign_shortcut_is_left_alone() {
        let f = Fake::new();
        *f.shortcut.borrow_mut() = ShortcutState::Foreign(r"C:\x\other.exe --x".into());
        assert_eq!(
            set1(&f, Name::StartMenu, Want::On(true)),
            Done::Failed(Why::Foreign(r"C:\x\other.exe --x".into()))
        );
        assert_eq!(set1(&f, Name::StartMenu, Want::On(false)), Done::Already);
        assert!(f.effects.borrow().is_empty(), "{:?}", f.effects.borrow());
        let item = get(&f.ctx(), &Name::StartMenu);
        assert_eq!(item.value.as_deref(), Some("off"));
    }

    #[test]
    fn start_menu_for_another_exe_is_made_again_or_removed() {
        let f = Fake::new();
        *f.shortcut.borrow_mut() = ShortcutState::Ours {
            exe: r"D:\old\link-picker.exe".into(),
        };
        assert_eq!(
            get(&f.ctx(), &Name::StartMenu).state,
            State::OtherExe(r"D:\old\link-picker.exe".into())
        );
        assert_eq!(set1(&f, Name::StartMenu, Want::On(true)), Done::Changed);
        assert_eq!(get(&f.ctx(), &Name::StartMenu).state, State::Ok);
        assert_eq!(set1(&f, Name::StartMenu, Want::On(false)), Done::Changed);
        assert_eq!(*f.shortcut.borrow(), ShortcutState::Missing);
    }

    #[test]
    fn default_browser_states() {
        let f = Fake::new();
        f.set_defaults(Some("LinkPickerURL"), Some("linkpickerurl"));
        assert_eq!(
            get(&f.ctx(), &Name::DefaultBrowser).value.as_deref(),
            Some("on")
        );
        f.set_defaults(Some("LinkPickerURL"), Some("ChromeHTML"));
        let item = get(&f.ctx(), &Name::DefaultBrowser);
        assert_eq!(item.value.as_deref(), Some("off"));
        assert_eq!(
            item.state,
            State::NotDefault {
                http: Some("LinkPickerURL".into()),
                https: Some("ChromeHTML".into())
            }
        );
        *f.defaults_error.borrow_mut() = Some("no".into());
        let item = get(&f.ctx(), &Name::DefaultBrowser);
        assert_eq!(item.value, None);
        assert_eq!(item.state, State::Unreadable("no".into()));
        assert_eq!(
            set1(&f, Name::DefaultBrowser, Want::On(true)),
            Done::Failed(Why::ReadOnly)
        );
    }

    #[test]
    fn check_same_and_different() {
        let f = Fake::new().with_settings(r#"{"v":1,"order":["Edge/Default","chrome/Profile 1"]}"#);
        let wants = vec![
            (
                Name::BrowserOrder,
                Want::Order(vec!["edge/default".into(), " chrome/profile 1".into()]),
            ),
            (Name::Lang, Want::Lang(LangChoice::Default)),
            (Name::Registered, Want::On(true)),
            (Name::StartMenu, Want::On(false)),
        ];
        let checked = check(&f.ctx(), &wants);
        let same: Vec<bool> = checked.iter().map(|c| c.same).collect();
        assert_eq!(same, [true, true, false, true]);
        assert_eq!(checked[2].wanted, "on");
        assert_eq!(checked[2].item.value.as_deref(), Some("off"));
    }

    #[test]
    fn rows_follow_order_and_hidden() {
        let f = Fake::new().with_settings(
            r#"{"v":1,"order":["Firefox-308046B0AF4A39CB"],"hidden":["chrome/Default"]}"#,
        );
        let rows = rows(&f.ctx());
        let got: Vec<(&str, bool)> = rows.iter().map(|r| (r.id.as_str(), r.shown)).collect();
        assert_eq!(
            got,
            [
                ("Firefox-308046B0AF4A39CB", true),
                ("chrome/Default", false),
                ("chrome/Profile 1", true)
            ]
        );
        assert_eq!(rows[2].label, "Google Chrome · Work");
        assert_eq!(rows[2].email.as_deref(), Some("a@example.com"));
        let names: Vec<String> = list(&f.ctx()).iter().map(|i| i.name.text()).collect();
        assert_eq!(
            names,
            [
                "registered",
                "default-browser",
                "lang",
                "remember-last",
                "open-button-at-cursor",
                "history",
                "history-limit",
                "history-hotkey",
                "browser.Firefox-308046B0AF4A39CB",
                "browser.chrome/Default",
                "browser.chrome/Profile 1",
                "browser-order",
                "start-menu",
                "tray"
            ]
        );
    }

    #[test]
    fn browser_rows_are_hidden_and_shown() {
        let f = Fake::new();
        let row = Name::Browser("CHROME/default".into());
        assert_eq!(set1(&f, row.clone(), Want::On(false)), Done::Changed);
        assert_eq!(set1(&f, row.clone(), Want::On(false)), Done::Already);
        let item = get(&f.ctx(), &Name::Browser("chrome/Default".into()));
        assert_eq!(item.value.as_deref(), Some("off"));
        assert_eq!(item.present, Some(true));
        assert_eq!(item.label.as_deref(), Some("Google Chrome · Home"));
        assert_eq!(set1(&f, row, Want::On(true)), Done::Changed);
        let gone = get(&f.ctx(), &Name::Browser("brave/Default".into()));
        assert_eq!((gone.present, gone.label), (Some(false), None));
    }

    #[test]
    fn forget_last_twice() {
        let f = Fake::new();
        *f.last.borrow_mut() = Some(Choice {
            browser_exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".into(),
            profile: Some("Profile 1".into()),
        });
        assert_eq!(info(&f.ctx()).last.as_deref(), Some("Google Chrome · Work"));
        assert_eq!(forget_last(&f.ctx())[0].done, Done::Changed);
        assert_eq!(forget_last(&f.ctx())[0].done, Done::Already);
        assert_eq!(info(&f.ctx()).last, None);
    }

    #[test]
    fn write_failure_is_failed() {
        let f = Fake::new();
        *f.write_error.borrow_mut() = Some("disk full".into());
        assert_eq!(
            set1(&f, Name::Lang, Want::Lang(LangChoice::En)),
            Done::Failed(Why::Error("disk full".into()))
        );
    }

    #[test]
    fn unreadable_file_is_not_overwritten() {
        let f = Fake::new();
        *f.read_error.borrow_mut() = Some("in use".into());
        assert_eq!(
            set1(&f, Name::Lang, Want::Lang(LangChoice::En)),
            Done::Failed(Why::Error("in use".into()))
        );
        assert_eq!(f.writes.get(), 0);
        let item = get(&f.ctx(), &Name::Lang);
        assert_eq!(item.value, None);
        assert_eq!(item.state, State::Unreadable("in use".into()));
    }

    #[test]
    fn broken_and_ignored_values() {
        let f = Fake::new().with_settings("[1]");
        assert_eq!(get(&f.ctx(), &Name::Lang).state, State::Broken);
        assert_eq!(
            set1(&f, Name::Lang, Want::Lang(LangChoice::Default)),
            Done::Changed,
            "a broken file is replaced"
        );
        let f = Fake::new().with_settings(r#"{"lang":"fr"}"#);
        assert_eq!(
            get(&f.ctx(), &Name::Lang).state,
            State::Ignored("\"fr\"".into())
        );
        assert_eq!(get(&f.ctx(), &Name::Lang).value.as_deref(), Some("default"));
        assert_eq!(
            set1(&f, Name::Lang, Want::Lang(LangChoice::Default)),
            Done::Changed,
            "the ignored value is removed"
        );
        assert_eq!(get(&f.ctx(), &Name::Lang).state, State::Ok);
    }

    #[test]
    fn info_lines() {
        let f = Fake::new();
        let i = info(&f.ctx());
        assert_eq!(i.exe, EXE);
        assert_eq!(i.version, "0.1.0");
        assert_eq!(i.last, None);
        assert_eq!(i.history_count, 0);
    }

    #[test]
    fn tray_and_history_settings_and_actions() {
        use crate::hotkey::HotkeySetting;

        let f = Fake::new();
        assert_eq!(get(&f.ctx(), &Name::History).value.as_deref(), Some("on"));
        assert_eq!(
            get(&f.ctx(), &Name::HistoryLimit).value.as_deref(),
            Some("500")
        );
        assert_eq!(
            get(&f.ctx(), &Name::HistoryHotkey).value.as_deref(),
            Some("Ctrl+Alt+H")
        );
        assert_eq!(get(&f.ctx(), &Name::Tray).state, State::Missing);

        assert_eq!(set1(&f, Name::History, Want::On(false)), Done::Changed);
        assert_eq!(
            set1(&f, Name::HistoryLimit, Want::Limit(200)),
            Done::Changed
        );
        assert_eq!(
            set1(&f, Name::HistoryHotkey, Want::Hotkey(HotkeySetting::Off)),
            Done::Changed
        );
        assert!(f.effects.borrow().contains(&"notify-tray-reload"));

        assert_eq!(set1(&f, Name::Tray, Want::On(true)), Done::Changed);
        assert_eq!(get(&f.ctx(), &Name::Tray).value.as_deref(), Some("on"));
        assert_eq!(set1(&f, Name::Tray, Want::On(true)), Done::Already);
        assert_eq!(set1(&f, Name::Tray, Want::On(false)), Done::Changed);
        assert_eq!(get(&f.ctx(), &Name::Tray).state, State::Missing);

        // Foreign Run value is never overwritten or deleted
        *f.tray.borrow_mut() = TrayRegState::Foreign(r#""C:\other\app.exe""#.into());
        assert_eq!(
            set1(&f, Name::Tray, Want::On(true)),
            Done::Failed(Why::Foreign(r#""C:\other\app.exe""#.into()))
        );
        assert_eq!(set1(&f, Name::Tray, Want::On(false)), Done::Already);
        assert!(matches!(*f.tray.borrow(), TrayRegState::Foreign(_)));

        // Actions
        f.history_count.set(3);
        assert_eq!(clear_history(&f.ctx())[0].done, Done::Changed);
        assert_eq!(clear_history(&f.ctx())[0].done, Done::Already);
        assert_eq!(open_history(&f.ctx())[0].done, Done::Changed);
    }
}
