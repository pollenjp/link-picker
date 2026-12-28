//! `link-picker --settings …` の語・出力・終了コード (設計 §6)。

use std::io::Write;

use serde_json::{Value, json};

use crate::settings::catalog::{Name, Usage, Want, settable, want};
use crate::settings::engine::{self, Change, Ctx, Done, Item, State};
use crate::text::settings as text;
use crate::text::{Lang, display_width};

/// `--settings` の後ろで頼まれたこと。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// 後ろが無い: 設定の窓。
    Window,
    /// `help`。
    Help,
    /// `list`。
    List {
        /// `--json`。
        json: bool,
    },
    /// `get <名前>`。
    Get {
        /// 設定。
        name: Name,
        /// `--json`。
        json: bool,
    },
    /// `set <名前> <値>` か `set <名前>=<値> …`。
    Set(Vec<(Name, Want)>),
    /// `check <名前>=<値> …`。
    Check {
        /// 欲しい値。
        wants: Vec<(Name, Want)>,
        /// `--json`。
        json: bool,
    },
    /// `forget-last`。
    ForgetLast,
    /// `open-default-apps`。
    OpenDefaultApps,
    /// `open-folder`。
    OpenFolder,
    /// `open-history`。
    OpenHistory,
    /// `clear-history`。
    ClearHistory,
}

/// `--settings` の後ろの引数を読む。
pub fn parse(args: &[String]) -> Result<Command, Usage> {
    let Some((word, rest)) = args.split_first() else {
        return Ok(Command::Window);
    };
    let json = rest.iter().any(|a| a == "--json");
    let plain: Vec<&String> = rest.iter().filter(|a| *a != "--json").collect();
    let no_json = || {
        if json {
            Err(Usage::Extra("--json".into()))
        } else {
            Ok(())
        }
    };
    let none_left = |from: usize| match plain.get(from) {
        Some(a) => Err(Usage::Extra((*a).clone())),
        None => Ok(()),
    };
    match word.as_str() {
        "help" | "--help" | "-h" => {
            no_json()?;
            none_left(0)?;
            Ok(Command::Help)
        }
        "list" => {
            none_left(0)?;
            Ok(Command::List { json })
        }
        "get" => {
            let name = plain.first().ok_or_else(|| Usage::NoValue("get".into()))?;
            none_left(1)?;
            Ok(Command::Get {
                name: Name::parse(name)?,
                json,
            })
        }
        "set" => {
            no_json()?;
            let wants = match plain.as_slice() {
                [] => return Err(Usage::NoValue("set".into())),
                [name, value] if !value.contains('=') => {
                    let name = Name::parse(name)?;
                    settable(&name)?;
                    let wanted = want(&name, value)?;
                    vec![(name, wanted)]
                }
                pairs => self::pairs(pairs, true)?,
            };
            Ok(Command::Set(wants))
        }
        "check" => {
            if plain.is_empty() {
                return Err(Usage::NoValue("check".into()));
            }
            Ok(Command::Check {
                wants: pairs(&plain, false)?,
                json,
            })
        }
        "forget-last" | "open-default-apps" | "open-folder" | "open-history" | "clear-history" => {
            no_json()?;
            none_left(0)?;
            Ok(match word.as_str() {
                "forget-last" => Command::ForgetLast,
                "open-default-apps" => Command::OpenDefaultApps,
                "open-folder" => Command::OpenFolder,
                "open-history" => Command::OpenHistory,
                _ => Command::ClearHistory,
            })
        }
        other => Err(Usage::UnknownWord(other.to_string())),
    }
}

/// `<名前>=<値>` の並び。最後の `=` で割り (値は `=` を含まない)、同じ名前は 1 度だけ書ける。
fn pairs(args: &[&String], for_set: bool) -> Result<Vec<(Name, Want)>, Usage> {
    let mut out: Vec<(Name, Want)> = Vec::new();
    for arg in args {
        let (name, value) = arg
            .rsplit_once('=')
            .ok_or_else(|| Usage::NoValue((*arg).clone()))?;
        let name = Name::parse(name)?;
        if for_set {
            settable(&name)?;
        }
        if out.iter().any(|(n, _)| n.same(&name)) {
            return Err(Usage::Twice(name.text()));
        }
        let wanted = want(&name, value)?;
        out.push((name, wanted));
    }
    Ok(out)
}

