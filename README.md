# link-picker

リンクを開くときに、開くブラウザ・profile と仮想デスクトップ (以下 desktop) を選ぶ Windows アプリ。

- **困りごと**
  - 既定のブラウザは、最後に使った窓にリンクを開くので、別の desktop の窓へ移ってしまうことがある
  - 開く profile も選べない
- **link-picker がすること**
  - 既定のブラウザとして登録しておくと、リンクを押したときに選ぶ窓を手前に出す
  - 選んだ profile の窓が今の desktop にあればそこに、無ければ今の desktop に新しい窓を開く
  - ほかの desktop を選べば、その desktop へ移ってから開く
- 対象は Chromium 系 (Chrome・Edge とその版・Brave・Vivaldi・Chromium) で、ほかのブラウザは profile なしで開く

設計は [docs/superpowers/specs/2026-12-13-link-picker-design.md](docs/superpowers/specs/2026-12-13-link-picker-design.md)。

## 使い方

### 置く

1. exe を手に入れる (下の「exe の取り方」)
2. PowerShell で `.\link-picker.exe install | Out-String` を打つ
3. 開いた「既定のアプリ」の画面で Link Picker を選び、http と https の既定にする

- **install がすること**
  - exe を `%LOCALAPPDATA%\Programs\link-picker\link-picker.exe` に写す
  - HKCU に自分をブラウザとして登録する (`Software\Clients\StartMenuInternet\LinkPicker`・`Software\Classes\LinkPickerURL`・`Software\RegisteredApplications`)
  - 既定のアプリの画面 (`ms-settings:defaultapps?registeredAppUser=LinkPicker`) を開く
- 既定のブラウザに選ぶのはユーザー (Windows はアプリに既定を切り替えさせない)
- GUI の exe なので、PowerShell で出力を見るには `| Out-String` を付ける

### 選ぶ

リンクを押すと、カーソルのある画面に選ぶ窓が出る。

| キー | 動き |
| --- | --- |
| ↑↓ | 行を選ぶ |
| Tab・←→ | ブラウザの列と desktop の列を移る |
| 数字 | ブラウザの列は行の頭の番号、desktop の列は desktop の番号の行を選ぶ |
| Enter・ダブルクリック | 開く |
| Esc | やめる |

- 初めは前に選んだ profile と「この desktop」を選んであり、Enter だけで開ける
- 前に選んだものは `%APPDATA%\link-picker\state.json` に控える

### 外す

1. PowerShell で `& "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe" uninstall | Out-String` を打つ
2. 既定のブラウザを元のブラウザに戻す (設定 → アプリ → 既定のアプリ)

- uninstall は、登録と控え (`%APPDATA%\link-picker`) と置いた exe (`%LOCALAPPDATA%\Programs\link-picker`) を消す

### 一覧 (読むだけ)

`.\link-picker.exe --list | Out-String` で、見つけたブラウザ・profile・desktop・今の desktop・ブラウザの窓 (どの profile・どの desktop か) を出す。

## exe の取り方

- **CI の artifact**
  - GitHub Actions の `ci` の run の artifact `link-picker-windows-x64` に、MSVC で作った exe が入っている
  - `gh run download <run の id> --repo pollenjp/link-picker --name link-picker-windows-x64` で落とせる
- **手元の WSL で作る**
  - `nix develop path:$PWD/nix --command cargo build --release --target x86_64-pc-windows-gnu` (repo の root で打つ)
  - exe は `target/x86_64-pc-windows-gnu/release/link-picker.exe`
- **Windows で作る**
  - rustup と VS Build Tools (VC tools) があれば `cargo build --release` (版は `rust-toolchain.toml` から rustup が入れる)
  - exe は `target\release\link-picker.exe`

## 開発

- **作る道具**
  - 手元の WSL は `nix/` の flake の devShell (rust-overlay の Rust と nixpkgs の mingw-w64) を使う
  - flake は `path:` で読む (`nix develop path:$PWD/nix`)
  - Rust の版は `rust-toolchain.toml` と `nix/flake.nix` でそろえる
- **試験**
  - `nix develop path:$PWD/nix --command cargo test` で、Windows に依らない芯 (`src/` の直下) の試験を Linux で流す
  - Windows の呼び出し (`src/win/`) は、Windows 向けの build と clippy (`--target x86_64-pc-windows-gnu`) と CI で確かめる
- **依存の版**
  - crate は公開から 7 日を過ぎた版だけを Cargo.lock に置く (新しすぎる版は `cargo update -p <crate> --precise <版>` で下げる)
  - `nix/flake.lock` は `nix run 'github:pollenjp/dotfiles?dir=nix#flake-lock-age' -- update nix` で上げる (素の `nix flake update` は使わない)
- **CI**
  - `windows-latest` で fmt・clippy・test・MSVC の release build をし、exe を artifact に上げる
  - Linux の job で flake.lock の猶予と、devShell の test と GNU の cross build を見る
  - Linux の job は、repo の変数 `RUNS_ON_LINUX` があれば self-hosted runner で流れる
