//! Windows のダーク / ライトテーマ判定、DWM ウィンドウ属性、Direct2D カラーパレット。
//!
//! 選ぶ窓だけでなく、設定の窓や履歴ウィンドウへ同じデザイン言語を横展開できるよう独立させている。

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmSetWindowAttribute,
};
use windows::core::{BOOL, PCWSTR};
use windows_registry::CURRENT_USER;

const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// OS の外観テーマ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    /// ダークテーマ (`AppsUseLightTheme == 0`)。
    Dark,
    /// ライトテーマ (`AppsUseLightTheme != 0` または未設定)。
    Light,
}

/// 現在の Windows アプリテーマをレジストリから判定する。
pub fn detect_theme() -> ThemeMode {
    let light = CURRENT_USER
        .open(PERSONALIZE_KEY)
        .and_then(|k| k.get_u32("AppsUseLightTheme"))
        .unwrap_or(1);
    if light == 0 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// `WM_SETTINGCHANGE` の `lparam` がテーマ切替通知 (`ImmersiveColorSet` または null) かどうか。
pub fn is_theme_change_lparam(lparam: LPARAM) -> bool {
    if lparam.0 == 0 {
        return true;
    }
    // SAFETY: WM_SETTINGCHANGE の非 null な lparam は NUL 終端 UTF-16 文字列ポインタ。
    let name = unsafe { PCWSTR(lparam.0 as *const u16).to_string() };
    name.map(|s| s.eq_ignore_ascii_case("ImmersiveColorSet"))
        .unwrap_or(false)
}

/// `0x00RRGGBB` を Direct2D の `D2D1_COLOR_F` に変換する。
pub fn d2d_color(rgb: u32, alpha: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
        g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
        b: (rgb & 0xFF) as f32 / 255.0,
        a: alpha,
    }
}

/// `0x00RRGGBB` を Win32 / DWM 用の `COLORREF` (`0x00BBGGRR`) に変換する。
pub fn rgb_to_colorref(rgb: u32) -> u32 {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    r | (g << 8) | (b << 16)
}

/// テーマごとのカラーパレット (`0x00RRGGBB`)。
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub window_bg: u32,
    pub window_border: u32,
    pub divider: u32,
    pub card_bg: u32,
    pub card_hover: u32,
    pub card_selected_focused: u32,
    pub card_selected_focused_border: u32,
    pub card_selected_unfocused: u32,
    pub card_selected_unfocused_border: u32,
    pub url_pill_bg: u32,
    pub url_pill_border: u32,
    pub text_primary: u32,
    pub text_sub: u32,
    pub text_muted: u32,
    pub accent: u32,
    pub accent_btn: u32,
    pub accent_btn_hover: u32,
    pub accent_btn_pressed: u32,
    pub accent_text: u32,
    pub accent_soft_bg: u32,
    pub kbd_bg: u32,
    pub kbd_border: u32,
    pub btn_sec_bg: u32,
    pub btn_sec_hover: u32,
    pub btn_sec_pressed: u32,
    pub btn_sec_border: u32,
    pub scrollbar: u32,
}

impl Palette {
    /// テーマに応じたパレットを返す。
    pub const fn for_mode(mode: ThemeMode) -> Palette {
        match mode {
            ThemeMode::Dark => Palette {
                window_bg: 0x1E_2128,
                window_border: 0x37_3D4A,
                divider: 0x2E_3440,
                card_bg: 0x26_2A33,
                card_hover: 0x2E_333E,
                card_selected_focused: 0x24_354D,
                card_selected_focused_border: 0x60_A5FA,
                card_selected_unfocused: 0x2C_313B,
                card_selected_unfocused_border: 0x45_4D5D,
                url_pill_bg: 0x25_2932,
                url_pill_border: 0x37_3D4A,
                text_primary: 0xF3_F4F6,
                text_sub: 0xA5_B0C2,
                text_muted: 0x7D_8799,
                accent: 0x60_A5FA,
                accent_btn: 0x3B_82F6,
                accent_btn_hover: 0x25_63EB,
                accent_btn_pressed: 0x1D_4ED8,
                accent_text: 0xFF_FFFF,
                accent_soft_bg: 0x25_3750,
                kbd_bg: 0x31_3744,
                kbd_border: 0x47_4F60,
                btn_sec_bg: 0x2B_303B,
                btn_sec_hover: 0x35_3B48,
                btn_sec_pressed: 0x3E_4554,
                btn_sec_border: 0x42_4958,
                scrollbar: 0x4B_5563,
            },
            ThemeMode::Light => Palette {
                window_bg: 0xF6_F7FA,
                window_border: 0xD4_DBE7,
                divider: 0xE2_E6EE,
                card_bg: 0xFF_FFFF,
                card_hover: 0xF0_F4FA,
                card_selected_focused: 0xE8_F1FF,
                card_selected_focused_border: 0x25_63EB,
                card_selected_unfocused: 0xED_F0F5,
                card_selected_unfocused_border: 0xCF_D6E2,
                url_pill_bg: 0xEE_F1F6,
                url_pill_border: 0xD8_DEE9,
                text_primary: 0x11_1827,
                text_sub: 0x55_6070,
                text_muted: 0x7B_8496,
                accent: 0x25_63EB,
                accent_btn: 0x25_63EB,
                accent_btn_hover: 0x1D_4ED8,
                accent_btn_pressed: 0x1E_40AF,
                accent_text: 0xFF_FFFF,
                accent_soft_bg: 0xDB_EAFE,
                kbd_bg: 0xFF_FFFF,
                kbd_border: 0xCB_D2DF,
                btn_sec_bg: 0xFF_FFFF,
                btn_sec_hover: 0xF3_F4F6,
                btn_sec_pressed: 0xE5_E7EB,
                btn_sec_border: 0xD1_D5DB,
                scrollbar: 0xC0_C8D6,
            },
        }
    }
}

/// Windows 11 DWM 属性 (角丸・ダークモード・タイトルバー色・枠線色) をウィンドウへ適用する。
/// 非対応環境でエラーが返っても無視して安全にフォールバックする。
pub fn apply_dwm_theme(hwnd: HWND, mode: ThemeMode, palette: &Palette) {
    let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    let dark = BOOL::from(mode == ThemeMode::Dark);
    let caption = rgb_to_colorref(palette.window_bg);
    let text = rgb_to_colorref(palette.text_sub);
    let border = rgb_to_colorref(palette.window_border);

    // SAFETY: 自分のウィンドウハンドルへ固定サイズの値ポインタを渡すだけ。
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            std::ptr::from_ref(&corner).cast(),
            std::mem::size_of_val(&corner) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            std::ptr::from_ref(&dark).cast(),
            std::mem::size_of_val(&dark) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            std::ptr::from_ref(&caption).cast(),
            std::mem::size_of_val(&caption) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            std::ptr::from_ref(&text).cast(),
            std::mem::size_of_val(&text) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            std::ptr::from_ref(&border).cast(),
            std::mem::size_of_val(&border) as u32,
        );
    }
}