/// 頼まれたことをして出力を書き、終了コードを返す (設計 §6.3)。`Window` は使い方を書く (窓は Windows の側が開く)。
pub fn run(
    cmd: Command,
    ctx: &Ctx<'_>,
    lang: Lang,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match cmd {
        Command::Window | Command::Help => {
            let _ = writeln!(out, "{}", text::usage(lang));
            0
        }
        Command::List { json } => {
            let items = engine::list(ctx);
            let info = engine::info(ctx);
            let effective = engine::lang_now(ctx);
            if json {
                let v = json!({
                    "v": 1,
                    "settings": items.iter().map(|i| item_json(i, effective)).collect::<Vec<_>>(),
                    "info": {
                        "last": info.last,
                        "state": info.state_where,
                        "historyCount": info.history_count,
                        "history": info.history_where,
                        "version": info.version,
                        "exe": info.exe,
                        "settings": info.settings_where,
                    },
                });
                let _ = writeln!(out, "{v}");
            } else {
                let mut rows: Vec<[String; 4]> = vec![text::header(lang).map(str::to_string)];
                rows.extend(items.iter().map(|i| row(lang, i, effective)));
                for line in table(&rows) {
                    let _ = writeln!(out, "{line}");
                }
                let _ = writeln!(out);
                for line in text::info_lines(lang, &info) {
                    let _ = writeln!(out, "{line}");
                }
            }
            0
        }
        Command::Get { name, json } => {
            let item = engine::get(ctx, &name);
            if json {
                let effective = engine::lang_now(ctx);
                let v = json!({"v": 1, "settings": [item_json(&item, effective)]});
                let _ = writeln!(out, "{v}");
            } else if let Some(value) = &item.value {
                let _ = writeln!(out, "{value}");
            } else {
                let _ = writeln!(err, "{}", text::unreadable(lang, &item));
            }
            if item.value.is_none() { 2 } else { 0 }
        }
        Command::Set(wants) => changes(lang, &engine::set(ctx, &wants), out),
        Command::Check { wants, json } => {
            let checked = engine::check(ctx, &wants);
            let all_same = checked.iter().all(|c| c.same);
            if json {
                let effective = engine::lang_now(ctx);
                let settings: Vec<Value> = checked
                    .iter()
                    .map(|c| {
                        let mut v = item_json(&c.item, effective);
                        v["wanted"] = Value::from(c.wanted.as_str());
                        v["same"] = Value::from(c.same);
                        v
                    })
                    .collect();
                let _ = writeln!(
                    out,
                    "{}",
                    json!({"v": 1, "same": all_same, "settings": settings})
                );
            } else {
                for c in &checked {
                    let _ = writeln!(out, "{}", text::checked(lang, c));
                }
            }
            if checked.iter().any(|c| c.item.value.is_none()) {
                2
            } else if all_same {
                0
            } else {
                1
            }
        }
        Command::ForgetLast => changes(lang, &engine::forget_last(ctx), out),
        Command::OpenDefaultApps => changes(lang, &engine::open_default_apps(ctx), out),
        Command::OpenFolder => changes(lang, &engine::open_folder(ctx), out),
        Command::OpenHistory => changes(lang, &engine::open_history(ctx), out),
        Command::ClearHistory => changes(lang, &engine::clear_history(ctx), out),
    }
}

fn changes(lang: Lang, changes: &[Change], out: &mut dyn Write) -> i32 {
    for c in changes {
        let _ = writeln!(out, "{}", text::change(lang, c));
    }
    if changes.iter().any(|c| matches!(c.done, Done::Failed(_))) {
        1
    } else {
        0
    }
}

fn row(lang: Lang, item: &Item, effective: Lang) -> [String; 4] {
    [
        item.name.text(),
        item.value.clone().unwrap_or_else(|| "-".to_string()),
        item.default.unwrap_or("-").to_string(),
        text::how(lang, item, effective),
    ]
}

/// 行を列の幅にそろえる (幅の広い字は 2 と数える)。最後の列はそのまま。
fn table(rows: &[[String; 4]]) -> Vec<String> {
    let mut widths = [0usize; 4];
    for r in rows {
        for (w, c) in widths.iter_mut().zip(r.iter()) {
            *w = (*w).max(display_width(c));
        }
    }
    rows.iter()
        .map(|r| {
            let mut line = String::new();
            for (k, c) in r.iter().enumerate() {
                line.push_str(c);
                if k + 1 < r.len() {
                    line.push_str(&" ".repeat(widths[k] - display_width(c) + 2));
                }
            }
            line.trim_end().to_string()
        })
        .collect()
}

