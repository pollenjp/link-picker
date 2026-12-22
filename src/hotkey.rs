//! グローバルショートカット (`Ctrl+Alt+H` 等) の読み・正規化・Win32 仮想キーコードへの変換。

/// 既定のグローバルショートカット。
pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+H";

/// Win32 の修飾キーの bit (RegisterHotKey の fsModifiers)。
pub const MOD_ALT_BIT: u32 = 0x0001;
/// Win32 の修飾キーの bit。
pub const MOD_CONTROL_BIT: u32 = 0x0002;
/// Win32 の修飾キーの bit。
pub const MOD_SHIFT_BIT: u32 = 0x0004;
/// Win32 の修飾キーの bit。
pub const MOD_WIN_BIT: u32 = 0x0008;

/// 主キー (`A`-`Z`・`0`-`9`・`F1`-`F12`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyKey {
    /// 英大文字 (`A`..=`Z`)。
    Letter(char),
    /// 数字 (`0`..=`9`)。
    Digit(char),
    /// ファンクションキー (`1`..=`12`)。
    Function(u8),
}

impl HotkeyKey {
    /// Win32 の仮想キーコード (VK)。
    pub fn vk_code(self) -> u32 {
        match self {
            HotkeyKey::Letter(c) => u32::from(c as u8),
            HotkeyKey::Digit(c) => u32::from(c as u8),
            HotkeyKey::Function(n) => 0x70 + u32::from(n - 1),
        }
    }

    /// 正規化した字。
    pub fn text(self) -> String {
        match self {
            HotkeyKey::Letter(c) | HotkeyKey::Digit(c) => c.to_string(),
            HotkeyKey::Function(n) => format!("F{n}"),
        }
    }
}

/// ホットキー (修飾キー 1 つ以上 + 主キー 1 つ)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    /// Ctrl。
    pub ctrl: bool,
    /// Alt。
    pub alt: bool,
    /// Shift。
    pub shift: bool,
    /// Win。
    pub win: bool,
    /// 主キー。
    pub key: HotkeyKey,
}

impl Hotkey {
    /// 既定 (`Ctrl+Alt+H`)。
    pub const fn default_hotkey() -> Hotkey {
        Hotkey {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: HotkeyKey::Letter('H'),
        }
    }

    /// ホットキー文字列を読む (`Ctrl+Alt+H`・`win+shift+f12` 等)。
    pub fn parse(text: &str) -> Option<Hotkey> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let mut win = false;
        let mut key: Option<HotkeyKey> = None;

        for raw in trimmed.split('+') {
            let part = raw.trim();
            if part.is_empty() {
                return None;
            }
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => {
                    if ctrl {
                        return None;
                    }
                    ctrl = true;
                }
                "alt" => {
                    if alt {
                        return None;
                    }
                    alt = true;
                }
                "shift" => {
                    if shift {
                        return None;
                    }
                    shift = true;
                }
                "win" | "super" | "meta" => {
                    if win {
                        return None;
                    }
                    win = true;
                }
                other => {
                    if key.is_some() {
                        return None;
                    }
                    key = Some(parse_key(other)?);
                }
            }
        }
        if !(ctrl || alt || shift || win) {
            return None;
        }
        Some(Hotkey {
            ctrl,
            alt,
            shift,
            win,
            key: key?,
        })
    }

    /// 正規化した文字列 (`Ctrl+Alt+Shift+Win+H` の順)。
    pub fn canonical(self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.win {
            parts.push("Win".to_string());
        }
        parts.push(self.key.text());
        parts.join("+")
    }

    /// Win32 `RegisterHotKey` 用の修飾キー bit。
    pub fn win_modifiers(self) -> u32 {
        let mut bits = 0;
        if self.alt {
            bits |= MOD_ALT_BIT;
        }
        if self.ctrl {
            bits |= MOD_CONTROL_BIT;
        }
        if self.shift {
            bits |= MOD_SHIFT_BIT;
        }
        if self.win {
            bits |= MOD_WIN_BIT;
        }
        bits
    }

    /// Win32 の仮想キーコード。
    pub fn vk_code(self) -> u32 {
        self.key.vk_code()
    }
}

