# Changelog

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
