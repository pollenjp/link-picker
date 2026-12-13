//! ブラウザへ渡す引数。
//!
//! URL は `--` の後ろに置く。Chromium の command line は `--` でスイッチを終えるので、URL がスイッチに
//! 読まれない。引用は `std::process::Command` に任せる (引数を配列のまま渡す)。

/// Chromium 系のブラウザの引数。profile が分からなければ `--profile-directory` を付けない。
pub fn chromium_args(profile_dir: Option<&str>, new_window: bool, url: &str) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(dir) = profile_dir {
        args.push(format!("--profile-directory={dir}"));
    }
    if new_window {
        args.push("--new-window".to_string());
    }
    args.push("--".to_string());
    args.push(url.to_string());
    args
}

/// Chromium 系でないブラウザの引数 (URL だけ)。
pub fn plain_args(url: &str) -> Vec<String> {
    vec![url.to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_window_args() {
        assert_eq!(
            chromium_args(Some("Profile 1"), false, "https://e.com"),
            ["--profile-directory=Profile 1", "--", "https://e.com"]
        );
    }

    #[test]
    fn new_window_args() {
        assert_eq!(
            chromium_args(Some("Default"), true, "https://e.com"),
            [
                "--profile-directory=Default",
                "--new-window",
                "--",
                "https://e.com"
            ]
        );
    }

    #[test]
    fn url_stays_last_after_double_dash() {
        let args = chromium_args(Some("Default"), false, "https://e.com/--new-window");
        assert_eq!(args[args.len() - 2], "--");
        assert_eq!(args[args.len() - 1], "https://e.com/--new-window");
    }

    #[test]
    fn no_profile_still_ends_switches() {
        assert_eq!(
            chromium_args(None, true, "https://e.com"),
            ["--new-window", "--", "https://e.com"]
        );
        assert_eq!(
            chromium_args(None, false, "https://e.com"),
            ["--", "https://e.com"]
        );
    }

    #[test]
    fn plain_args_are_url_only() {
        assert_eq!(plain_args("https://e.com"), ["https://e.com"]);
    }
}
