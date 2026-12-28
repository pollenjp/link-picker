# Changelog

## 0.1.6 — 2026-12-28

Rewrites the Japanese of the windows, the command output and the README in the words that Japanese Windows apps use.
The English texts, the names of commands and settings, and what link-picker does are unchanged.

- **The window that picks a browser** is now called 「選択ウィンドウ」 in Japanese, also in the heading of its section
  in the settings window (it was 「選ぶ窓」). Its button 「やめる」 is now 「キャンセル」, its list 「開く desktop」 is now
  「開くデスクトップ」, and the current desktop is marked 「現在」 instead of 「いま」.
- **Settings window.** The saved choice is now shown as 「前回: …」 (it was 「控え: …」), and the button next to it is
  「前回の選択を消去」 (it was 「控えを消す」). 「登録を外す」 is now 「登録を解除する」, 「無効」 is now
  「無効にする」, and 「スタートメニューと置き場所」 is now 「スタートメニューとファイルの場所」.
- **History window.** The button 「元の profile で開く」 is now 「元のプロファイルで開く」.
- **Command output in Japanese.** For example, `link-picker --settings check` now says
  「不一致: 現在は off、指定は on」 instead of 「違う: 今は off、欲しいのは on」. The output of `--json` and the exit
  codes are the same as before.
- **Japanese README.** Rewritten in the same words. Some of its headings have new names, so links to those sections
  need the new ones.

## 0.1.5 — 2026-12-28

Brings up the window that picks a browser with its Open button under the mouse cursor, so that one more click opens the
link.

- **Open button under the cursor.** When the browser and profile that come selected are the ones you want, click again
  where you clicked the link, and it opens. The window opens up and to the left of the cursor. Where there is no room
  for that, as toward the left and the top of the screen, link-picker moves the cursor onto the button instead.
- **A double click does not open the link before you choose.** As the window comes up, its buttons ignore the mouse for
  a moment (less than 0.5 seconds, with the default double-click speed of Windows). `Enter` and the other keys work at
  once.
- **New setting `open-button-at-cursor`** (`on` by default), also a check box in the settings window. With
  `link-picker --settings set open-button-at-cursor off`, the window comes up around the cursor as before, and
  link-picker never moves the cursor.
- **Settings window.** The section "Last choice" is now "Picker window" (in Japanese, 「前の選択」 is now 「選ぶ窓」), and
  holds the new check box, too.
- **Fixes.** Near the edge between two screens of different scales, the window no longer comes up in the size for the
  other screen. It also keeps its usual size when the app that opens the link asks for a maximized window.

## 0.1.4 — 2026-12-27

Updates the animated picker README SVGs and English/Japanese documentation to reflect the modernized picker popup UI.

- **Animated README SVGs.** Regenerated `docs/images/readme-1-pick.en.svg` and `docs/images/readme-1-pick.ja.svg`
  (and updated the `go tool make-readme-svgs` generator and source-drift checks) to depict the Windows 11 rounded
  frame, highlighted URL header pill, two-line profile cards with avatars and browser badges, `Now` / `いま` desktop
  badge, and keycap shortcut hints.
- **English and Japanese documentation.** Updated `README.md` and `README.ja.md` (including SVG alt text, usage
  descriptions, implementation notes, and a link to the modern picker UI design doc) to describe the theme-following
  picker UI and asynchronous profile icon decoding.

## 0.1.3 — 2026-12-27

Modernizes the link picker popup UI with Direct2D rendering, automatic OS theme following, and asynchronous
browser/profile icons, and migrates release/distribution scripts to pure Go tools.

- **Modern picker popup UI.** Rebuilt the picker popup with Windows 11 DWM rounded corners and a unified title bar
  plus Direct2D / DirectWrite custom rendering, featuring a color-coded URL header pill, two-line browser profile
  cards, current-desktop badges, custom scrollbars, keycap shortcut hints, and PerMonitorV2 DPI scaling while
  keeping full keyboard and mouse shortcut compatibility.
- **Automatic OS theme following.** Follows the Windows light/dark app theme (`AppsUseLightTheme`) at startup and
  updates live on system theme changes (`WM_SETTINGCHANGE`).
