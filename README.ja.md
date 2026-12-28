# <img src="docs/images/icon.svg" alt="" width="56" height="56" align="absmiddle"> link-picker

English: [README.md](README.md)

> **非公式の道具です。** link-picker は個人の project で、Google・Microsoft や、ほかの対応するブラウザの作り手が作ったもの・認めたもの・支えるものではありません。Google Chrome は Google LLC の商標です。Microsoft Edge と Windows は Microsoft
> グループの企業の商標です。ほかの名前は、それぞれの持ち主の商標であることがあります。

link-picker は、リンクを押すたびに、開くブラウザの profile と仮想デスクトップ (以下 desktop) を選ばせる Windows の小さなアプリです。既定のブラウザにしておくと、選ぶ窓が今の desktop に、「開く」ボタンがカーソルの下に来るように出て、既定ではその desktop でリンクを開きます。

![アニメーション: desktop 2 のチャットの app で https://example.com/ のリンクを押すと、上部に URL を強調表示した link-picker の選ぶ窓が同じ desktop に出て、「開く」ボタンがカーソルの下に来る。左の列「開くブラウザ」には丸型アバターとブラウザバッジ付きの profile カード (1 仕事・Google Chrome、2 個人・Google Chrome、3 試験・Microsoft Edge)、右の列「開く desktop」には desktop のカードが並び、「いま」の印が付いたデスクトップ 2 が先頭で選ばれている。↓ キーで 2 の個人 (Google Chrome) に移り、Enter か、その場のクリックで開くと、個人の profile の Chrome の窓が desktop 2 の手前に開く。画面の下の帯には desktop 1〜3 が並び、desktop 1 にも Chrome の窓があるが、今の desktop は初めから終わりまで 2 のまま。](docs/images/readme-1-pick.ja.svg)

- **profile を全部並べる。** 知っている Chromium 系のブラウザの profile を、ブラウザごとの `Local State` のファイルから読んで並べます: Google Chrome と Microsoft Edge (それぞれ Beta・Dev・Canary も)・Brave (Beta・Nightly も)・Vivaldi・Chromium。ほかのブラウザは 1 行ずつ並べます。
- **Windows 11 に馴染む選ぶ窓。** Windows のダーク / ライトテーマに自動で追従し、URL のドメインを強調表示します。各行にはプロファイル画像 (無ければテーマカラーの頭文字アバター) とブラウザのミニバッジを表示します。
- **既定は「この desktop」。** 今の desktop にあるその profile の窓か、今の desktop の新しい窓で開きます。link-picker が無いと、既定のブラウザは最後に使った窓 (ほかの desktop にあることもある) で開き、Windows がその desktop へ移ってしまいます
  (ほかのブラウザには URL だけを渡し、どの窓で開くかはブラウザが決めます)。
- **ほかの desktop も選べる。** ほかの desktop を選ぶと、そこへ移ってから開きます。
- **キーで選ぶ。** ↑↓・Tab・数字・Enter・Esc で選びます。前に使った profile が選んであるので、Enter だけで開けます。
- **もう一度クリックするだけでも。** 「開く」ボタンがカーソルの下に来るので、マウスだけの人は、その場でもう一度クリックすれば開けます。
- **履歴とシステムトレイ常駐。** 開いたリンクをローカルの `%APPDATA%\link-picker\history.json` に外部通信なしで記録します。`link-picker --history` やシステムトレイ常駐 (`tray=on`)・グローバルショートカット (`Ctrl+Alt+H`) から履歴ウィンドウをすぐ呼び出し、別の profile / desktop で開き直す (`Enter`) か、元の profile のまま即開く (`Shift+Enter`) ことができます。
- **設定。** 設定の窓と、コマンドから同じ設定ができます: 登録・言語 (英語か日本語)・選ぶ窓に出す行とその並び・履歴とトレイの設定 など。
- **インストーラー。** 管理者の権限の要らないユーザーごとの MSI と、zip があります (SHA-256 を添えています)。

## 要るもの

- Windows 11 の x64 (Windows 10 では確かめていません)
- Windows にブラウザとして登録されたブラウザ (インストーラーが `StartMenuInternet` に登録したもの)。知っている Chromium 系のブラウザは profile ごとに 1 行、ほかのブラウザ (Firefox など) は 1 行で並び、URL だけを渡して起こします。
- 窓とコマンドの言葉は英語か日本語です。[設定](#設定)で選ばなければ、Windows の表示言語に合わせます。

## 入れ方

[最新の release](https://github.com/pollenjp/link-picker/releases/latest) から、インストーラー
`link-picker-windows-x64.msi` か zip `link-picker-windows-x64.zip` を、その `.sha256` とともに落とします。
[GitHub CLI](https://cli.github.com/) (`gh`。`gh auth login` で sign in しておく) なら、PowerShell で:

```powershell
gh release download --repo pollenjp/link-picker --pattern 'link-picker-windows-x64.msi*' --dir "$env:TEMP\link-picker"
cd "$env:TEMP\link-picker"
```

zip なら `link-picker-windows-x64.zip*` と書き、下でもその名前にします。開く前に SHA-256 を確かめ、違えば止めます:

```powershell
$f = 'link-picker-windows-x64.msi'
$want = (Get-Content "$f.sha256" -Raw).Split(' ')[0]
if ((Get-FileHash $f -Algorithm SHA256).Hash -ne $want) { throw "SHA-256 differs: $f" }
```

Linux・WSL では `sha256sum -c link-picker-windows-x64.msi.sha256` で同じことができます。

MSI にも exe にもコード署名はありません。MSI を開くと SmartScreen が止めることがあり (「Windows によって PC が保護されました」:
**詳細情報** → **実行**)、Smart App Control が有効な PC では、Windows が起こさないことがあります。

### インストーラー (MSI) で入れる

`link-picker-windows-x64.msi` を開き、部品を選びます。管理者の権限なしに今のユーザーだけに入り、置き場所は
`%LOCALAPPDATA%\Programs\link-picker` (選べば、ほかのフォルダ) です。

| 部品 (`ADDLOCAL` の名前) | 既定 | すること |
| --- | --- | --- |
| Link Picker (`Core`) | 必ず | `link-picker.exe`・README・ライセンスを置く |
| Register as a browser (`Registration`) | 入れる | `install` と同じキーで、今のユーザーのブラウザとして登録する ([下](#zip-で入れる)) |
| Start menu shortcut (`StartMenuShortcut`) | 入れる | スタートメニューに Link Picker ([設定](#設定)の窓を開く) を置く |
| Desktop shortcut (`DesktopShortcut`) | 入れない | 同じショートカットをデスクトップに置く |
| Add to PATH (`UserPath`) | 入れない | 置き場所をユーザーの `PATH` に足す (端末から `link-picker --settings` を打つため) |

続けて、既定のブラウザにします: スタートメニューの Link Picker を開いて **既定のアプリの設定を開く** を押し、出た画面で
**HTTP** と **HTTPS** の既定を Link Picker にします。既定のブラウザを替えられるのはユーザーだけです (Windows はアプリに
替えさせず、link-picker も替えようとしません)。

- **黙って入れる。** `msiexec /i link-picker-windows-x64.msi /qn /norestart` で既定の部品を入れます。部品を選ぶなら
  `ADDLOCAL=Core,Registration,StartMenuShortcut,UserPath` (たとえば) を、ほかのフォルダに入れるなら
  `INSTALLFOLDER=<フォルダ>` を足します。PowerShell では
  `Start-Process msiexec.exe -ArgumentList '/i link-picker-windows-x64.msi /qn /norestart' -Wait -PassThru` で、終わるのを
  待って終了コードを受けます (0 か、link-picker の窓が exe を使っていて再起動で終わるときは 3010)。`/norestart` が無いと、
  再起動の要る黙ったインストールは PC を再起動します。
- **上げる。** 新しい版の MSI を入れると、入っている版と入れ替わり、選んだ部品と置き場所は残ります。先に設定の窓を閉じます。
- **部品を変える。** **設定 → アプリ → インストールされているアプリ** の Link Picker の **変更** か、入れた MSI で
  `msiexec /i link-picker-windows-x64.msi /qn /norestart ADDLOCAL=<足す部品> REMOVE=<外す部品>` を打って変えます。新しい版の
  MSI では上げることになり、そのとき `ADDLOCAL` は書いた部品だけを入れるので、残したい部品を全部書きます。
- **`install` と混ぜたとき。** MSI で入れているときは、`link-picker install` と `link-picker uninstall` は何も変えずに断ります
  (入れる・上げる・外すのは MSI)。前に `link-picker install` で入れていた PC に MSI を入れると、MSI が同じフォルダ・同じ登録・
  同じショートカットを引き継ぎます。MSI をほかのフォルダに入れたときは、`%LOCALAPPDATA%\Programs\link-picker` の古い写しを
  手で消します。
- **設定と混ぜたとき。** MSI は直す・上げるときに選んだ部品を戻し、外すときに消します。MSI の外で設定を on にしたもの (外した登録・スタートメニューのショートカットや、システムトレイの自動起動 `tray`) は MSI は知らないので、外す前に設定で off にするか、**変更** で部品を足します。

### zip で入れる

zip のブロックを解いてから展開し、`install` を打ちます:

```powershell
Unblock-File .\link-picker-windows-x64.zip
Expand-Archive .\link-picker-windows-x64.zip -DestinationPath .
& .\link-picker-windows-x64\link-picker.exe install | Out-String
```

続けて、`install` が開く **設定** の画面 (既定のアプリ → Link Picker) で、**HTTP** と **HTTPS** の既定を Link Picker にします。

`install` がすること:

- exe を `%LOCALAPPDATA%\Programs\link-picker\link-picker.exe` に写す
- 写した exe を、今のユーザーだけのブラウザとして登録する (管理者の権限は要らない):
  `HKCU\Software\Clients\StartMenuInternet\LinkPicker`・`HKCU\Software\Classes\LinkPickerURL`・
  `HKCU\Software\RegisteredApplications` の値 `LinkPicker`
- スタートメニューに Link Picker (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk`。[設定](#設定)の窓を開く) を置く
- `ms-settings:defaultapps?registeredAppUser=LinkPicker` を開く

link-picker は GUI のプログラムなので、PowerShell は終わるのを待ちません。`| Out-String` を付けると、終わるのを待って出力を順に見せます。

exe を自分で作るなら、[作り方](#作り方) へ。

## 使い方

### profile と desktop を選ぶ

アプリでリンクを押すと、link-picker の窓が今の desktop の手前に、「開く」ボタンがカーソルの下に来るように出ます。Windows のダーク / ライトテーマに自動で追従し、上部に URL のドメインを強調表示します。

- 左の列「開くブラウザ」には、profile ごとのカードが、[設定](#設定)で選んだ行と並びで並びます。プロファイル画像 (無ければテーマカラーの頭文字) とブラウザのミニバッジ、1 段目に profile 名、2 段目に `<メール> · <ブラウザ名>` (メールが無ければ `<ブラウザ名>`) を表示します
- 右の列「開く desktop」は今の desktop (`いま` の印付き) が先頭で、その後にほかの desktop がタスク ビューの順に並びます

| キー | すること |
| --- | --- |
| ↑ ↓ | 行を選ぶ |
| Tab・← → | もう片方の列へ移る |
| 1〜9 | ブラウザの列ではその番号の行、desktop の列ではその desktop (タスク ビューの N 番目) を選ぶ |
| Enter・ダブルクリック | リンクを開く |
| Esc | 何も開かずに窓を閉じる |

- 前に開いたリンクのブラウザと profile、それと「この desktop」が選んであります。link-picker はリンクを開くたびに、そのブラウザと profile (desktop は控えない) を `%APPDATA%\link-picker\state.json` に控えます (設定の `remember-last` を off にすると控えません)。
- カーソルは「開く」の上にあるので、選んであるものでよければ、リンクを押した所でもう一度クリックします。窓はカーソルから左上へ広がって出るので、画面の左や上のほうで場所が足りないときは、代わりにカーソルをボタンの上へ動かします。設定の `open-button-at-cursor` を off にすると、窓はカーソルを中心に出て、カーソルは動かしません。
- リンクをダブルクリックしても、選ぶ前には開きません。窓が出てすぐの間 (Windows のダブルクリックの速さが既定なら 0.5 秒足らず)、ボタンはマウスの押し下げを受け付けません。キーはすぐ効きます。
- 窓の中では IME を切るので、数字はいつも行を選びます。
- アプリが自分で決めたブラウザで開くリンク (Windows の一部やアプリの一部は Microsoft Edge で開く) は、既定のブラウザを通らないので、link-picker には来ません。

### 開いたページの履歴とシステムトレイ常駐

link-picker でリンクを開くたびに、URL・日時・ブラウザと profile・desktop をローカルの `%APPDATA%\link-picker\history.json` に記録します (上限 `history-limit` の既定は 500 件、`history=off` で記録を止められます)。

履歴ウィンドウは `link-picker --history`・設定の窓の **履歴を開く**・またはシステムトレイから開けます:

- 設定の窓の **システムトレイに常駐する (サインイン時に自動起動)** (または `link-picker --settings set tray on`) を有効にすると、軽量なトレイ常駐プロセス (`link-picker --tray`) が動き、サインイン時にも自動で立ち上がります。
- トレイアイコンの左クリック、またはグローバルショートカット (既定 `Ctrl+Alt+H`、`history-hotkey` で変更・`off` 可) で、今の仮想デスクトップに履歴ウィンドウが出ます。
- トレイアイコンの右クリックメニューから、履歴を開く・設定を開く・終了が選べます。

| 履歴ウィンドウのキー | すること |
| --- | --- |
| ↑ ↓ | 行を選ぶ (絞り込み欄で ↓ を押すと一覧へ移る) |
| Enter・ダブルクリック | **選んで開き直す**: 既存の選ぶ窓を開き、別の profile や desktop で開き直す |
| Shift+Enter | **元の profile で開く**: 元のブラウザと profile のまま今の desktop で即開く (見つからなければ選ぶ窓へフォールバック) |
| Ctrl+C | 選択中の URL をクリップボードへコピーする |
| Ctrl+F・`/` | 絞り込み欄へ移る (URL・ブラウザ/profile・desktop 名の大文字小文字無視の部分一致) |
| Delete | 選択中の 1 件を履歴から削除する |
| Esc | 絞り込み欄に文字があればクリアし、無ければ閉じる |

### 外す

**MSI で入れたとき。** **設定 → アプリ → インストールされているアプリ** で Link Picker をアンインストールするか、入れた MSI で
`msiexec /x link-picker-windows-x64.msi /qn /norestart` を打ちます。ファイル・登録・MSI のショートカット・`PATH` の項目を消し、設定と控え
(`%APPDATA%\link-picker`) は、入れ直すときのために残します。もう入れないなら、そのフォルダは手で消します。

**`install` で入れたとき。** `uninstall` を打ちます:

```powershell
& "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe" uninstall | Out-String
```

登録と、link-picker のスタートメニューのショートカットと、設定と控え (`%APPDATA%\link-picker`) と、写した exe
(`%LOCALAPPDATA%\Programs\link-picker`) を消します。動いている exe は自分を消せないので、`uninstall` を打った写しは先に自分を
`%TEMP%\link-picker-uninstalled-<process の ID>.exe` へ動かし、消すまでそこに残ります。zip を展開したフォルダも残ります。

続けて、**設定 → アプリ → 既定のアプリ** で既定のブラウザを選び直します。

### コマンド

| コマンド | すること |
| --- | --- |
| `link-picker <URL>` | `http`・`https` の URL について選ぶ窓を出す (Windows は `link-picker --single-argument <URL>` で起こす) |
| `link-picker --history` | 開いたページの履歴ウィンドウを開く (`history` も可) |
| `link-picker --tray` | システムトレイに常駐し、グローバルショートカットを有効にする |
| `link-picker --tray-quit` | 常駐しているシステムトレイを終了する |
| `link-picker --list` | 何も変えずに出す: ブラウザと profile・desktop・今の desktop・ブラウザの窓 (窓ごとの profile と desktop。窓の題は出さない)。sign in した profile のメールも出すので、出力を人に見せる前に消す |
| `link-picker --settings …` | 設定を読む・変える ([設定](#設定)) |
| `link-picker install`・`link-picker uninstall` | MSI を使わずに入れる・外す ([入れ方](#zip-で入れる)・[外す](#外す))。MSI で入れているときは断る |
| `link-picker --help`・`link-picker --version` | 使い方・版を出す |
| `link-picker` | 設定の窓を開く (exe のダブルクリックも同じ) |

## 設定

![アニメーション: link-picker の設定の窓 (日本語)。節は 登録 (この exe で登録してあり、既定のブラウザは Link Picker)・言語・選ぶ窓 (前に開いたブラウザと profile を選んでおく・「開く」ボタンの上にマウスカーソルが来るように出す)・ブラウザと profile (Google Chrome · 仕事、Google Chrome · 個人、Microsoft Edge · 試験。それぞれにチェックボックス)・履歴とトレイ・スタートメニューと置き場所。Microsoft Edge · 試験 のチェックを外すと、選ぶ窓にその行が出なくなる。続けて言語で English を選ぶと、窓の字がすぐ英語に替わる。](docs/images/readme-2-settings.ja.svg)

設定の窓は、スタートメニュー (Link Picker)・`link-picker.exe` のダブルクリック・`link-picker --settings` で開きます。
ログオンごとに 1 つで、もう一度開くと前の窓が手前に出ます。変えたことはすぐ効きます。窓は手前に出るたびに読み直すので、コマンドで変えたことも映ります。

- **登録。** この exe でブラウザとして登録してあるか、`http` と `https` の既定が Link Picker か。
  **既定のアプリの設定を開く** で設定の画面の Link Picker のページを開き、そこで既定にします。
  **登録し直す**・**登録を外す** は、`install`・`uninstall` と同じく登録を書く・消します (exe は写さず、消しません)。
- **言語。** English・日本語・Windows の表示言語に合わせる (既定)。窓とコマンドの言葉がすぐ替わります。
- **選ぶ窓。** 前に開いたブラウザと profile を選んでおくか (**控えを消す** で控えを消します)。「開く」ボタンの上にマウスカーソルが来るように窓を出すか。
- **ブラウザと profile。** チェックを外した行は、選ぶ窓に出しません。**上へ**・**下へ** で並びを変えます。全部の行を外すと、選ぶ窓は全部を出します。
- **履歴とトレイ。** システムトレイ常駐 (サインイン時自動起動)・履歴の記録・履歴を開くグローバルショートカットの編集と無効化・保存件数上限と現在件数・履歴を開く / 消去。
- **スタートメニューと置き場所。** この窓を開くスタートメニューのショートカット・版・exe のフォルダ。

### コマンドで

`link-picker --settings` で、script から同じ設定ができます:

| コマンド | すること |
| --- | --- |
| `link-picker --settings list [--json]` | すべての設定: 今の値・既定・今のようすを出す |
| `link-picker --settings get <名前> [--json]` | 1 つの設定の今の値を出す |
| `link-picker --settings set <名前> <値>`・`… set <名前>=<値> …` | そうする |
| `link-picker --settings check <名前>=<値> … [--json]` | 比べる: 終了コードは、全部同じなら 0、違うものがあれば 1、誤りか読めない値があれば 2 |
| `link-picker --settings forget-last` | 控えを消す |
| `link-picker --settings open-default-apps`・`… open-folder` | 既定のアプリの設定の Link Picker のページ・exe のフォルダを開く |
| `link-picker --settings open-history`・`… clear-history` | 履歴ウィンドウを開く・履歴をすべて消去する |
| `link-picker --settings help` | 語と設定の一覧を出す |

| 設定 | 値 | 既定 | 置き場所 |
| --- | --- | --- | --- |
| `registered` | `on`・`off` | — | `HKCU` の登録 ([入れ方](#入れ方))。この exe で |
| `default-browser` | `on`・`off` (読むだけ) | — | Windows の `http` と `https` の既定 |
| `lang` | `en`・`ja`・`default` | `default` | `%APPDATA%\link-picker\settings.json` |
| `remember-last` | `on`・`off` | `on` | `settings.json` |
| `open-button-at-cursor` | `on`・`off` | `on` | `settings.json` |
| `history` | `on`・`off`・`default` | `on` | `settings.json` |
| `history-limit` | `1`〜`10000`・`default` | `500` | `settings.json` |
| `history-hotkey` | `<キー>` (例: `Ctrl+Alt+H`)・`off`・`default` | `Ctrl+Alt+H` | `settings.json` |
| `browser.<行>` | `on`・`off` | `on` | `settings.json` |
| `browser-order` | `<行>,<行>,…`・`default` | `default` | `settings.json` |
| `start-menu` | `on`・`off` | `off` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk` |
| `tray` | `on`・`off` | `off` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`LinkPicker`) とトレイ常駐 |

- 行の名前は、ブラウザと (あれば) profile のフォルダ名です: `chrome/Default`・`edge/Profile 1`。
  link-picker の知っている Chromium 系のブラウザには短い名前があり (`chrome`・`chrome-beta`・`chrome-dev`・`chrome-canary`・`edge` とその版・`brave`・`brave-beta`・`brave-nightly`・`vivaldi`・`chromium`)、ほかのブラウザは `StartMenuInternet` のキーの名前です。`list` が全部の行を出します。
- `browser-order` は、書いた行をその順に前へ出し、ほかの行をその後ろにいつもの並びで置きます。
- `set` は、`settings.json` の設定を 1 度に書いてから、登録、ショートカットの順にします。打ち直しても何も変えません。できなかったものがあれば終了コード 1 で、その行にわけを出します。
- `default-browser` は読むだけです。既定のブラウザを選べるのはユーザーだけで、既定のアプリの設定で選びます。
- `remember-last` を off にすると、控えも書きません。
- `open-button-at-cursor` が on なら、選ぶ窓は「開く」ボタンがカーソルの下に来るように出ます。off なら、カーソルを中心に出ます。
- `settings.json` は知らないフィールドを残し、受け付けない値は既定として扱います。
- コマンドの言葉も `lang` に従います。名前・値・JSON はどちらの言語でも同じです。

たとえば PowerShell で:

```powershell
$lp = "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe"
& $lp --settings check registered=on default-browser=on | Out-String
& $lp --settings set lang=ja "browser.edge/Default=off" | Out-String
```

## 仕組み

link-picker は、公開され文書のある Windows の API だけを使います。版 (build) ごとに ID が変わる、文書の無い仮想デスクトップの
interface (`IVirtualDesktopManagerInternal` など) は使いません。

- **ブラウザになる。** `install` と MSI は、ブラウザと同じ形で link-picker を登録します (`StartMenuInternet` の capabilities と、
  `http`・`https` の URL associations・ProgID・`RegisteredApplications`)。既定にするのは設定の画面でユーザーがします。
  Chrome・Edge と同じく、登録するコマンドは `"<exe>" --single-argument %1` です。link-picker は生のコマンド ラインの残りを
  1 つの URL として読むので、引用符を含む URL が引数を足すことはできません。URL は `http`・`https` だけを受け、Chromium 系のブラウザには `--` の後ろに渡します。
- **ブラウザと profile。** ブラウザは `StartMenuInternet` (HKLM・その 32 bit の view・HKCU) から読みます。知っている
  Chromium 系のブラウザの profile は、`User Data` のフォルダの `Local State` のファイルの `profile.info_cache` から、プロファイル画像ファイル名やテーマカラーとあわせて読みます。
- **選ぶ窓。** Win32・Windows 11 の DWM 属性・Direct2D・DirectWrite・WIC で描画し、Windows の `AppsUseLightTheme` に自動で追従します。プロファイル画像とブラウザ本体の exe アイコンはバックグラウンドスレッドで非同期にデコードするため、初回はフォールバックのアバターで即座に表示し、読み込みが終わり次第差し替えます。
- **カーソルの下に出す。** link-picker は、「開く」ボタンがカーソルの所に来るように窓を置き、その画面の作業領域に収めます。窓はボタンから左上へ広がるので、画面の左や上のほうではそのように収まらず、そのときはカーソルをボタンの上へ動かします (`SetCursorPos`)。ダブルクリックの 2 打目は、1 打目から Windows のダブルクリックの間隔 (`GetDoubleClickTime`。既定は 0.5 秒) のうちに来るので、リンクを押してからその間と、窓が出てから少なくともその半分の間、ボタンはマウスの押し下げを受け付けません (リンクを押した時刻は、link-picker が起きる前の最後の入力の時刻で代えます)。
- **desktop。** 並びと名前は、Explorer が `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops` に置くレジストリの値から読みます。ここは文書のある interface ではなく、変わることがあります。今の desktop は、レジストリの値
  `CurrentVirtualDesktop` を、link-picker 自身の窓の desktop (`IVirtualDesktopManager::GetWindowDesktopId`) で確かめたものです。
- **この desktop。** 知っている Chromium 系のブラウザでは、link-picker は選んだブラウザの exe のトップレベルの窓を並べ、窓ごとの profile を AppUserModelID
  (`SHGetPropertyStoreForWindow`) で見分けます (たとえば `Chrome.UserData.Profile1` は profile のフォルダ `Profile 1`)。その
  profile の窓が今の desktop にあれば (`IVirtualDesktopManager`)、その窓を手前に出し (最小化なら戻し)、
  `--profile-directory=<フォルダ> -- <URL>` でブラウザを起こします。ブラウザはその窓にタブを開きます。窓が無いか、0.5 秒のうちに手前に出なければ `--new-window` を足し、新しい窓は今の desktop に開きます。ほかのブラウザでは、今の desktop にそのブラウザの窓があれば手前に出し、URL だけを渡して起こします。
- **ほかの desktop。** `MoveWindowToDesktop` が動かせるのは自分のプロセスの窓だけです。そこで link-picker は、透明にした自分の窓をその desktop へ動かして手前に出し、Windows は手前の窓のある desktop へ移ります。1 秒のうちに移らなければ、
  Ctrl+Win+← か → を要るだけ押します (`SendInput`)。移ってから、上と同じに開きます。
- **手前に出す。** Windows がプログラムに窓を手前に出させるのは、限られた場合だけです。link-picker の窓は最前面で出て、ブラウザを起こした後は、ブラウザの窓が手前に出るか、起こしたプロセスが (動いているブラウザへ URL を渡して) 終わるまで、最長 5 秒待ちます。

設計の文書 (日本語) は
[docs/superpowers/specs/2026-12-13-link-picker-design.md](docs/superpowers/specs/2026-12-13-link-picker-design.md)、設定については
[docs/superpowers/specs/2026-12-14-settings-design.md](docs/superpowers/specs/2026-12-14-settings-design.md)、インストーラーと release については
[docs/superpowers/specs/2026-12-15-installer-design.md](docs/superpowers/specs/2026-12-15-installer-design.md)、履歴とトレイ常駐については
[docs/superpowers/specs/2026-12-22-history-tray-design.md](docs/superpowers/specs/2026-12-22-history-tray-design.md)、選ぶ窓の現代風 UI とプロファイルアイコンについては
[docs/superpowers/specs/2026-12-26-modern-picker-ui-design.md](docs/superpowers/specs/2026-12-26-modern-picker-ui-design.md)、「開く」をカーソルの下に出すことについては
[docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md](docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md) にあります。

## 作り方

Rust の 1 つの crate です。Windows に依らない芯が `src/` (試験は Linux でも流れる)、Win32 の呼び出しが `src/win/`
(`windows` crate) にあります。

- **Windows (MSVC) で作る。** rustup と Visual Studio Build Tools (C++ の道具) があれば `cargo build --release`。版は
  `rust-toolchain.toml` から rustup が入れます。exe は `target\release\link-picker.exe` です。
- **Linux・WSL で作る (Nix で cross build)。** `nix/` の flake の devShell に、Rust と MinGW-w64 があります。repository の
  root で:

  ```sh
  nix develop "path:$PWD/nix" --command cargo build --release --target x86_64-pc-windows-gnu
  ```

  exe は `target/x86_64-pc-windows-gnu/release/link-picker.exe` です。`path:` は `nix/` だけを読むので、repository は
  Nix の store に写されません。

### zip と MSI

Go (`mise.toml` で固定) と、MSI には Windows で PowerShell 7 と [WiX Toolset v3.14](https://github.com/wixtoolset/wix3/releases) を使います:

```powershell
go tool windows-dist --exe target\release\link-picker.exe --out dist
.github\scripts\windows-msi.ps1 -Zip dist\link-picker-windows-x64.zip -Out dist
```

`go tool windows-dist` (`cmd/windows-dist`、Go の標準ライブラリだけ) は exe が `Cargo.toml` の版かを確かめて zip を作ります。
`windows-msi.ps1` は、その zip から `installer/windows/link-picker.wxs` で MSI を作るので、2 つの中身はそろいます。どちらも `.sha256` を書きます。CI は、WiX の
ある GitHub の `windows-2025` の runner で流します。

### 試験

```sh
nix develop "path:$PWD/nix" --command cargo test
nix develop "path:$PWD/nix" --command cargo clippy --all-targets --target x86_64-pc-windows-gnu -- -D warnings
```

`cargo test` は、芯の試験 (URL・引数・`Local State`・desktop の ID・AppUserModelID・ブラウザへ渡す引数・登録の値・選ぶ窓の行と置き場所・偽の OS で流す設定とそのコマンド)
をどの OS でも流します。Windows ではほかに `tests/settings.rs` を流します。build した exe を、`APPDATA` と `LOCALAPPDATA` を一時フォルダに、`LINK_PICKER_TEST_REGISTRY` を `HKCU` の下の一時のキーに向けて起こすので、本物の登録・設定・スタートメニューには触れません。設定の窓の試験は `CI` があるときだけ流します。`tests/picker.rs` は、選ぶ窓を出してマウスを動かし、押すので (ブラウザは偽物)、これも `CI` があるときだけ流します。

`tests/installer.rs` は、MSI の元をどの OS でも確かめます: `install` と同じ値で登録し、同じスタートメニューのショートカットを置き、
今のユーザーだけに入り、UpgradeCode を変えず、自前のコードを動かさないこと など。`tests/windows/msi-install.test.ps1` は MSI を
今のユーザーに入れる・変える・上げる・外すので、`CI` があるとき (GitHub の runner) だけ流します。
`go test ./...` は Go の補助ツール (`release-notes`・`windows-dist`・`make-readme-svgs`) を試します。

### README の図

上のアニメーションは `go tool make-readme-svgs` (`cmd/make-readme-svgs`、Go の標準ライブラリだけ) が、どれも英語版と日本語版を作ります。SVG を手で直さず、`internal/readmesvg/` の Go コードを直します:

```sh
go tool make-readme-svgs          # SVG を書く
go tool make-readme-svgs --check  # 書かずに突き合わせる (CI)
```

### 依存の版

- `Cargo.lock` には、公開から 7 日以上たった版の crate だけを置きます。新しすぎる版は
  `cargo update -p <crate> --precise <版>` で下げます。
- `mise.toml`・`mise.lock` は Go と静的解析ツールを `minimum_release_age = "7d"` で固定します。
- `nix/flake.lock` は `nix run 'github:pollenjp/dotfiles?dir=nix#flake-lock-age' -- update nix` で上げます (公開から 7 日以上たった revision を選ぶ。素の `nix flake update` は使わない)。CI が見張ります。

### release を出す

1. `Cargo.toml` の版を決め、`CHANGELOG.md` にその版の節 `## <版> — <日付>` を足す。
2. tag `v<版>-rc.1` を push する。`release` の workflow が zip と MSI を作って試し、`CHANGELOG.md` の節を本文にした下書きの
   release (pre-release の印付き) を作る。中身を見てから、下書きと tag を消す
   (`gh release delete v<版>-rc.1 --cleanup-tag --yes` と `git tag -d v<版>-rc.1`)。
3. tag `v<版>` を push し、下書きの release を見てから公開する。

tag・`Cargo.toml` の版・`CHANGELOG.md` の節がそろわなければ、workflow は何も作らずに止まります。

### CI

GitHub Actions を、GitHub の runner だけで流します:

- `ci`: `windows-2025` で `cargo fmt --check`・clippy・試験 (build した exe とその窓の試験も)・MSVC の release build をし、
  zip と MSI を作って、MSI を runner のユーザーに入れる・変える・上げる・外すを試し、`.sha256` とともに artifact の
  `link-picker-windows-x64` に上げる。`ubuntu-latest` で `nix/flake.lock` の猶予と、devShell の試験と GNU の cross build を見る。
  文書だけの変更では流さない。
- `readme-images`: README の SVG とその alt が script と合うかを見る。
- `release-notes`: `Cargo.toml` の版で `go tool release-notes` が release の本文を作れるかを見る (`CHANGELOG.md`・`Cargo.toml`・tool を変えたとき)。
- `release`: tag `v*` で、下書きの release を作る ([release を出す](#release-を出す))。

## ライセンス

[MIT](LICENSE)
