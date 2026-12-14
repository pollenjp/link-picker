# link-picker 設計

リンクを開くときに、開くブラウザ・profile と仮想デスクトップ (以下 desktop) を選ぶ Windows アプリ。

この文書は、ユーザーが承認した設計の書き写しと、実装で細部を決めたことをまとめる。

## 困りごと

- **今の動き**
  - app A が desktop 1、app B が desktop 2 にある
  - desktop 1 の既定のブラウザを最後に見てから desktop 2 へ移り、app B のリンクを押すと、desktop 1 へ移ってブラウザで開いてしまう
- 開く profile も選べない

## 承認済みの設計 (書き写し)

1. **自分をブラウザとして HKCU に登録する**
   - 登録する所は `Software\Clients\StartMenuInternet\<名前>` (Capabilities の URLAssociations に http・https)・`Software\RegisteredApplications`・`Software\Classes\<ProgID>` (`shell\open\command` にこの exe と URL)
   - 登録したら既定のアプリの設定画面 (`ms-settings:defaultapps?registeredAppUser=<名前>`) を開く
   - 既定のブラウザに選ぶのはユーザー (Windows はアプリに既定を切り替えさせない)
   - UserChoice の hash を偽る手は使わない
2. **リンクを受けて選ぶ窓を出す**
   - リンクが押されると、Windows が exe を URL 付きで起こす
   - exe は選ぶ窓を手前に出す
   - 新しい窓は今の desktop に出るので、押した app と同じ desktop に出る
3. **選ぶ窓**
   - 左にブラウザと profile の列、右に desktop の列を置く
   - ブラウザは StartMenuInternet (HKLM・HKLM の WOW6432Node・HKCU) に載ったもの (自分と IE は除く)
   - profile は Chromium 系の User Data の `Local State` (JSON) の `profile.info_cache` (フォルダ名と表示名) から全部
   - desktop は既定が「この desktop」
   - ↑↓・Tab・数字・Enter・Esc で選ぶ
   - 初めは前に選んだ profile を選んであり、Enter だけで前の profile と今の desktop で開く
   - 窓は押した所 (カーソルのある画面) に、手前に出す
4. **「この desktop」で開く**
   - ブラウザの exe の窓を並べ (EnumWindows・QueryFullProcessImageName)、AUMID で profile を見分け、GetWindowDesktopId で今の desktop にある窓を探す
   - あれば、その窓を前に出してから (最小化なら戻して) `--profile-directory=<フォルダ>` で URL を開く (ブラウザは最後に前に出た窓に新しいタブを開く)
   - 無ければ `--new-window` を付けて、今の desktop に新しい窓を開く
5. **ほかの desktop を選んだら**
   - 選ぶ窓 (自分の窓) を MoveWindowToDesktop でその desktop へ動かして前に出す
   - Windows は前に出た窓のある desktop へ移るので、移ってから 4 と同じに開く
   - 移れたかは確かめ (今の desktop が替わったか)、移れなければ Ctrl+Win+←→ のキーを SendInput で送って移る
6. **作り**
   - Rust と windows クレートの 1 つの exe にする
   - 窓は Win32 の標準の部品にする (リンクのたびに起こすので、すぐ出ることを優先する)
   - 非公開の API (IVirtualDesktopManagerInternal など) は使わない
   - 非公開の API は build ごとに GUID が変わる
7. **対象**
   - Chromium 系 (Chrome・Chrome Beta/Dev/Canary・Edge とその版・Brave・Vivaldi・Chromium) を対象にする
   - Firefox は後回しにし、足せる形にはしておく

### 依頼で足されたこと

- **URL**
  - URL は http・https だけを受ける (ほかは開かずに断る)
  - ブラウザには URL を `--` の後ろに渡し、`-` で始まる字をスイッチに読ませない
  - Chromium の command line は `--` でスイッチを終える
