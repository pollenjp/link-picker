# <img src="docs/images/icon.svg" alt="" width="56" height="56" align="absmiddle"> link-picker

日本語版は [README.ja.md](README.ja.md) にあります。

> **Unofficial.** link-picker is an independent project. It is not made, endorsed or supported by Google, Microsoft or
> the makers of the other browsers it works with. Google Chrome is a trademark of Google LLC. Microsoft Edge and
> Windows are trademarks of the Microsoft group of companies. Other names may be trademarks of their respective owners.

link-picker is a small Windows app that asks, each time you click a link, which browser profile to open it in and on
which virtual desktop. Make it your default browser: its window comes up on the desktop you are on, with its Open button
under the cursor, and by default the link opens on that desktop.

![Animation: on Desktop 2, a click on the link https://example.com/ in a chat app brings up link-picker's window on the same desktop, with its Open button under the cursor and the URL at the top. The left list, Browser and profile, holds profile cards with rounded avatars and browser badges (1 Work in Google Chrome, 2 Personal in Google Chrome, 3 Testing in Microsoft Edge); the right list, Desktop, holds desktop cards with Desktop 2 marked Now first and selected. The down arrow key moves to Personal (Google Chrome), and Enter, or another click on the spot, opens the link: a Chrome window of the Personal profile opens in front, on Desktop 2. The strip under the screen shows Desktops 1 to 3, with Desktop 2 current all along, though Desktop 1 has a Chrome window of its own.](docs/images/readme-1-pick.en.svg)

- **Every profile.** It lists the profiles of the Chromium-based browsers it knows, read from each browser's
  `Local State` file: Google Chrome and Microsoft Edge (each with Beta, Dev and Canary), Brave (with Beta and Nightly),
  Vivaldi and Chromium. Other browsers get one row each.
- **Modern Windows 11 picker UI.** The picker window follows Windows dark and light themes automatically, highlights
  the URL's domain, and shows each profile's avatar (its signed-in profile picture or theme-colored initial) with a
  browser badge.
- **This desktop by default.** It opens the link in a window of that profile on the current desktop, or in a new
  window there. Without link-picker, the default browser opens the link in the window you used last, maybe on another
  desktop, and Windows takes you there. (Other browsers get the URL alone, and choose the window themselves.)
- **Another desktop when you ask.** Pick another desktop, and it switches there before it opens the link.
- **Keys.** ↑↓, Tab, digits, Enter and Esc. The profile you used last comes selected, so Enter alone opens the link.
- **Or one more click.** The Open button comes up under the cursor, so with the mouse alone, a second click on the spot
  opens the link.
- **History and system tray.** Every link you open is saved locally to `%APPDATA%\link-picker\history.json` (no network requests). Open the history window any time (`link-picker --history`), or keep link-picker in the system tray (`tray=on`) and press `Ctrl+Alt+H` to reopen a recent link in another profile/desktop (`Enter`) or in its original profile (`Shift+Enter`).
- **Settings.** A settings window, and the same settings from the command line: the registration, the language
  (English or Japanese), the rows to show and their order, history and tray options, and more.
- **An installer.** A per-user MSI, with no administrator rights, or a zip, with their SHA-256 checksums.

## Requirements

- Windows 11, x64 (Windows 10 is untested)
- Browsers registered with Windows (under `StartMenuInternet`, as their installers do). The Chromium-based browsers it
  knows get a row per profile; other browsers, such as Firefox, get one row, and link-picker starts them with the URL
  alone.
- The texts of its windows and of its command line are in English or Japanese: the display language of Windows,
  unless you choose one in the [settings](#settings).

## Install

Take the installer, `link-picker-windows-x64.msi`, or the zip, `link-picker-windows-x64.zip`, from the
[latest release](https://github.com/pollenjp/link-picker/releases/latest), with its `.sha256` file. With the
[GitHub CLI](https://cli.github.com/) (`gh`, signed in with `gh auth login`), in PowerShell:

```powershell
gh release download --repo pollenjp/link-picker --pattern 'link-picker-windows-x64.msi*' --dir "$env:TEMP\link-picker"
cd "$env:TEMP\link-picker"
```

For the zip, write `link-picker-windows-x64.zip*` instead, and its name below. Check the file against its SHA-256 before
you open it, and stop if they differ:

```powershell
$f = 'link-picker-windows-x64.msi'
$want = (Get-Content "$f.sha256" -Raw).Split(' ')[0]
if ((Get-FileHash $f -Algorithm SHA256).Hash -ne $want) { throw "SHA-256 differs: $f" }
```

On Linux or WSL, `sha256sum -c link-picker-windows-x64.msi.sha256` does the same.

Neither the MSI nor the exe is code-signed. SmartScreen may stop the MSI when you open it ("Windows protected your PC":
**More info**, then **Run anyway**), and where Smart App Control is on, Windows may not run it at all.

### With the installer (MSI)

Open `link-picker-windows-x64.msi` and choose the parts. It installs for your user only, with no administrator rights,
into `%LOCALAPPDATA%\Programs\link-picker` (or a folder you choose).

| Part (name for `ADDLOCAL`) | Default | What it does |
| --- | --- | --- |
| Link Picker (`Core`) | always | `link-picker.exe`, the READMEs and the license |
| Register as a browser (`Registration`) | on | registers link-picker for your user, with the keys that `install` writes ([below](#with-the-zip)) |
| Start menu shortcut (`StartMenuShortcut`) | on | Link Picker in the Start menu, which opens the [settings](#settings) window |
| Desktop shortcut (`DesktopShortcut`) | off | the same shortcut on the desktop |
| Add to PATH (`UserPath`) | off | the folder in your user `PATH`, for `link-picker --settings` in a terminal |

Then make it your default browser: open Link Picker from the Start menu, click **Open default apps settings**, and
choose Link Picker for **HTTP** and **HTTPS** there. Only you can change the default browser: Windows does not let apps
do it, and link-picker does not try.

- **Silently.** `msiexec /i link-picker-windows-x64.msi /qn /norestart` installs the default parts. Add
  `ADDLOCAL=Core,Registration,StartMenuShortcut,UserPath` (for example) to choose them, and
  `INSTALLFOLDER=<folder>` for another folder. In PowerShell,
  `Start-Process msiexec.exe -ArgumentList '/i link-picker-windows-x64.msi /qn /norestart' -Wait -PassThru` waits for it
  and gives its exit code: 0, or 3010 when a restart finishes it (a link-picker window held the exe). Without
  `/norestart`, a silent install that needs a restart restarts the PC.
- **Updates.** Run the MSI of a newer version: it replaces the installed one, and keeps the parts you chose and the
  folder. Close the settings window first.
- **Parts.** Change them with **Modify** in **Settings → Apps → Installed apps** (Link Picker), or with the MSI you
  installed: `msiexec /i link-picker-windows-x64.msi /qn /norestart ADDLOCAL=<parts to add> REMOVE=<parts to remove>`.
  The MSI of a newer version updates link-picker instead, and then `ADDLOCAL` installs only the parts it names: name
  every part you want to keep.
- **Together with `install`.** With the MSI installed, `link-picker install` and `link-picker uninstall` refuse and
  change nothing: the MSI installs, updates and removes link-picker. The MSI takes over what `link-picker install` put
  in place before: the same folder, the same registration and the same shortcut. If you choose another folder for the
  MSI, delete the old copy in `%LOCALAPPDATA%\Programs\link-picker` by hand.
- **Together with the settings.** The MSI restores the parts you chose when it repairs or updates link-picker, and
  removes them when it uninstalls it. If you turn on, in the settings, the registration, the Start menu shortcut or the
  system tray autostart (`tray`) outside the MSI, the MSI does not know of it: turn it off in the settings before you
  uninstall, or add the part with **Modify**.

### With the zip

Unblock the zip, extract it, and run `install`:

```powershell
Unblock-File .\link-picker-windows-x64.zip
Expand-Archive .\link-picker-windows-x64.zip -DestinationPath .
& .\link-picker-windows-x64\link-picker.exe install | Out-String
```

Then, on the page of **Settings** that `install` opens (Default apps → Link Picker), choose Link Picker for **HTTP** and
**HTTPS**.

`install`

- copies the exe to `%LOCALAPPDATA%\Programs\link-picker\link-picker.exe`,
- registers that copy as a browser for your user only, with no administrator rights:
  `HKCU\Software\Clients\StartMenuInternet\LinkPicker`, `HKCU\Software\Classes\LinkPickerURL` and the value
  `LinkPicker` under `HKCU\Software\RegisteredApplications`,
- adds Link Picker to the Start menu (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk`), which opens
  the [settings](#settings) window,
- and opens `ms-settings:defaultapps?registeredAppUser=LinkPicker`.

link-picker is a GUI program, so PowerShell does not wait for it: add `| Out-String` to wait for it and to see what it
prints in order.

To build the exe yourself, see [Build](#build).

## Usage

### Pick a profile and a desktop

Click a link in an app. link-picker's window comes up in front, on the current desktop, with its Open button under the
cursor, matching your Windows dark or light theme and highlighting the URL's domain at the top:

- the left list, Browser and profile, shows a two-line card for each profile — its profile picture (or theme-colored
  initial) with a browser badge, the profile name on the first line, and `<email> · <browser>` (or `<browser>`) on the
  second — in the order and with the rows you chose in the [settings](#settings);
- the right list, Desktop, puts the current desktop first (marked `Now`), followed by the other desktops in the order
  of Task View.

| Key | What it does |
| --- | --- |
| ↑ ↓ | selects a row |
| Tab, ← → | moves to the other list |
| 1 to 9 | selects, in the browser list, the row of that number; in the desktop list, that desktop (the Nth in Task View) |
| Enter, a double click | opens the link |
| Esc | closes the window and opens nothing |

- The browser and profile of the last link you opened, and this desktop, come selected. link-picker keeps that browser
  and profile (not the desktop) in `%APPDATA%\link-picker\state.json` each time it opens a link, unless you turn
  `remember-last` off in the settings.
- The cursor is on **Open**: when what comes selected is what you want, click again where you clicked the link. The
  window opens up and to the left of the cursor. Where there is no room for that, as toward the left and the top of the
  screen, link-picker moves the cursor onto the button instead. With `open-button-at-cursor` off in the settings, the
  window comes up around the cursor, and link-picker never moves the cursor.
- A double click on a link does not open it before you choose: as the window comes up, its buttons ignore the mouse for
  a moment (less than 0.5 seconds, with the default double-click speed of Windows). The keys work at once.
- The IME is off in the window, so the digits always select rows.
- Links that an app opens in a browser of its own choosing (some parts of Windows and some apps open Microsoft Edge)
  do not go through the default browser, so they do not reach link-picker.

### Link history and system tray

Every time link-picker opens a link, it records the URL, timestamp, browser/profile and desktop locally in
`%APPDATA%\link-picker\history.json` (up to `history-limit`, default 500 entries; turn off with `history=off`).

Open the history window with `link-picker --history`, from the settings window (**Open history**), or from the system
tray:

- Turn on **Keep in the system tray (start at sign-in)** in the settings window (or `link-picker --settings set tray on`)
  to keep a lightweight tray icon running (`link-picker --tray`) and start it at sign-in.
- Click the tray icon or press the global shortcut (default `Ctrl+Alt+H`, configurable via `history-hotkey`) to open
  the history window on your current virtual desktop.
- Right-click the tray icon to open history, open settings, or quit the tray process.

| Key in the history window | What it does |
| --- | --- |
| ↑ ↓ | selects a history entry (in the filter box, ↓ moves to the list) |
| Enter, a double click | **Pick & reopen**: opens the picker window to reopen the URL in any profile or desktop |
| Shift+Enter | **Original profile**: reopens the URL immediately in its original browser profile on the current desktop (falls back to the picker if that profile is no longer installed) |
| Ctrl+C | copies the selected URL to the clipboard |
| Ctrl+F, `/` | focuses the filter box (case-insensitive substring match on URL, browser/profile and desktop) |
| Delete | deletes the selected entry from history |
| Esc | clears the filter if non-empty, otherwise closes the window |

### Uninstall

**Installed with the MSI.** Uninstall Link Picker in **Settings → Apps → Installed apps**, or with
`msiexec /x link-picker-windows-x64.msi /qn /norestart` and the MSI you installed. It removes the files, the registration, its
shortcuts and its `PATH` entry, and keeps the settings and the saved choice (`%APPDATA%\link-picker`), for when you
install link-picker again. Delete that folder by hand if you do not.

**Installed with `install`.** Run `uninstall`:

```powershell
& "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe" uninstall | Out-String
```

It removes the registration, link-picker's Start menu shortcut, the settings and the saved choice
(`%APPDATA%\link-picker`) and the copy of the exe (`%LOCALAPPDATA%\Programs\link-picker`). A running exe cannot delete
itself, so the copy that runs `uninstall` first moves itself to `%TEMP%\link-picker-uninstalled-<process ID>.exe`, and
stays there until you delete it. So does the folder you extracted the zip to.

Then choose your default browser again in **Settings → Apps → Default apps**.

### Commands

| Command | What it does |
| --- | --- |
| `link-picker <URL>` | shows the window for an `http` or `https` URL (Windows starts it as `link-picker --single-argument <URL>`) |
| `link-picker --history` | opens the link history window (`history` also works) |
| `link-picker --tray` | starts the system tray icon and global shortcut |
| `link-picker --tray-quit` | stops the running system tray instance |
| `link-picker --list` | prints, and changes nothing: the browsers with their profiles, the desktops, the current desktop, and the browser windows with the profile and the desktop of each (not their titles). It prints the email addresses of signed-in profiles too: remove them before you share the output |
| `link-picker --settings …` | reads and changes the settings: see [Settings](#settings) |
| `link-picker install`, `link-picker uninstall` | install and uninstall without the MSI: see [Install](#with-the-zip) and [Uninstall](#uninstall). With the MSI installed, they refuse |
| `link-picker --help`, `link-picker --version` | prints the usage, the version |
| `link-picker` | opens the settings window (so does a double click on the exe) |

## Settings

![Animation: link-picker's settings window, in English, with its sections Registration (registered with this exe; Link Picker is the default browser), Language, Picker window (select the browser and profile opened last; show the window with the mouse pointer on its Open button), Browsers and profiles (Google Chrome · Work, Google Chrome · Personal and Microsoft Edge · Testing, each with a check box), History and system tray, and Start menu and location. A click unchecks Microsoft Edge · Testing: the window that picks a browser no longer shows that row. Then the language box is set to 日本語, and every text of the window switches to Japanese at once.](docs/images/readme-2-settings.en.svg)

Open the settings window from the Start menu (Link Picker), with a double click on `link-picker.exe`, or with
`link-picker --settings`. There is one per logon session: opening it again brings it to the front. A change applies
at once, and the window reads everything again when it comes to the front, so changes made from the command line show
up there too.

- **Registration.** Whether link-picker is registered as a browser, with this exe, and whether it is the default for
  `http` and `https`. **Open default apps settings** opens Link Picker's page in Settings, where you make it the
  default. **Register again** and **Unregister** write and remove the registration, as `install` and `uninstall` do,
  without copying or removing the exe.
- **Language.** English, 日本語, or the display language of Windows (the default). The windows and the command line
  switch at once.
- **Picker window.** Whether the browser and profile you opened last come selected (**Forget** removes the saved
  choice), and whether the window comes up with the mouse pointer on its Open button.
- **Browsers and profiles.** Uncheck a row to leave it out of the window that picks a browser; **Up** and **Down**
  change the order. If every row is left out, that window shows them all.
- **History and system tray.** Turn on system tray autostart (`tray`), toggle history recording (`history`), edit or
  disable the global shortcut (`history-hotkey`), adjust the maximum number of saved entries (`history-limit`), and open
  or clear the saved history.
- **Start menu and location.** The Start menu shortcut to this window, the version, and the folder of the exe.

### From the command line

`link-picker --settings` has the same settings, for scripts:

| Command | What it does |
| --- | --- |
| `link-picker --settings list [--json]` | prints every setting: its value now, its default, how it is |
| `link-picker --settings get <name> [--json]` | prints the value of one setting now |
| `link-picker --settings set <name> <value>`, `… set <name>=<value> …` | makes it so |
| `link-picker --settings check <name>=<value> … [--json]` | compares: exit code 0 when all are the same, 1 when one differs, 2 for a mistake or a value it cannot read |
| `link-picker --settings forget-last` | forgets the saved choice |
| `link-picker --settings open-default-apps`, `… open-folder` | opens Link Picker's page in the default apps settings, the folder of the exe |
| `link-picker --settings open-history`, `… clear-history` | opens the history window, removes all saved history entries |
| `link-picker --settings help` | prints the words and the settings |

| Setting | Values | Default | Kept in |
| --- | --- | --- | --- |
| `registered` | `on`, `off` | — | the registration under `HKCU` (see [Install](#install)), with this exe |
| `default-browser` | `on`, `off` (read only) | — | the defaults of Windows for `http` and `https` |
| `lang` | `en`, `ja`, `default` | `default` | `%APPDATA%\link-picker\settings.json` |
| `remember-last` | `on`, `off` | `on` | `settings.json` |
| `open-button-at-cursor` | `on`, `off` | `on` | `settings.json` |
| `history` | `on`, `off`, `default` | `on` | `settings.json` |
| `history-limit` | `1` to `10000`, `default` | `500` | `settings.json` |
| `history-hotkey` | `<keys>` (e.g. `Ctrl+Alt+H`), `off`, `default` | `Ctrl+Alt+H` | `settings.json` |
| `browser.<row>` | `on`, `off` | `on` | `settings.json` |
| `browser-order` | `<row>,<row>,…`, `default` | `default` | `settings.json` |
| `start-menu` | `on`, `off` | `off` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk` |
| `tray` | `on`, `off` | `off` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`LinkPicker`) and the tray process |

- A row is named after its browser and, when it has one, its profile's folder: `chrome/Default`, `edge/Profile 1`.
  The Chromium-based browsers link-picker knows have short names (`chrome`, `chrome-beta`, `chrome-dev`,
  `chrome-canary`, `edge` and its channels, `brave`, `brave-beta`, `brave-nightly`, `vivaldi`, `chromium`); the other
  browsers go by their key under `StartMenuInternet`. `list` prints every row.
- `browser-order` puts the rows it names first, in its order, and the others after them, in their usual order.
- `set` writes the settings of `settings.json` in one write, then the registration, then the shortcut. Run again, it
  changes nothing. It exits with 1 when something could not be done, and says why on its line.
- `default-browser` can only be read: only you can choose the default browser, in the default apps settings.
- `remember-last off` also stops link-picker from saving the choice.
- With `open-button-at-cursor` on, the window that picks a browser comes up with its Open button under the cursor. Off,
  it comes up around the cursor.
- `settings.json` keeps the fields it does not know, and a value link-picker does not take counts as the default.
- The command line follows `lang` too. The names, the values and the JSON are the same in both languages.

For example, in PowerShell:

```powershell
$lp = "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe"
& $lp --settings check registered=on default-browser=on | Out-String
& $lp --settings set lang=en "browser.edge/Default=off" | Out-String
```

## How it works

link-picker uses public, documented Windows APIs only. It does not use the undocumented interfaces of virtual desktops
(such as `IVirtualDesktopManagerInternal`), whose IDs change from one Windows build to the next.

- **Being a browser.** `install` and the MSI register link-picker the way browsers register: the capabilities under
  `StartMenuInternet` with URL associations for `http` and `https`, a ProgID and `RegisteredApplications`. You make
  it the default in Settings. As for Chrome and Edge, its command is `"<exe>" --single-argument %1`: link-picker reads
  the rest of the raw command line as one URL, so a URL with quotes cannot add arguments. It accepts `http` and `https`
  URLs only, and passes the URL to a Chromium-based browser after `--`.
- **Browsers and profiles.** The browsers come from `StartMenuInternet` (HKLM, its 32-bit view, and HKCU). The profiles
  of the Chromium-based browsers it knows come from `profile.info_cache` in the `Local State` file of their
  `User Data` folder, including each profile's picture file and theme color.
- **Picker window.** Rendered with Win32, Windows 11 DWM attributes, Direct2D, DirectWrite and WIC, following Windows'
  `AppsUseLightTheme` setting automatically. Profile pictures and browser executable icons are decoded asynchronously
  on a background thread so the popup appears immediately with fallback avatars.
- **Under the cursor.** link-picker places its window so that the Open button is at the cursor, and keeps the window
  inside the work area of that screen. The window reaches up and to the left from the button, so toward the left and
  the top of the screen it does not fit that way, and link-picker then moves the cursor onto the button
  (`SetCursorPos`). The second press of a double click comes within the double-click time of Windows
  (`GetDoubleClickTime`, 0.5 seconds by default) of the first. So the buttons ignore the mouse for that time from the
  click on the link (for its time, link-picker takes the last input before it started), and for at least half of it once
  the window is up.
- **Desktops.** Their order and names come from the registry values that Explorer keeps under
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops`. These are not a documented interface and
  may change. The current desktop is the registry value `CurrentVirtualDesktop`, checked against the desktop of
  link-picker's own window (`IVirtualDesktopManager::GetWindowDesktopId`).
- **This desktop.** For the Chromium-based browsers it knows, link-picker lists the top-level windows of the chosen
  browser's exe and tells the profile of each window by its AppUserModelID (`SHGetPropertyStoreForWindow`): `Chrome.UserData.Profile1`, for example, is the profile
  folder `Profile 1`. If a window of that profile is on the current desktop (`IVirtualDesktopManager`), link-picker
  brings it to the front, restoring it if minimized, and starts the browser with
  `--profile-directory=<folder> -- <URL>`: the browser opens a tab in that window. If there is none, or it does not
  come to the front within half a second, link-picker adds `--new-window`, and the new window opens on the current
  desktop. For other browsers, it brings a window of that browser on the current desktop to the front, if there is
  one, and starts the browser with the URL alone.
- **Another desktop.** `MoveWindowToDesktop` moves only windows of one's own process. So link-picker moves its own
  window, made transparent, to that desktop and brings it to the front, and Windows switches to the desktop of the
  window in front. If that has not happened within a second, link-picker presses Ctrl+Win+← or → (`SendInput`) as many
  times as needed. Then it opens the link as above.
- **In front.** Windows lets a program bring its window to the front only in some cases. link-picker's window comes up
  topmost. After starting the browser, link-picker waits, up to 5 seconds, until the browser's window comes to the
  front or the process it started ends (having handed the URL to the browser that was already running).

The design notes (in Japanese) are in
[docs/superpowers/specs/2026-12-13-link-picker-design.md](docs/superpowers/specs/2026-12-13-link-picker-design.md),
[docs/superpowers/specs/2026-12-14-settings-design.md](docs/superpowers/specs/2026-12-14-settings-design.md) (settings),
[docs/superpowers/specs/2026-12-15-installer-design.md](docs/superpowers/specs/2026-12-15-installer-design.md) (installer and releases),
[docs/superpowers/specs/2026-12-22-history-tray-design.md](docs/superpowers/specs/2026-12-22-history-tray-design.md) (history and system tray),
[docs/superpowers/specs/2026-12-26-modern-picker-ui-design.md](docs/superpowers/specs/2026-12-26-modern-picker-ui-design.md) (modern picker UI and profile icons), and
[docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md](docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md) (the Open button under the cursor).

## Build

One Rust crate: the core that does not depend on Windows in `src/` (its tests run on Linux too), and the calls to
Win32 in `src/win/` (with the `windows` crate).

- **On Windows (MSVC).** With rustup and the Visual Studio Build Tools (the C++ tools), `cargo build --release`.
  rustup installs the toolchain of `rust-toolchain.toml`. The exe is `target\release\link-picker.exe`.
- **On Linux or WSL (a cross build with Nix).** The flake in `nix/` has a devShell with Rust and MinGW-w64. In the root
  of the repository:

  ```sh
  nix develop "path:$PWD/nix" --command cargo build --release --target x86_64-pc-windows-gnu
  ```

  The exe is `target/x86_64-pc-windows-gnu/release/link-picker.exe`. `path:` reads `nix/` only, so the repository is
  not copied into the Nix store.

### The zip and the MSI

With Go (pinned in `mise.toml`), and on Windows with PowerShell 7 and [WiX Toolset v3.14](https://github.com/wixtoolset/wix3/releases) for the MSI:

```powershell
go tool windows-dist --exe target\release\link-picker.exe --out dist
.github\scripts\windows-msi.ps1 -Zip dist\link-picker-windows-x64.zip -Out dist
```

`go tool windows-dist` (`cmd/windows-dist`, Go standard library only) checks that the exe is of the version in
`Cargo.toml` and makes the zip. `windows-msi.ps1` makes the MSI, from `installer/windows/link-picker.wxs`, out of the
zip, so that both hold the same files. Each writes a `.sha256` file. CI runs them on GitHub's `windows-2025` runners,
which have WiX.

### Tests

```sh
nix develop "path:$PWD/nix" --command cargo test
nix develop "path:$PWD/nix" --command cargo clippy --all-targets --target x86_64-pc-windows-gnu -- -D warnings
```

`cargo test` runs the tests of the core (URLs, arguments, `Local State`, the IDs of desktops, AppUserModelIDs, the
browser's arguments, the registry values, the window's rows and its place on the screen, the settings and their command
line, with a fake system)
on any OS. On Windows, it also runs `tests/settings.rs`, which starts the built exe with `APPDATA` and `LOCALAPPDATA`
pointed at a temporary folder and `LINK_PICKER_TEST_REGISTRY` at a temporary key under `HKCU`, so that the real
registration, settings and Start menu are left alone; its tests of the settings window run only where `CI` is set.
`tests/picker.rs` brings up the picker window, moves the mouse and clicks, with a stand-in for the browser, so it runs
only where `CI` is set too.

`tests/installer.rs` checks the MSI's source on any OS: that it registers link-picker with the values that `install`
writes, places the same Start menu shortcut, installs for the user only, keeps its UpgradeCode, and runs no code of its
own. `tests/windows/msi-install.test.ps1` installs, modifies, upgrades and uninstalls the MSI for the current user, so
it runs only where `CI` is set (GitHub's runners). `go test ./...` tests the Go release and SVG tools (`release-notes`,
`windows-dist`, and `make-readme-svgs`).

### The README's images

`go tool make-readme-svgs` (`cmd/make-readme-svgs`, Go standard library only) makes the animations above, in English
and Japanese. Change the Go code under `internal/readmesvg/`, not the SVGs:

```sh
go tool make-readme-svgs          # writes the SVGs
go tool make-readme-svgs --check  # compares them instead (CI)
```

### Dependencies

- `Cargo.lock` takes only versions of crates published at least 7 days before. Downgrade a crate that is too new with
  `cargo update -p <crate> --precise <version>`.
- `mise.toml` / `mise.lock` pins the Go toolchain and linters with `minimum_release_age = "7d"`.
- `nix/flake.lock` is updated with `nix run 'github:pollenjp/dotfiles?dir=nix#flake-lock-age' -- update nix`, which
  picks revisions published at least 7 days before (not with a bare `nix flake update`). CI checks it.

### Releases

1. Set the version in `Cargo.toml`, and add its section, `## <version> — <date>`, to `CHANGELOG.md`.
2. Push a tag `v<version>-rc.1`. The `release` workflow builds and tests the zip and the MSI, and makes a draft
   release, marked as a pre-release, whose notes are the section of `CHANGELOG.md`. Look at it, then delete the draft
   and the tag (`gh release delete v<version>-rc.1 --cleanup-tag --yes`, and `git tag -d v<version>-rc.1`).
3. Push the tag `v<version>`, look at its draft release, and publish it.

The workflow stops before it builds anything unless the tag, the version in `Cargo.toml` and the section of
`CHANGELOG.md` agree.

### CI

GitHub Actions, on GitHub-hosted runners only:

- `ci`: on `windows-2025`, `cargo fmt --check`, clippy, the tests (with those of the built exe and of its windows) and
  the MSVC release build; then the zip and the MSI, which it installs, modifies, upgrades and uninstalls
  for the runner's user, uploaded with their `.sha256` files as the artifact `link-picker-windows-x64`. On
  `ubuntu-latest`, the age of `nix/flake.lock`, and the tests and the GNU cross build in the devShell. Changes to
  documents alone do not run it.
- `readme-images`: the README's SVGs and their alt texts match the script.
- `release-notes`: the notes of a release can be made by `go tool release-notes` for the version in `Cargo.toml` (when
  `CHANGELOG.md`, `Cargo.toml` or the tool change).
- `release`: on a `v*` tag, the draft release (see [Releases](#releases)).

## License

[MIT](LICENSE)
