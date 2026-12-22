//! 履歴ウィンドウとシステムトレイの字 (英語と日本語)。

use super::Lang;
use crate::hotkey::HotkeySetting;

/// 履歴ウィンドウの字。
#[derive(Debug, PartialEq, Eq)]
pub struct HistoryWindowText {
    /// 窓の題。
    pub title: &'static str,
    /// 絞り込み欄のプレースホルダ。
    pub filter_placeholder: &'static str,
    /// 列の見出し: 時刻。
    pub col_time: &'static str,
    /// 列の見出し: ブラウザ・profile。
    pub col_browser: &'static str,
    /// 列の見出し: URL。
    pub col_url: &'static str,
    /// 操作ヒント。
    pub hint: &'static str,
    /// 選んで開き直すボタン。
    pub reopen_pick: &'static str,
    /// 元の profile で開くボタン。
    pub reopen_same: &'static str,
    /// URL をコピーするボタン。
    pub copy_url: &'static str,
    /// 選択行を削除するボタン。
    pub delete: &'static str,
    /// すべて消去するボタン。
    pub clear_all: &'static str,
    /// 閉じるボタン。
    pub close: &'static str,
    /// 履歴が空のときの URL 欄の字。
    pub empty: &'static str,
    /// 絞り込み結果が空のときの URL 欄の字。
    pub no_matches: &'static str,
    /// URL をコピーした後の知らせ。
    pub copied: &'static str,
    /// 全消去の確認の題。
    pub confirm_clear_title: &'static str,
    /// 全消去の確認の本文。
    pub confirm_clear_body: &'static str,
}

/// 英語の履歴ウィンドウ。
pub const HISTORY_EN: HistoryWindowText = HistoryWindowText {
    title: "Link history — link-picker",
    filter_placeholder: "Filter by URL, browser, profile or desktop (Ctrl+F)",
    col_time: "Time",
    col_browser: "Browser · profile",
    col_url: "URL",
    hint: "Enter: pick & reopen   Shift+Enter: original profile   Ctrl+C: copy   Ctrl+F: filter   Del: delete   Esc: close",
    reopen_pick: "Pick & reopen",
    reopen_same: "Original profile",
    copy_url: "Copy URL",
    delete: "Delete",
    clear_all: "Clear all",
    close: "Close",
    empty: "No history yet. Links you open with link-picker appear here.",
    no_matches: "No matching history entries.",
    copied: "Copied the URL to the clipboard.",
    confirm_clear_title: "Clear history — link-picker",
    confirm_clear_body: "Remove all saved link history entries?",
};

/// 日本語の履歴ウィンドウ。
pub const HISTORY_JA: HistoryWindowText = HistoryWindowText {
    title: "履歴 — link-picker",
    filter_placeholder: "URL・ブラウザ・profile・desktop で絞り込み (Ctrl+F)",
    col_time: "時刻",
    col_browser: "ブラウザ・profile",
    col_url: "URL",
    hint: "Enter: 選んで開き直す　Shift+Enter: 元の profile で開く　Ctrl+C: コピー　Ctrl+F: 絞り込み　Del: 削除　Esc: 閉じる",
    reopen_pick: "選んで開き直す",
    reopen_same: "元の profile で開く",
    copy_url: "URL をコピー",
    delete: "削除",
    clear_all: "すべて消去",
    close: "閉じる",
    empty: "まだ履歴がありません。link-picker で開いたリンクがここに並びます。",
    no_matches: "絞り込みに合う履歴がありません。",
    copied: "URL をクリップボードへコピーしました。",
    confirm_clear_title: "履歴をすべて消去 — link-picker",
    confirm_clear_body: "保存されている履歴をすべて消去しますか？",
};

/// 履歴ウィンドウの字。
pub fn window(lang: Lang) -> &'static HistoryWindowText {
    match lang {
        Lang::En => &HISTORY_EN,
        Lang::Ja => &HISTORY_JA,
    }
}

/// 履歴ウィンドウを作れないとき。
pub fn window_failed(lang: Lang, error: &str) -> String {
    match lang {
        Lang::En => format!("Cannot open the history window: {error}"),
        Lang::Ja => format!("履歴ウィンドウを開けません: {error}"),
    }
}

/// トレイの右クリックメニューの字。
#[derive(Debug, PartialEq, Eq)]
pub struct TrayMenuText {
    /// 設定を開く項目。
    pub settings: &'static str,
    /// 終了する項目。
    pub quit: &'static str,
}

const TRAY_EN: TrayMenuText = TrayMenuText {
    settings: "Settings...",
    quit: "Quit",
};

const TRAY_JA: TrayMenuText = TrayMenuText {
    settings: "設定...",
    quit: "終了",
};

/// トレイの右クリックメニューの固定文言。
pub fn tray_menu(lang: Lang) -> &'static TrayMenuText {
    match lang {
        Lang::En => &TRAY_EN,
        Lang::Ja => &TRAY_JA,
    }
}

/// トレイのメニュー項目「履歴を開く (<ショートカット>)」。
pub fn tray_open_history(lang: Lang, hotkey: HotkeySetting) -> String {
    match (lang, hotkey) {
        (Lang::En, HotkeySetting::Key(hk)) => format!("Open history ({})", hk.canonical()),
        (Lang::En, HotkeySetting::Off) => "Open history".to_string(),
        (Lang::Ja, HotkeySetting::Key(hk)) => format!("履歴を開く ({})", hk.canonical()),
        (Lang::Ja, HotkeySetting::Off) => "履歴を開く".to_string(),
    }
}

/// トレイアイコンのツールチップ。`conflict` が true のときはショートカット登録失敗を添える。
pub fn tray_tooltip(lang: Lang, hotkey: HotkeySetting, conflict: bool) -> String {
    match (lang, hotkey, conflict) {
        (Lang::En, HotkeySetting::Key(hk), false) => {
            format!("Link Picker — History ({})", hk.canonical())
        }
        (Lang::En, HotkeySetting::Key(hk), true) => {
            format!("Link Picker — {} in use by another app", hk.canonical())
        }
        (Lang::En, HotkeySetting::Off, _) => "Link Picker — History".to_string(),
        (Lang::Ja, HotkeySetting::Key(hk), false) => {
            format!("Link Picker — 履歴 ({})", hk.canonical())
        }
        (Lang::Ja, HotkeySetting::Key(hk), true) => {
            format!(
                "Link Picker — {} は他アプリと衝突しています",
                hk.canonical()
            )
        }
        (Lang::Ja, HotkeySetting::Off, _) => "Link Picker — 履歴".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hotkey::Hotkey;

    #[test]
    fn tray_labels() {
        let hk = HotkeySetting::Key(Hotkey::default_hotkey());
        assert_eq!(tray_open_history(Lang::En, hk), "Open history (Ctrl+Alt+H)");
        assert_eq!(tray_open_history(Lang::Ja, hk), "履歴を開く (Ctrl+Alt+H)");
        assert_eq!(
            tray_open_history(Lang::Ja, HotkeySetting::Off),
            "履歴を開く"
        );
        assert!(tray_tooltip(Lang::En, hk, true).contains("in use"));
        assert!(tray_tooltip(Lang::Ja, hk, true).contains("衝突"));
    }
}