- 読むだけの一覧のコマンド `--list` で、見つけたブラウザ・profile・desktop・今の desktop・ブラウザの窓 (どの profile・どの desktop か) を出す
- 置く・外すコマンド `install`・`uninstall` で、exe を `%LOCALAPPDATA%\Programs\link-picker\` に写して HKCU に登録する / 登録を消して外す
- 前に選んだものの控えは `%APPDATA%` の下に置く
- **見た目**
  - DPI (PerMonitorV2) と visual styles は manifest で入れる
  - 字は Windows の UI の字体にする (日本語が出る)
  - 窓の言葉は日本語にする
- **試験**
  - Windows に依らない芯 (Local State の読み・VirtualDesktopIDs の読み・AUMID から profile への写し・ブラウザへ渡す引数の組み立て・URL の確かめ) は Linux でも `cargo test` で流す
  - Windows の呼び出しは薄くする

## 却下した案

| 案 | 却下したわけ |
| --- | --- |
| 非公開の API (IVirtualDesktopManagerInternal など) で desktop を切り替え・窓を動かす | build ごとに GUID が変わり、Windows の更新で壊れる |
| 開いた後でブラウザの窓を目当ての desktop へ動かす | 公開の MoveWindowToDesktop はほかのプロセスの窓を動かせない |
| いつも新しい窓で開く | 窓が増え続ける |
| egui や Tauri (WebView2) の窓 | 起動が遅い (リンクのたびに起こすので、すぐ出ることを優先する) |
| 常駐 (トレイ) | 今は見送る (1 つの exe で足りる) |
| UserChoice の hash を偽って既定のブラウザを切り替える | Windows が守っている所を破る (既定に選ぶのはユーザー) |

## 細部で決めたこと

### 登録

| もの | 値 |
| --- | --- |
| StartMenuInternet のキーと RegisteredApplications の名前 | `LinkPicker` |
| ProgID | `LinkPickerURL` |
| 見せる名前 (ApplicationName) | `Link Picker` |
| `shell\open\command` | `"<exe>" --single-argument %1` |
| 設定画面 | `ms-settings:defaultapps?registeredAppUser=LinkPicker` |

- **`shell\open\command` の形**
  - 設計の `"<exe>" "%1"` でなく、Chrome・Edge と同じ `--single-argument %1` にした
  - `"%1"` の形は、`"` を含む URL が引用を抜けて引数を足せる (Chrome が `--single-argument` を足したわけと同じ)
  - exe は `--single-argument` を見たら、生のコマンドラインの残りを 1 つの URL として読む
- exe のパスの引用は `winquote::msvcrt` で組む (手で `"` を足さない)
- **置くキーと値**
  - StartMenuInternet のキーには `Capabilities` (ApplicationName・ApplicationDescription・ApplicationIcon・`URLAssociations` の http と https・`StartMenu` の StartMenuInternet)・`DefaultIcon`・`shell\open\command` を置く
  - ProgID には既定の値・`URL Protocol`・`DefaultIcon`・`Application` (ApplicationName・ApplicationDescription・ApplicationIcon)・`shell\open\command` を置く
- 書いた後と消した後に `SHChangeNotify(SHCNE_ASSOCCHANGED)` で shell に知らせる

### 置く・外す