fn parse_key(lower: &str) -> Option<HotkeyKey> {
    let bytes = lower.as_bytes();
    if bytes.len() == 1 {
        let b = bytes[0];
        if b.is_ascii_alphabetic() {
            return Some(HotkeyKey::Letter((b as char).to_ascii_uppercase()));
        }
        if b.is_ascii_digit() {
            return Some(HotkeyKey::Digit(b as char));
        }
        return None;
    }
    if let Some(rest) = lower.strip_prefix('f')
        && let Ok(n) = rest.parse::<u8>()
        && (1..=12).contains(&n)
    {
        return Some(HotkeyKey::Function(n));
    }
    None
}

/// 設定値としてのホットキー (`off` または有効なホットキー)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeySetting {
    /// 無効 (`off`)。
    Off,
    /// 有効なホットキー。
    Key(Hotkey),
}

impl Default for HotkeySetting {
    fn default() -> HotkeySetting {
        HotkeySetting::Key(Hotkey::default_hotkey())
    }
}

impl HotkeySetting {
    /// 設定文字列を読む (`off`・`default`・ホットキー文字列)。
    pub fn parse(text: &str) -> Option<HotkeySetting> {
        let trimmed = text.trim();
        if trimmed.eq_ignore_ascii_case("off") {
            return Some(HotkeySetting::Off);
        }
        if trimmed.eq_ignore_ascii_case("default") {
            return Some(HotkeySetting::default());
        }
        Hotkey::parse(trimmed).map(HotkeySetting::Key)
    }

    /// `settings.json` の文字列から読む (`default` は受け付けない)。
    pub fn parse_json_value(text: &str) -> Option<HotkeySetting> {
        let trimmed = text.trim();
        if trimmed.eq_ignore_ascii_case("off") {
            return Some(HotkeySetting::Off);
        }
        Hotkey::parse(trimmed).map(HotkeySetting::Key)
    }

    /// 正規化した字 (`off` または `Ctrl+Alt+H` の形)。
    pub fn canonical(self) -> String {
        match self {
            HotkeySetting::Off => "off".to_string(),
            HotkeySetting::Key(hk) => hk.canonical(),
        }
    }

    /// 既定値 (`Ctrl+Alt+H`) か。
    pub fn is_default(self) -> bool {
        self == HotkeySetting::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_normalize() {
        let hk = Hotkey::parse("alt + ctrl + h").unwrap();
        assert_eq!(hk, Hotkey::default_hotkey());
        assert_eq!(hk.canonical(), DEFAULT_HOTKEY);
        assert_eq!(hk.win_modifiers(), MOD_CONTROL_BIT | MOD_ALT_BIT);
        assert_eq!(hk.vk_code(), b'H' as u32);

        let f12 = Hotkey::parse("super+shift+f12").unwrap();
        assert_eq!(f12.canonical(), "Shift+Win+F12");
        assert_eq!(f12.win_modifiers(), MOD_SHIFT_BIT | MOD_WIN_BIT);
        assert_eq!(f12.vk_code(), 0x7B);

        let digit = Hotkey::parse("Control+9").unwrap();
        assert_eq!(digit.canonical(), "Ctrl+9");
        assert_eq!(digit.vk_code(), b'9' as u32);
    }

    #[test]
    fn reject_invalid_hotkeys() {
        for bad in [
            "",
            "H",
            "Ctrl",
            "Ctrl+Alt",
            "Ctrl+Ctrl+H",
            "Ctrl+H+J",
            "Ctrl+F13",
            "Ctrl+F0",
            "Ctrl+Space",
            "Ctrl++H",
            "+Ctrl+H",
        ] {
            assert_eq!(Hotkey::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn setting_parse() {
        assert_eq!(HotkeySetting::parse("off"), Some(HotkeySetting::Off));
        assert_eq!(HotkeySetting::parse("OFF"), Some(HotkeySetting::Off));
        assert_eq!(
            HotkeySetting::parse("default"),
            Some(HotkeySetting::default())
        );
        assert!(HotkeySetting::default().is_default());
        assert_eq!(HotkeySetting::Off.canonical(), "off");
        assert_eq!(HotkeySetting::parse_json_value("default"), None);
        assert_eq!(
            HotkeySetting::parse_json_value("Win+Alt+H")
                .unwrap()
                .canonical(),
            "Alt+Win+H"
        );
    }
}
