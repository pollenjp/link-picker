//! スタートメニューのショートカット (`Link Picker.lnk`) の形。`link-picker install`・`--settings set start-menu on` と、
//! MSI (`installer/windows/link-picker.wxs`) が同じ形で置く (`tests/installer.rs` が wxs と突き合わせる)。

/// ショートカットの名前。
pub const NAME: &str = "Link Picker.lnk";
/// 起こす引数 (設定の窓)。
pub const ARGS: &str = "--settings";
/// 説明。英語の 1 つに決める (MSI の置くショートカットとそろえる)。
pub const DESCRIPTION: &str = "Link Picker settings";