- `install` は `%LOCALAPPDATA%\Programs\link-picker\link-picker.exe` に写し (動いている exe がそこなら写さない)、写した先のパスで登録し、設定画面を開く
- **`uninstall`**
  - 登録を消し、`%APPDATA%\link-picker\` (控え) を消し、`%LOCALAPPDATA%\Programs\link-picker\` を消す
  - 動いている exe がその中なら、先に自分を `%TEMP%` へ改名してから消す (動いている exe は消せないが、同じドライブの中なら改名はできる)
- どちらも、登録の無い・ファイルの無い所は飛ばして続ける (打ち直してよい)
- `%LOCALAPPDATA%`・`%APPDATA%` が無い・絶対パスでないときは、その場所を読まず・消さない (空の値から作った相対パスで、今のフォルダの下を消さないため)

### 選ぶ窓

- **窓の形**
  - 題は「リンクを開く — link-picker」
  - 上に URL (長ければ末尾を … で切る)、左に「開くブラウザ」、右に「開く desktop」の ListBox、下にキーの案内と「開く」「やめる」のボタンを置く
- **ブラウザの列**
  - ブラウザごとに profile を 1 行ずつ並べる (「Google Chrome · <profile の表示名>  <メール>」)
  - profile の分からない (Chromium 系でない) ブラウザは 1 行にする
  - ブラウザの並びは下の「知っているブラウザ」の表の順で、その後に知らないブラウザを名前の順に置く
  - profile の並びは Local State の `profile.profiles_order` の順で、そこに無いものは Default → Profile N (数の順) → ほか (名前の順) にする
- **profile の表示名**
  - 表示名は `name` を使い、`is_using_default_name` が true で `gaia_name` があれば `gaia_name` を使う
  - どれも空なら `shortcut_name`、それも空ならフォルダ名にする
  - `is_ephemeral`・`is_omitted_from_profile_list` が true のものと、User Data にフォルダの無いものは出さない
- **desktop の列**
  - 「この desktop (<名前>)」を先頭に、ほかを Task View の順に並べる
  - 名前は desktop に付けた名前で、無ければ「デスクトップ N」
- **キー**
  - 行の頭の数字がキーで、ブラウザの列は並びの番号 (1〜9)、desktop の列は desktop の番号 (Task View の N 番目)
  - ブラウザの列の 10 行目からは番号を付けない
  - 数字を押すと、フォーカスのある列のその行を選ぶ (開きはしない)
  - 文字を打つ所が無いので IME を切る (数字のキーを IME に取られないため)
  - ↑↓ で選び、Tab と ←→ で列を移る
  - Enter・行のダブルクリック・「開く」で開き、Esc・「やめる」・閉じるでやめる
- **初めの選択**
  - ブラウザの列は控えの (exe と profile が合う) 行で、無ければ 1 行目
  - desktop の列は「この desktop」
  - フォーカスはブラウザの列に置く
  - フォーカスのある列の見出しに「▶」を付け、フォーカスの枠も初めから見せる
- **窓の置き場所**
  - カーソルのある画面の作業領域の中で、カーソルを中心に置く (はみ出す分は内へ寄せる)
  - 大きさは画面の DPI で決める
  - 手前に出すため `WS_EX_TOPMOST` で作り、ほかの窓へ移ったら topmost を外す
  - `SetForegroundWindow` が通らなければ、`AttachThreadInput` で手前の窓の thread とつないで出し直す
- **字**
  - 字は `SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS)` の `lfMessageFont` (日本語の Windows なら Yu Gothic UI) を使う
  - `WM_DPICHANGED` で作り直す

### 開く

- 今の desktop は選ぶ窓の `GetWindowDesktopId` (新しい窓は今の desktop に出る) で、取れなければレジストリの `CurrentVirtualDesktop`
- **窓の探し方**
  - EnumWindows の順 (手前から) に、見える・持ち主の無い・tool window でない窓のうち、プロセスの exe が選んだブラウザと同じものを見る
  - profile は AUMID を形で見分ける
  - 右から読み、`<base>[.<per-user の接尾辞>].UserData.<フォルダ名から英数字と . だけを残したもの>` はその profile、`<base>` と `<base>.<per-user の接尾辞>` は Default にする
  - per-user の接尾辞は、per-user の install (Chrome Canary など) で Chromium が base に足す、利用者の SID の MD5 を base32 にした字 (大文字と 2〜7)
  - PWA の `_crx_` の部品を含むものと、別の User Data のものは、profile の窓に数えない
  - 今の desktop にあるか (`IsWindowOnCurrentVirtualDesktop`、または desktop の id が今のものと同じ) を見て、最初に当たった窓を使う
- **起こし方**
  - 当たった窓があれば、最小化なら戻して (戻すのは非同期) `SetForegroundWindow` で前に出し、`--profile-directory=<フォルダ> -- <URL>` で起こす
  - 無ければ、または 0.5 秒のうちに前に出なければ、`--profile-directory=<フォルダ> --new-window -- <URL>` で起こす (前に出せないと、ブラウザが別の desktop の窓にタブを開きうるため)
  - Chromium 系で profile が読めなかったブラウザは、`--profile-directory` を付けずに同じに起こす (URL は `--` の後ろ)
  - Chromium 系でないブラウザは、窓を同じに探して前に出し、URL だけを渡す
- **起こした後**
  - 起こす前に、選ぶ窓を透明 (layered の alpha 0) にして見えなくする
  - 手前の窓 (foreground) の権利を持ったまま、ブラウザが前に出る (手前の窓が替わる) か起こしたプロセスが終わるまで、最長 5 秒待ってから終わる
  - 起こせなければ窓を戻して知らせる
- 開いたら、選んだブラウザの exe と profile を控え (`%APPDATA%\link-picker\state.json`) に書く
- **ほかの desktop へ移る**
  - 選ぶ窓を透明にして MoveWindowToDesktop で動かし、`SetForegroundWindow` する
  - 選ぶ窓が今の desktop に来たか (`IsWindowOnCurrentVirtualDesktop`) を 1 秒まで見る
  - 来なければ、Task View の並びの差の数だけ Ctrl+Win+←→ を SendInput で送る (1 回ごとに `CurrentVirtualDesktop` が替わるのを 1 秒まで待つ)
  - それでも移れなければ、窓を元の desktop に戻して見えるようにし、移れなかったと出す (違う desktop で開かない)

### 一覧と CLI

- コマンドは `link-picker <URL>`・`--single-argument <URL>` (登録の形)・`--list` (`list` も)・`install`・`uninstall`・`--help`・`--version` で、引数なしはメッセージボックスで使い方を出す
- **出力の出し先**
  - 一覧・install・uninstall の出力は、標準出力がパイプかファイルならそこへ書き、そうでなければ親のコンソールにつないで出す (GUI の exe なので、PowerShell で出力を受けるには `| Out-String` などでパイプにする)
  - パイプかファイルへは、親のコンソールの出力の code page (日本語の Windows の既定は 932) の字で書き、親にコンソールが無ければ (WSL の interop など) UTF-8 で書く
  - PowerShell は native のコマンドの出力を `[Console]::OutputEncoding` で読むので、UTF-8 のまま書くと日本語が化ける
  - パイプかファイルへ書くときは、エラーも標準出力へ書き、終了コードを 1 にする (`| Out-String` は標準出力しか受けない)
  - 標準出力が無く親のコンソールにもつなげなければ、メッセージボックスで出す
- **`--list` の中身**
  - ブラウザ (exe・profile のフォルダと表示名とメール)・desktop (番号・id・名前・今の desktop)・ブラウザの窓 (hwnd・ブラウザ・AUMID・profile・desktop の番号・最小化か) を出す
  - 窓の題は出さない (ページの題が混ざるため)

### 知っているブラウザ

| 名前 | exe のパスの終わり | User Data (`%LOCALAPPDATA%` から) |
| --- | --- | --- |
| Google Chrome | `\Google\Chrome\Application\chrome.exe` | `Google\Chrome\User Data` |
| Google Chrome Beta | `\Google\Chrome Beta\Application\chrome.exe` | `Google\Chrome Beta\User Data` |
| Google Chrome Dev | `\Google\Chrome Dev\Application\chrome.exe` | `Google\Chrome Dev\User Data` |
| Google Chrome Canary | `\Google\Chrome SxS\Application\chrome.exe` | `Google\Chrome SxS\User Data` |
| Microsoft Edge | `\Microsoft\Edge\Application\msedge.exe` | `Microsoft\Edge\User Data` |
| Microsoft Edge Beta | `\Microsoft\Edge Beta\Application\msedge.exe` | `Microsoft\Edge Beta\User Data` |
| Microsoft Edge Dev | `\Microsoft\Edge Dev\Application\msedge.exe` | `Microsoft\Edge Dev\User Data` |
| Microsoft Edge Canary | `\Microsoft\Edge SxS\Application\msedge.exe` | `Microsoft\Edge SxS\User Data` |
| Brave | `\BraveSoftware\Brave-Browser\Application\brave.exe` | `BraveSoftware\Brave-Browser\User Data` |
| Brave Beta | `\BraveSoftware\Brave-Browser-Beta\Application\brave.exe` | `BraveSoftware\Brave-Browser-Beta\User Data` |
| Brave Nightly | `\BraveSoftware\Brave-Browser-Nightly\Application\brave.exe` | `BraveSoftware\Brave-Browser-Nightly\User Data` |
| Vivaldi | `\Vivaldi\Application\vivaldi.exe` | `Vivaldi\User Data` |
| Chromium | `\Chromium\Application\chrome.exe` | `Chromium\User Data` |

- exe のパスは StartMenuInternet の `shell\open\command` の最初の語から取り、大文字小文字を無視して終わりを比べる
- **表に無いブラウザ**
  - Firefox などは profile なしの 1 行にする
  - Firefox を足すときは、この表と並べて profile の読み方 (`profiles.ini`) と起こし方 (`-P`) を足す

### 入れないもの (今回)

- Firefox の profile・exe のアイコン・常駐・2 つ目のリンクで前の選ぶ窓を使い回すこと

## 構成

- 1 つの crate (lib と bin) にする
- `src/` の直下が Windows に依らない芯で、Linux でも `cargo test` が通る
- `src/win/` が Windows の呼び出し (`#[cfg(windows)]`) で、ファイルごとの中身は次の表のとおり:

| ファイル | 中身 |
| --- | --- |
| `src/url.rs` | URL の確かめ |
| `src/cli.rs` | 引数の読み (`--single-argument` の残りを含む) |
| `src/desktop.rs` | GUID・`VirtualDesktopIDs` の読み・desktop の名前 |
| `src/profile.rs` | Local State の読み・profile の並びと表示名 |
| `src/browser.rs` | 知っているブラウザの表・exe の見分け・登録のコマンドから exe を取る |
| `src/aumid.rs` | AUMID から profile への写し |
| `src/launch.rs` | ブラウザへ渡す引数 |
| `src/register.rs` | 登録するキーと値・設定画面の URI |
| `src/state.rs` | 控えの JSON |
| `src/model.rs` | 選ぶ窓の行・数字キー・初めの選択 |
| `src/listing.rs` | `--list` の文 |
| `src/win/` | コンソール・レジストリ・窓の列挙と AUMID・仮想デスクトップ・選ぶ窓・開く・置く/外す |

## 作る道具と CI

- Rust は 1.100.1 (`rust-toolchain.toml` と `nix/flake.nix` でそろえる)
- **手元の build**
  - 手元の WSL は `nix/` の flake の devShell (rust-overlay の Rust と nixpkgs の mingw-w64) で `x86_64-pc-windows-gnu` へ cross build する
  - MSVC の CRT・SDK を落とす道具 (cargo-xwin・xwin) は使わない
- manifest は `embed-manifest` (build.rs) で埋める (外の道具なしで MSVC と GNU の両方に効く)
- **CI (GitHub Actions)**
  - `windows-latest` で fmt・clippy・test・MSVC の release build をし、exe を artifact に上げる
  - Linux の job で flake の lock の猶予を `flake-lock-age check` で見張り、devShell で `cargo test` と GNU の cross build を通す
  - どの job も GitHub の runner で流す (public な repo なので、fork からの PR のコードを動かす self-hosted runner は使わない)
  - README の動く SVG とその alt が、作る script (`docs/images/make_readme_svgs.py`) の出力と合うかを `readme-images` の workflow で見る
- 依存の crate は公開から 7 日を過ぎた版だけを Cargo.lock に置く

## 確かめ

- 手元では、cross build した exe を WSL の interop で `--list` だけ動かし、ブラウザ・profile・desktop・窓の見分けがこの PC の様子と合うかを見る (登録・選ぶ窓・desktop の切り替えは動かさない)
- Windows の実機では、置く・既定のブラウザにする・リンクを押して選ぶ窓が出る・この desktop で開く・ほかの desktop を選ぶと移って開く・外すを手で確かめる (置き方と外し方は README)
