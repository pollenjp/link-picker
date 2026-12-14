//! 設定 (設計 `docs/superpowers/specs/2026-12-14-settings-design.md`)。
//!
//! 一覧 (`catalog`)・settings.json (`file`)・決めごと (`engine`)・コマンド (`cli`) を Windows に依らずに持つ。
//! Windows の側は `engine::System` を作り、コマンドと窓をこの上で動かす。

pub mod catalog;
pub mod cli;
pub mod engine;
#[cfg(test)]
pub mod fake;
pub mod file;
