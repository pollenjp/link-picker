# link-picker

日本語版は [README.ja.md](README.ja.md) にあります。

> **Unofficial.** link-picker is an independent project. It is not made, endorsed or supported by Google, Microsoft or
> the makers of the other browsers it works with. Google Chrome is a trademark of Google LLC. Microsoft Edge and
> Windows are trademarks of the Microsoft group of companies. Other names may be trademarks of their respective owners.

link-picker is a small Windows app that asks, each time you click a link, which browser profile to open it in and on
which virtual desktop. Make it your default browser: its window comes up at the cursor, on the desktop you are on, and
by default the link opens on that desktop.

![Animation: on Desktop 2, a click on the link https://example.com/ in a chat app brings up link-picker's window at the cursor, on the same desktop. The left list, Browser and profile, holds the browser profiles (1 Google Chrome · Work, 2 Google Chrome · Personal, 3 Microsoft Edge · Testing); the right list, Desktop, the desktops, with This desktop (Desktop 2) first and selected. The down arrow key moves to Google Chrome · Personal and Enter opens the link: a Chrome window of the Personal profile opens in front, on Desktop 2. The strip under the screen shows Desktops 1 to 3, with Desktop 2 current all along, though Desktop 1 has a Chrome window of its own.](docs/images/readme-1-pick.en.svg)

- **Every profile.** It lists the profiles of the Chromium-based browsers it knows, read from each browser's
  `Local State` file: Google Chrome and Microsoft Edge (each with Beta, Dev and Canary), Brave (with Beta and Nightly),
  Vivaldi and Chromium. Other browsers get one row each.
- **This desktop by default.** It opens the link in a window of that profile on the current desktop, or in a new
  window there. Without link-picker, the default browser opens the link in the window you used last, maybe on another
  desktop, and Windows takes you there. (Other browsers get the URL alone, and choose the window themselves.)
- **Another desktop when you ask.** Pick another desktop, and it switches there before it opens the link.
- **Keys.** ↑↓, Tab, digits, Enter and Esc. The profile you used last comes selected, so Enter alone opens the link.
- **Settings.** A settings window, and the same settings from the command line: the registration, the language
  (English or Japanese), the rows to show and their order, and more.

## Requirements

- Windows 11, x64 (Windows 10 is untested)
- Browsers registered with Windows (under `StartMenuInternet`, as their installers do). The Chromium-based browsers it
  knows get a row per profile; other browsers, such as Firefox, get one row, and link-picker starts them with the URL
  alone.
- The texts of its windows and of its command line are in English or Japanese: the display language of Windows,
  unless you choose one in the [settings](#settings).

## Install

There is no release yet: releases, with SHA-256 checksums, will follow. Until then, take the exe that CI builds for
each push to `main`, the artifact `link-picker-windows-x64`. With the [GitHub CLI](https://cli.github.com/) (`gh`,
signed in with `gh auth login`), in PowerShell:

```powershell
$run = gh run list --repo pollenjp/link-picker --workflow ci --branch main --event push --status success --limit 1 --json databaseId --jq '.[0].databaseId'
gh run download $run --repo pollenjp/link-picker --name link-picker-windows-x64 --dir "$env:TEMP\link-picker-$run"
& "$env:TEMP\link-picker-$run\link-picker.exe" install | Out-String
```

`--event push` keeps out the runs of pull requests, whose exe nobody has reviewed yet. GitHub keeps artifacts for 90
days: if the newest one has expired, build the exe yourself.

Then, on the page of **Settings** that `install` opens (Default apps → Link Picker), choose Link Picker for **HTTP** and
**HTTPS**. Only you can change the default browser: Windows does not let apps do it, and link-picker does not try.

`install`

- copies the exe to `%LOCALAPPDATA%\Programs\link-picker\link-picker.exe`,
- registers that copy as a browser for your user only, with no administrator rights:
  `HKCU\Software\Clients\StartMenuInternet\LinkPicker`, `HKCU\Software\Classes\LinkPickerURL` and the value
  `LinkPicker` under `HKCU\Software\RegisteredApplications`,
- adds Link Picker to the Start menu (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk`), which opens
  the [settings](#settings) window,
- and opens `ms-settings:defaultapps?registeredAppUser=LinkPicker`.

link-picker is a GUI program, so PowerShell does not wait for it: add `| Out-String` to wait for it and to see what it
prints in order. The exe is not code-signed.

To build the exe yourself, see [Build](#build).

## Usage

### Pick a profile and a desktop

Click a link in an app. link-picker's window comes up at the cursor, in front, on the current desktop:

- the left list, Browser and profile, has a row for each profile: `Google Chrome · <profile's name>  <email>`, in the
  order and with the rows you chose in the [settings](#settings);
- the right list, Desktop, starts with This desktop, then the other desktops in the order of Task View.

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
- The IME is off in the window, so the digits always select rows.
- Links that an app opens in a browser of its own choosing (some parts of Windows and some apps open Microsoft Edge)
  do not go through the default browser, so they do not reach link-picker.

### Uninstall

```powershell
& "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe" uninstall | Out-String
```

It removes the registration, link-picker's Start menu shortcut, the settings and the saved choice
(`%APPDATA%\link-picker`) and the copy of the exe (`%LOCALAPPDATA%\Programs\link-picker`). Then choose your default
browser again in **Settings → Apps → Default apps**.

A running exe cannot delete itself, so the copy that runs `uninstall` first moves itself to
`%TEMP%\link-picker-uninstalled-<process ID>.exe`, and stays there until you delete it. So does the folder you
downloaded the artifact to.

### Commands

| Command | What it does |
| --- | --- |
| `link-picker <URL>` | shows the window for an `http` or `https` URL (Windows starts it as `link-picker --single-argument <URL>`) |
| `link-picker --list` | prints, and changes nothing: the browsers with their profiles, the desktops, the current desktop, and the browser windows with the profile and the desktop of each (not their titles). It prints the email addresses of signed-in profiles too: remove them before you share the output |
| `link-picker --settings …` | reads and changes the settings: see [Settings](#settings) |
| `link-picker install`, `link-picker uninstall` | see above |
| `link-picker --help`, `link-picker --version` | prints the usage, the version |
| `link-picker` | opens the settings window (so does a double click on the exe) |

## Settings

![Animation: link-picker's settings window, in English, with its sections Registration (registered with this exe; Link Picker is the default browser), Language, Last choice, Browsers and profiles (Google Chrome · Work, Google Chrome · Personal and Microsoft Edge · Testing, each with a check box) and Start menu and location. A click unchecks Microsoft Edge · Testing: the window that picks a browser no longer shows that row. Then the language box is set to 日本語, and every text of the window switches to Japanese at once.](docs/images/readme-2-settings.en.svg)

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
- **Last choice.** Whether the browser and profile you opened last come selected. **Forget** removes the saved choice.
- **Browsers and profiles.** Uncheck a row to leave it out of the window that picks a browser; **Up** and **Down**
  change the order. If every row is left out, that window shows them all.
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
| `link-picker --settings help` | prints the words and the settings |

| Setting | Values | Default | Kept in |
| --- | --- | --- | --- |
| `registered` | `on`, `off` | — | the registration under `HKCU` (see [Install](#install)), with this exe |
| `default-browser` | `on`, `off` (read only) | — | the defaults of Windows for `http` and `https` |
| `lang` | `en`, `ja`, `default` | `default` | `%APPDATA%\link-picker\settings.json` |
| `remember-last` | `on`, `off` | `on` | `settings.json` |
| `browser.<row>` | `on`, `off` | `on` | `settings.json` |
| `browser-order` | `<row>,<row>,…`, `default` | `default` | `settings.json` |
| `start-menu` | `on`, `off` | `off` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk` |

- A row is named after its browser and, when it has one, its profile's folder: `chrome/Default`, `edge/Profile 1`.
  The Chromium-based browsers link-picker knows have short names (`chrome`, `chrome-beta`, `chrome-dev`,
  `chrome-canary`, `edge` and its channels, `brave`, `brave-beta`, `brave-nightly`, `vivaldi`, `chromium`); the other
  browsers go by their key under `StartMenuInternet`. `list` prints every row.
- `browser-order` puts the rows it names first, in its order, and the others after them, in their usual order.
- `set` writes the settings of `settings.json` in one write, then the registration, then the shortcut. Run again, it
  changes nothing. It exits with 1 when something could not be done, and says why on its line.
- `default-browser` can only be read: only you can choose the default browser, in the default apps settings.
- `remember-last off` also stops link-picker from saving the choice.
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

- **Being a browser.** `install` registers link-picker the way browsers register: the capabilities under
  `StartMenuInternet` with URL associations for `http` and `https`, a ProgID and `RegisteredApplications`. You make
  it the default in Settings. As for Chrome and Edge, its command is `"<exe>" --single-argument %1`: link-picker reads
  the rest of the raw command line as one URL, so a URL with quotes cannot add arguments. It accepts `http` and `https`
  URLs only, and passes the URL to a Chromium-based browser after `--`.
- **Browsers and profiles.** The browsers come from `StartMenuInternet` (HKLM, its 32-bit view, and HKCU). The profiles
  of the Chromium-based browsers it knows come from `profile.info_cache` in the `Local State` file of their
  `User Data` folder.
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
[docs/superpowers/specs/2026-12-13-link-picker-design.md](docs/superpowers/specs/2026-12-13-link-picker-design.md) and,
for the settings, [docs/superpowers/specs/2026-12-14-settings-design.md](docs/superpowers/specs/2026-12-14-settings-design.md).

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

### Tests

```sh
nix develop "path:$PWD/nix" --command cargo test
nix develop "path:$PWD/nix" --command cargo clippy --all-targets --target x86_64-pc-windows-gnu -- -D warnings
```

`cargo test` runs the tests of the core (URLs, arguments, `Local State`, the IDs of desktops, AppUserModelIDs, the
browser's arguments, the registry values, the window's rows, the settings and their command line, with a fake system)
on any OS. On Windows, it also runs `tests/settings.rs`, which starts the built exe with `APPDATA` and `LOCALAPPDATA`
pointed at a temporary folder and `LINK_PICKER_TEST_REGISTRY` at a temporary key under `HKCU`, so that the real
registration, settings and Start menu are left alone; its test of the settings window runs only where `CI` is set.

### The README's images

`docs/images/make_readme_svgs.py` (Python, standard library only) makes the animations above, in English and Japanese.
Change the script, not the SVGs:

```sh
python3 docs/images/make_readme_svgs.py          # writes the SVGs
python3 docs/images/make_readme_svgs.py --check  # compares them instead (CI)
```

### Dependencies

- `Cargo.lock` takes only versions of crates published at least 7 days before. Downgrade a crate that is too new with
  `cargo update -p <crate> --precise <version>`.
- `nix/flake.lock` is updated with `nix run 'github:pollenjp/dotfiles?dir=nix#flake-lock-age' -- update nix`, which
  picks revisions published at least 7 days before (not with a bare `nix flake update`). CI checks it.

### CI

GitHub Actions, on GitHub-hosted runners only:

- `ci`: on `windows-latest`, `cargo fmt --check`, clippy, the tests (with those of the built exe and of the settings
  window) and the MSVC release build, uploaded as the artifact `link-picker-windows-x64`; on `ubuntu-latest`, the age of `nix/flake.lock`, and the tests and the GNU cross
  build in the devShell. Changes to documents alone do not run it.
- `readme-images`: the README's SVGs and their alt texts match the script.

## License

[MIT](LICENSE)