- **Asynchronous browser and profile icons.** Loads Chromium GAIA profile photos (circularly masked via WIC) and
  browser executable icons on a background worker thread, falling back immediately to theme-colored initial avatars
  with zero new external crates.
- **Developer tooling.** Replaced the shell/PowerShell release-notes and Windows zip scripts with pure Go
  standard-library tools (`go tool release-notes` and `go tool windows-dist`).

## 0.1.2 — 2026-12-22

Adds local link history, a history window, and an optional system tray icon with a global shortcut.

- **Local link history.** Records each opened URL with its timestamp, browser/profile, and virtual desktop locally in
  `%APPDATA%\link-picker\history.json` (up to `history-limit`, default 500 entries, with no network requests).
- **History window (`link-picker --history`).** A Win32 window to browse and filter saved links (`Ctrl+F` / `/`),
  reopen a link in any profile or desktop (`Enter` / double click) or immediately in its original profile on the
  current desktop (`Shift+Enter`), copy the URL (`Ctrl+C`), and delete entries (`Delete`).
- **System tray and global shortcut (`link-picker --tray`, `--tray-quit`).** Optional lightweight system tray icon
  with sign-in autostart (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) and a configurable global shortcut
  (default `Ctrl+Alt+H`) to open the history window on the current virtual desktop.
- **Settings and installer integration.** Added `history`, `history-limit`, `history-hotkey`, and `tray` settings
  (plus `open-history` and `clear-history` commands) to both the settings window and `link-picker --settings`, and
  updated `install` and `uninstall` to stop a running tray process safely (restarting it after `install` when enabled,
  and cleaning up the autostart entry on `uninstall`).

## 0.1.1 — 2026-12-22

Adds an application icon across the Windows executable, windows, MSI installer, and READMEs.

- **Application icon.** Embedded `icon.ico` into `link-picker.exe` (shown in Explorer, Start menu, taskbar, and
  Windows Default apps), attached it to the picker and settings windows, set `ARPPRODUCTICON` in the per-user MSI
  installer so it appears in Installed apps, and added the icon to `README.md` and `README.ja.md`.
- **Developer tooling.** Replaced the Python README SVG generator with a pure Go tool (`go tool make-readme-svgs`).

## 0.1.0 — 2026-12-15

The first release: link-picker for Windows 11 (x64), as a per-user MSI installer and a zip.

- **Asks where to open each link.** Made the default browser, link-picker shows a window at the cursor with the
  profiles of the Chromium-based browsers it knows (Google Chrome and Microsoft Edge with their channels, Brave,
  Vivaldi, Chromium), a row for each other browser, and the virtual desktops. The link opens in a window of that
  profile on the current desktop by default, or on the desktop you pick.
- **Settings.** A settings window (from the Start menu, or `link-picker` alone) and the same settings from the command
  line (`link-picker --settings list|get|set|check`, with `--json` and exit codes): the registration, the language
  (English, Japanese, or the display language of Windows), whether the last choice comes selected, the rows to show and
  their order, and the Start menu shortcut.
- **Per-user MSI installer (`link-picker-windows-x64.msi`).** It needs no administrator rights. It installs
  link-picker into `%LOCALAPPDATA%\Programs\link-picker` (or a folder you choose), registers it as a browser and adds
  it to the Start menu; a desktop shortcut and an entry in your `PATH` are optional parts. Choose them in the setup,
  later with **Modify** in Installed apps, or with `msiexec /i … /qn /norestart ADDLOCAL=…`. A newer MSI upgrades it
  and keeps the parts and the folder. It replaces a copy that `link-picker install` placed in the same folder.
  Uninstalling removes what it installed and keeps the settings and the saved choice (`%APPDATA%\link-picker`).
- **Zip (`link-picker-windows-x64.zip`).** The same files, for `link-picker.exe install`, which copies the exe to
  `%LOCALAPPDATA%\Programs\link-picker` and registers that copy; `link-picker uninstall` removes it all. Where the MSI
  installed link-picker, both commands refuse and leave the MSI's installation alone.
- Each asset has a `.sha256` file. Neither the exe nor the MSI is code-signed. The exe needs no Visual C++
  Redistributable.
