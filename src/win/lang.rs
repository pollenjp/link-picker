//! Windows の表示言語。

use windows::Win32::Globalization::GetUserDefaultUILanguage;

use crate::text::Lang;

/// Windows の表示言語 (主言語が日本語なら日本語、ほかは英語)。
pub fn ui_lang() -> Lang {
    // SAFETY: 引数の無い呼び出し。
    Lang::from_ui_langid(unsafe { GetUserDefaultUILanguage() })
}
