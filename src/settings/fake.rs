//! 試験のための偽の `System` (メモリの settings.json・レジストリ・ショートカット・控え)。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::browser::{Browser, KNOWN_BROWSERS};
use crate::profile::Profile;
use crate::register::{APP_KEY, CLASS_KEY, CLIENT_KEY, REGISTERED_APPS_KEY, registration};
use crate::settings::engine::{Ctx, ShortcutNow, ShortcutState, System};
use crate::state::Choice;
use crate::text::Lang;

/// 偽の exe のパス。
pub const EXE: &str = r"C:\Users\u\AppData\Local\Programs\link-picker\link-picker.exe";
/// 偽のショートカットの置き場所。
pub const SHORTCUT: &str =
    r"C:\Users\u\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk";

/// 偽の `System`。
pub struct Fake {
    /// settings.json の中身 (無ければ None)。
    pub settings: RefCell<Option<String>>,
    /// settings.json を読むと出す誤り。
    pub read_error: RefCell<Option<String>>,
    /// settings.json を書くと出す誤り。
    pub write_error: RefCell<Option<String>>,
    /// settings.json を書いた回数。
    pub writes: Cell<usize>,
    /// レジストリ (小文字のキーと名前 → 値)。
    pub reg: RefCell<HashMap<(String, String), String>>,
    /// http と https の既定。
    pub defaults: RefCell<(Option<String>, Option<String>)>,
    /// 既定を読むと出す誤り。
    pub defaults_error: RefCell<Option<String>>,
    /// ショートカット。
    pub shortcut: RefCell<ShortcutState>,
    /// 控え。
    pub last: RefCell<Option<Choice>>,
    /// したことの並び (書く・登録する・ショートカットを置くなど)。
    pub effects: RefCell<Vec<&'static str>>,
    /// ブラウザ。
    pub browsers: Vec<Browser>,
    /// Windows の表示言語。
    pub ui: Lang,
}

fn key(k: &str, n: &str) -> (String, String) {
    (k.to_lowercase(), n.to_lowercase())
}

fn profile(dir: &str, name: &str, email: Option<&str>) -> Profile {
    Profile {
        dir: dir.to_string(),
        name: name.to_string(),
        email: email.map(str::to_string),
    }
}

impl Default for Fake {
    fn default() -> Fake {
        Fake::new()
    }
}

impl Fake {
    /// 何も無い PC (Chrome の 2 つの profile と Firefox がある)。
    pub fn new() -> Fake {
        Fake {
            settings: RefCell::new(None),
            read_error: RefCell::new(None),
            write_error: RefCell::new(None),
            writes: Cell::new(0),
            reg: RefCell::new(HashMap::new()),
            defaults: RefCell::new((Some("ChromeHTML".into()), Some("ChromeHTML".into()))),
            defaults_error: RefCell::new(None),
            shortcut: RefCell::new(ShortcutState::Missing),
            last: RefCell::new(None),
            effects: RefCell::new(Vec::new()),
            browsers: vec![
                Browser {
                    name: "Google Chrome".to_string(),
                    key: "Google Chrome".to_string(),
                    exe: r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
                    known: Some(&KNOWN_BROWSERS[0]),
                    profiles: vec![
                        profile("Default", "Home", None),
                        profile("Profile 1", "Work", Some("a@example.com")),
                    ],
                },
                Browser {
                    name: "Mozilla Firefox".to_string(),
                    key: "Firefox-308046B0AF4A39CB".to_string(),
                    exe: r"C:\Program Files\Mozilla Firefox\firefox.exe".to_string(),
                    known: None,
                    profiles: vec![],
                },
            ],
            ui: Lang::En,
        }
    }

    /// settings.json の中身を置く。
    pub fn with_settings(self, text: &str) -> Fake {
        *self.settings.borrow_mut() = Some(text.to_string());
        self
    }

    /// `exe` で登録してある。
    pub fn registered_for(self, exe: &str) -> Fake {
        self.write_registration(exe);
        self
    }

