//! `%APPDATA%\link-picker\history.json` の mutex 付き原子的読み書きと時刻変換。

use std::path::{Path, PathBuf};
use std::time::Duration;

use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
use windows::core::HSTRING;

use super::inventory::{DIR_NAME, EnvDirError, env_dir};
use super::mutex;
use crate::history::{DateTime, HistoryEntry, HistoryFile, parse_history, render_history};

/// `history.json` の書き手の名前付き mutex。
const HISTORY_LOCK: &str = r"Local\link-picker-history";

/// `history.json` の置き場所 (`%APPDATA%\link-picker\history.json`)。
pub fn history_path() -> Result<PathBuf, EnvDirError> {
    Ok(env_dir("APPDATA")?.join(DIR_NAME).join("history.json"))
}

/// 今の UTC 時刻 (RFC3339 `YYYY-MM-DDTHH:MM:SSZ`)。
pub fn now_utc_rfc3339() -> String {
    // SAFETY: システムの UTC 時刻を読むだけ。
    let st = unsafe { GetSystemTime() };
    DateTime {
        year: st.wYear,
        month: st.wMonth as u8,
        day: st.wDay as u8,
        hour: st.wHour as u8,
        minute: st.wMinute as u8,
        second: st.wSecond as u8,
    }
    .format_utc_rfc3339()
}

/// UTC RFC3339 をこの PC のローカル時刻に変換し、当日なら `HH:MM`、それ以外は `MM/DD HH:MM` にする。
pub fn format_local_time(rfc3339: &str) -> String {
    let Some(utc) = DateTime::parse_utc_rfc3339(rfc3339) else {
        return rfc3339.to_string();
    };
    let utc_st = SYSTEMTIME {
        wYear: utc.year,
        wMonth: u16::from(utc.month),
        wDay: u16::from(utc.day),
        wHour: u16::from(utc.hour),
        wMinute: u16::from(utc.minute),
        wSecond: u16::from(utc.second),
        ..Default::default()
    };
    let mut local_st = SYSTEMTIME::default();
    // SAFETY: ローカル時刻とタイムゾーン変換を読むだけ。
    let (local_dt, today) = unsafe {
        let now_local = GetLocalTime();
        let today = (
            now_local.wYear,
            now_local.wMonth as u8,
            now_local.wDay as u8,
        );
        let dt = if SystemTimeToTzSpecificLocalTime(None, &utc_st, &mut local_st).is_ok() {
            DateTime {
                year: local_st.wYear,
                month: local_st.wMonth as u8,
                day: local_st.wDay as u8,
                hour: local_st.wHour as u8,
                minute: local_st.wMinute as u8,
                second: local_st.wSecond as u8,
            }
        } else {
            utc
        };
        (dt, today)
    };
    local_dt.format_list_time(today)
}

fn read_unlocked(path: &Path) -> HistoryFile {
    let text = std::fs::read(path)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    parse_history(text.as_deref())
}

fn write_atomic_unlocked(path: &Path, history: &HistoryFile) -> Result<(), String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = dir.join(format!("history.json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, render_history(history)).map_err(|e| format!("{}: {e}", tmp.display()))?;
    // SAFETY: 文字列は呼んでいる間だけ生きていればよい。
    unsafe {
        MoveFileExW(
            &HSTRING::from(tmp.as_path()),
            &HSTRING::from(path),
            MOVEFILE_REPLACE_EXISTING,
        )
    }
    .map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

/// 履歴を読む。ファイルが無い・壊れているときは空。
pub fn load_history() -> HistoryFile {
    let Ok(path) = history_path() else {
        return HistoryFile::default();
    };
    read_unlocked(&path)
}

/// 履歴の件数。
pub fn count_entries() -> usize {
    load_history().entries.len()
}

/// 履歴に 1 件積んで保存する (best-effort: 失敗しても止めない)。
pub fn record_entry(entry: HistoryEntry, limit: usize) {
    let Ok(path) = history_path() else {
        return;
    };
    mutex::with_lock(HISTORY_LOCK, Duration::from_secs(5), || {
        let mut history = read_unlocked(&path);
        history.push(entry, limit);
        let _ = write_atomic_unlocked(&path, &history);
    });
}

/// 指定した日時・URL の最初の 1 件を履歴から消す。消せたら Ok(true)。
pub fn delete_entry(opened_at: &str, url: &str) -> Result<bool, String> {
    let path = history_path().map_err(|e| format!("{e:?}"))?;
    mutex::with_lock(HISTORY_LOCK, Duration::from_secs(5), || {
        let mut history = read_unlocked(&path);
        if !history.remove_matching(opened_at, url) {
            return Ok(false);
        }
        write_atomic_unlocked(&path, &history)?;
        Ok(true)
    })
}

/// 履歴をすべて消す。1 件以上消したら Ok(true)、もともと空なら Ok(false)。
pub fn clear_history() -> Result<bool, String> {
    let Ok(path) = history_path() else {
        return Ok(false);
    };
    mutex::with_lock(HISTORY_LOCK, Duration::from_secs(5), || {
        let had_entries = !read_unlocked(&path).entries.is_empty();
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(had_entries),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    })
}