/// `list`・`get`・`check` の JSON の設定 1 つ。`state` は符号、`detail` はその中身。
fn item_json(item: &Item, effective: Lang) -> Value {
    let (code, mut detail) = match &item.state {
        State::Ok => ("ok", json!({})),
        State::Missing => ("missing", json!({})),
        State::Ignored(raw) => ("ignored", json!({"raw": raw})),
        State::Broken => ("broken", json!({})),
        State::OtherExe(exe) => ("other-exe", json!({"exe": exe})),
        State::Partial => ("partial", json!({})),
        State::Foreign(target) => ("foreign", json!({"target": target})),
        State::NotDefault { http, https } => ("not-default", json!({"http": http, "https": https})),
        State::Unreadable(e) => ("unreadable", json!({"error": e})),
    };
    match &item.name {
        Name::Browser(_) => {
            detail["label"] = json!(item.label);
            detail["present"] = json!(item.present);
        }
        Name::Lang => detail["effective"] = json!(effective.code()),
        _ => {}
    }
    json!({
        "name": item.name.text(),
        "kind": if item.name.is_file() { "file" } else { "system" },
        "value": item.value,
        "default": item.default,
        "state": code,
        "detail": detail,
        "where": item.where_,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::catalog::LangChoice;
    use crate::settings::engine::ShortcutState;
    use crate::settings::fake::Fake;

    fn p(args: &[&str]) -> Result<Command, Usage> {
        parse(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    fn run_with(f: &Fake, args: &[&str], lang: Lang) -> (i32, String, String) {
        let cmd = p(args).expect("a valid command");
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(cmd, &f.ctx(), lang, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn parse_words() {
        assert_eq!(p(&[]), Ok(Command::Window));
        assert_eq!(p(&["help"]), Ok(Command::Help));
        assert_eq!(p(&["list", "--json"]), Ok(Command::List { json: true }));
        assert_eq!(
            p(&["set", "browser.chrome/Profile 1", "off"]),
            Ok(Command::Set(vec![(
                Name::Browser("chrome/Profile 1".into()),
                Want::On(false)
            )]))
        );
        assert_eq!(
            p(&["set", "lang=ja", "remember-last=off"]),
            Ok(Command::Set(vec![
                (Name::Lang, Want::Lang(LangChoice::Ja)),
                (Name::RememberLast, Want::On(false)),
            ]))
        );
        assert_eq!(
            p(&["set", "lang=ja", "lang=en"]),
            Err(Usage::Twice("lang".into()))
        );
        assert_eq!(
            p(&["set", "browser.A=off", "browser.a=on"]),
            Err(Usage::Twice("browser.a".into()))
        );
        assert_eq!(
            p(&["set", "default-browser", "on"]),
            Err(Usage::ReadOnly("default-browser".into()))
        );
        assert_eq!(
            p(&["set", "default-browser=on"]),
            Err(Usage::ReadOnly("default-browser".into()))
        );
        assert!(p(&["check", "default-browser=on"]).is_ok());
        assert_eq!(p(&["check"]), Err(Usage::NoValue("check".into())));
        assert_eq!(p(&["check", "lang"]), Err(Usage::NoValue("lang".into())));
        assert_eq!(p(&["list", "x"]), Err(Usage::Extra("x".into())));
        assert_eq!(
            p(&["forget-last", "--json"]),
            Err(Usage::Extra("--json".into()))
        );
        assert_eq!(p(&["set"]), Err(Usage::NoValue("set".into())));
        assert_eq!(p(&["get"]), Err(Usage::NoValue("get".into())));
        assert_eq!(p(&["nope"]), Err(Usage::UnknownWord("nope".into())));
        assert_eq!(p(&["open-folder"]), Ok(Command::OpenFolder));
        assert_eq!(p(&["open-history"]), Ok(Command::OpenHistory));
        assert_eq!(p(&["clear-history"]), Ok(Command::ClearHistory));
    }

    #[test]
    fn exit_codes() {
        let f = Fake::new();
        assert_eq!(run_with(&f, &["check", "lang=default"], Lang::En).0, 0);
        assert_eq!(run_with(&f, &["check", "lang=ja"], Lang::En).0, 1);
        *f.defaults_error.borrow_mut() = Some("broken".into());
        assert_eq!(
            run_with(
                &f,
                &["check", "lang=default", "default-browser=on"],
                Lang::En
            )
            .0,
            2
        );
        let (code, out, err) = run_with(&f, &["get", "default-browser"], Lang::En);
        assert_eq!((code, out.as_str()), (2, ""));
        assert_eq!(err, "default-browser: cannot be read: broken\n");
        assert_eq!(
            run_with(&f, &["get", "lang"], Lang::En),
            (0, "default\n".into(), String::new())
        );
        assert_eq!(run_with(&f, &["set", "lang", "en"], Lang::En).0, 0);
        assert_eq!(run_with(&f, &["list"], Lang::En).0, 0);
        assert_eq!(run_with(&f, &["help"], Lang::En).0, 0);
        assert_eq!(run_with(&f, &["forget-last"], Lang::En).0, 0);
        *f.shortcut.borrow_mut() = ShortcutState::Foreign("x".into());
        let (code, out, _) = run_with(&f, &["set", "start-menu=on", "lang=ja"], Lang::En);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("start-menu: not done:"), "{out}");
        assert!(out.contains("lang: set to ja"), "{out}");
    }

    #[test]
    fn json_shape() {
        let f = Fake::new();
        let (_, out, _) = run_with(&f, &["check", "registered=on", "--json"], Lang::En);
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v["same"], false);
        let s = &v["settings"][0];
        assert_eq!(s["name"], "registered");
        assert_eq!(s["kind"], "system");
        assert_eq!(s["wanted"], "on");
        assert_eq!(s["value"], "off");
        assert_eq!(s["same"], false);
        assert_eq!(s["state"], "missing");
        assert!(s["default"].is_null());

        let (_, out, _) = run_with(&f, &["get", "lang", "--json"], Lang::En);
        let v: Value = serde_json::from_str(&out).unwrap();
        assert!(v.get("same").is_none());
        assert!(v["settings"][0].get("wanted").is_none());
        assert_eq!(v["settings"][0]["detail"]["effective"], "en");

        let (_, out, _) = run_with(&f, &["list", "--json"], Lang::En);
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["info"]["version"], "0.1.0");
        let names: Vec<&str> = v["settings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"browser.chrome/Profile 1"));
        let row = v["settings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == "browser.chrome/Profile 1")
            .unwrap();
        assert_eq!(row["detail"]["label"], "Google Chrome · Work");
        assert_eq!(row["detail"]["present"], true);
        assert_eq!(row["kind"], "file");
    }

    #[test]
    fn texts_in_both_languages() {
        let f = Fake::new();
        let (_, en, _) = run_with(&f, &["list"], Lang::En);
        assert!(en.starts_with("Setting"), "{en}");
        assert!(en.contains("Saved choice: none"), "{en}");
        let (_, ja, _) = run_with(&f, &["list"], Lang::Ja);
        assert!(ja.starts_with("設定"), "{ja}");
        assert!(ja.contains("前回の選択: なし"), "{ja}");
        let (_, en, _) = run_with(&f, &["check", "registered=on"], Lang::En);
        assert_eq!(
            en,
            "registered: different: off now, wanted on: not registered\n"
        );
        let (_, ja, _) = run_with(&f, &["check", "registered=on"], Lang::Ja);
        assert_eq!(
            ja,
            "registered: 不一致: 現在は off、指定は on。登録されていません\n"
        );
        let (_, ja, _) = run_with(&f, &["set", "remember-last", "off"], Lang::Ja);
        assert_eq!(ja, "remember-last: off にしました\n");
    }

    #[test]
    fn table_pads_wide_chars() {
        let rows = [
            [
                "設定".to_string(),
                "今".to_string(),
                "x".to_string(),
                "y".to_string(),
            ],
            [
                "lang".to_string(),
                "default".to_string(),
                "z".to_string(),
                String::new(),
            ],
        ];
        let lines = table(&rows);
        assert_eq!(lines[0], "設定  今       x  y");
        assert_eq!(lines[1], "lang  default  z");
    }
}