    /// 既定を替える。
    pub fn set_defaults(&self, http: Option<&str>, https: Option<&str>) {
        *self.defaults.borrow_mut() = (http.map(str::to_string), https.map(str::to_string));
    }

    fn write_registration(&self, exe: &str) {
        let mut reg = self.reg.borrow_mut();
        for v in registration(exe).unwrap() {
            reg.insert(key(&v.key, &v.name), v.data);
        }
    }

    /// 決めごとに渡すもの。
    pub fn ctx(&self) -> Ctx<'_> {
        Ctx {
            sys: self,
            version: "0.1.0",
        }
    }
}

impl System for Fake {
    fn settings_where(&self) -> String {
        r"C:\Users\u\AppData\Roaming\link-picker\settings.json".to_string()
    }

    fn read_settings(&self) -> Result<Option<String>, String> {
        if let Some(e) = self.read_error.borrow().clone() {
            return Err(e);
        }
        Ok(self.settings.borrow().clone())
    }

    fn write_settings(&self, text: &str) -> Result<(), String> {
        self.effects.borrow_mut().push("write-settings");
        if let Some(e) = self.write_error.borrow().clone() {
            return Err(e);
        }
        self.writes.set(self.writes.get() + 1);
        *self.settings.borrow_mut() = Some(text.to_string());
        Ok(())
    }

    fn with_settings_lock(&self, f: &mut dyn FnMut()) {
        f();
    }

    fn exe(&self) -> String {
        EXE.to_string()
    }

    fn reg_where(&self) -> String {
        format!(r"HKCU\{CLIENT_KEY}")
    }

    fn read_reg(&self, k: &str, n: &str) -> Option<String> {
        self.reg.borrow().get(&key(k, n)).cloned()
    }

    fn register(&self, exe: &str) -> Result<(), String> {
        self.effects.borrow_mut().push("register");
        self.write_registration(exe);
        Ok(())
    }

    fn unregister(&self) -> Result<(), String> {
        self.effects.borrow_mut().push("unregister");
        let client = CLIENT_KEY.to_lowercase();
        let class = CLASS_KEY.to_lowercase();
        let apps = key(REGISTERED_APPS_KEY, APP_KEY);
        self.reg
            .borrow_mut()
            .retain(|k, _| !k.0.starts_with(&client) && !k.0.starts_with(&class) && *k != apps);
        Ok(())
    }

    fn default_progid(&self, scheme: &str) -> Result<Option<String>, String> {
        if let Some(e) = self.defaults_error.borrow().clone() {
            return Err(e);
        }
        let d = self.defaults.borrow();
        Ok(if scheme == "http" {
            d.0.clone()
        } else {
            d.1.clone()
        })
    }

    fn shortcut(&self) -> Result<ShortcutNow, String> {
        Ok(ShortcutNow {
            state: self.shortcut.borrow().clone(),
            path: SHORTCUT.to_string(),
        })
    }

    fn place_shortcut(&self, exe: &str) -> Result<(), String> {
        self.effects.borrow_mut().push("place-shortcut");
        *self.shortcut.borrow_mut() = ShortcutState::Ours {
            exe: exe.to_string(),
        };
        Ok(())
    }

    fn remove_shortcut(&self) -> Result<(), String> {
        self.effects.borrow_mut().push("remove-shortcut");
        *self.shortcut.borrow_mut() = ShortcutState::Missing;
        Ok(())
    }

    fn browsers(&self) -> Vec<Browser> {
        self.browsers.clone()
    }

    fn last_choice(&self) -> Option<Choice> {
        self.last.borrow().clone()
    }

    fn state_where(&self) -> String {
        r"C:\Users\u\AppData\Roaming\link-picker\state.json".to_string()
    }

    fn forget_last(&self) -> Result<bool, String> {
        Ok(self.last.borrow_mut().take().is_some())
    }

    fn open_default_apps(&self) -> Result<(), String> {
        self.effects.borrow_mut().push("open-default-apps");
        Ok(())
    }

    fn open_folder(&self) -> Result<(), String> {
        self.effects.borrow_mut().push("open-folder");
        Ok(())
    }

    fn ui_lang(&self) -> Lang {
        self.ui
    }
}
