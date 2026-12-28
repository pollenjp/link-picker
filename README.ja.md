# <img src="docs/images/icon.svg" alt="" width="56" height="56" align="absmiddle"> link-picker

English: [README.md](README.md)

> **非公式のツールです。** link-picker は個人のプロジェクトです。Google・Microsoft や、そのほかの対応ブラウザの開発元が制作・承認・サポートしているものではありません。Google Chrome は Google LLC の商標です。Microsoft Edge と Windows は Microsoft
> グループの企業の商標です。そのほかの名前は、それぞれの所有者の商標である場合があります。

link-picker は、リンクをクリックするたびに、開くブラウザのプロファイルと仮想デスクトップ (以下「デスクトップ」) を選べる、Windows 用の小さなアプリです。既定のブラウザにしておくと、開き方を選ぶ「選択ウィンドウ」が現在のデスクトップに表示され、「開く」ボタンがカーソルの下に来ます。既定では、リンクもそのデスクトップで開きます。

![アニメーション: デスクトップ 2 のチャットアプリで https://example.com/ のリンクをクリックすると、link-picker の選択ウィンドウが同じデスクトップに表示され、「開く」ボタンがカーソルの下に来る。上部には URL が強調表示される。左の列「開くブラウザ」には、丸いアバターとブラウザのバッジが付いたプロファイルのカード (1 仕事・Google Chrome、2 個人・Google Chrome、3 テスト・Microsoft Edge)、右の列「開くデスクトップ」にはデスクトップのカードが並び、「現在」のバッジが付いたデスクトップ 2 が先頭で選ばれている。↓ キーで 2 の個人 (Google Chrome) に移り、Enter か、その場のクリックで開くと、個人のプロファイルの Chrome のウィンドウがデスクトップ 2 の前面に開く。画面の下の帯にはデスクトップ 1〜3 が並び、デスクトップ 1 にも Chrome のウィンドウがあるが、現在のデスクトップは最初から最後まで 2 のまま。](docs/images/readme-1-pick.ja.svg)

- **すべてのプロファイルを一覧表示。** 対応する Chromium 系ブラウザのプロファイルを、ブラウザごとの `Local State` ファイルから読み取って一覧表示します: Google Chrome と Microsoft Edge (それぞれ Beta・Dev・Canary も)・Brave (Beta・Nightly も)・Vivaldi・Chromium。ほかのブラウザは 1 行ずつ表示します。
- **Windows 11 になじむ選択ウィンドウ。** Windows のダーク / ライトテーマに自動で追従し、URL のドメインを強調表示します。各行にはプロファイル画像 (無い場合はテーマカラーの頭文字アバター) とブラウザのミニバッジを表示します。
- **既定では現在のデスクトップで開く。** 現在のデスクトップにあるそのプロファイルのウィンドウか、現在のデスクトップの新しいウィンドウで開きます。link-picker を使わない場合、既定のブラウザは最後に使ったウィンドウ (ほかのデスクトップにあることもあります) で開き、Windows がそのデスクトップに切り替わってしまいます
  (ほかのブラウザには URL だけを渡し、どのウィンドウで開くかはブラウザが決めます)。
- **ほかのデスクトップも選べる。** ほかのデスクトップを選ぶと、そこに切り替えてから開きます。
- **キーボードで操作できる。** ↑↓・Tab・数字・Enter・Esc で操作します。前回使ったプロファイルが選ばれているので、Enter だけで開けます。
- **もう一度クリックするだけでも開ける。** 「開く」ボタンがカーソルの下に来るので、マウスだけで操作するときは、その場でもう一度クリックすれば開けます。
- **履歴とシステムトレイ常駐。** 開いたリンクをローカルの `%APPDATA%\link-picker\history.json` に外部通信なしで記録します。`link-picker --history` やシステムトレイ常駐 (`tray=on`)・グローバルショートカット (`Ctrl+Alt+H`) から履歴ウィンドウをすぐに呼び出し、別のプロファイル / デスクトップで開き直す (`Enter`) ことも、元のプロファイルのまますぐに開く (`Shift+Enter`) こともできます。
- **設定。** 設定ウィンドウでもコマンドでも、同じ設定ができます: 登録・言語 (英語か日本語)・選択ウィンドウに表示する行とその並び順・履歴とトレイの設定など。
- **インストーラー。** 管理者権限の要らないユーザー単位の MSI と、zip があります (どちらも SHA-256 のチェックサム付き)。

## 必要なもの

- Windows 11 の x64 版 (Windows 10 では動作を確認していません)
- Windows にブラウザとして登録されているブラウザ (ブラウザのインストーラーが `StartMenuInternet` に登録したもの)。対応する Chromium 系ブラウザはプロファイルごとに 1 行、ほかのブラウザ (Firefox など) は 1 つにつき 1 行で表示します。Chromium 系以外のブラウザには、URL だけを渡して起動します。
- ウィンドウとコマンドの表示言語は、英語か日本語です。[設定](#設定)で選ばなければ、Windows の表示言語に合わせます。

## インストール

[最新のリリース](https://github.com/pollenjp/link-picker/releases/latest) から、インストーラー
`link-picker-windows-x64.msi` か zip `link-picker-windows-x64.zip` を、その `.sha256` ファイルと一緒にダウンロードします。
[GitHub CLI](https://cli.github.com/) (`gh`。先に `gh auth login` でサインインしておきます) を使うなら、PowerShell で次のように実行します:

```powershell
gh release download --repo pollenjp/link-picker --pattern 'link-picker-windows-x64.msi*' --dir "$env:TEMP\link-picker"
cd "$env:TEMP\link-picker"
```

zip の場合は `link-picker-windows-x64.zip*` と指定し、以下のファイル名も zip に読み替えてください。ファイルを開く前に SHA-256 を確認し、一致しなければ中止します:

```powershell
$f = 'link-picker-windows-x64.msi'
$want = (Get-Content "$f.sha256" -Raw).Split(' ')[0]
if ((Get-FileHash $f -Algorithm SHA256).Hash -ne $want) { throw "SHA-256 differs: $f" }
```

Linux・WSL では `sha256sum -c link-picker-windows-x64.msi.sha256` で同じことができます。

MSI にも exe にもコード署名はありません。MSI を開くと SmartScreen にブロックされることがあります (「Windows によって PC が保護されました」と表示されたら、
**詳細情報** → **実行**)。スマート アプリ コントロールが有効な PC では、Windows が起動を許可しないことがあります。

### インストーラー (MSI) を使う

`link-picker-windows-x64.msi` を開き、インストールする機能を選びます。管理者権限なしで、現在のユーザーだけにインストールされます。インストール先は
`%LOCALAPPDATA%\Programs\link-picker` です (ほかのフォルダも選べます)。

| 機能 (`ADDLOCAL` での名前) | 既定 | 内容 |
| --- | --- | --- |
| Link Picker (`Core`) | 必須 | `link-picker.exe`・README・ライセンスをインストールする |
| Register as a browser (`Registration`) | オン | `install` と同じキーで、現在のユーザーのブラウザとして登録する ([下記](#zip-を使う)) |
| Start menu shortcut (`StartMenuShortcut`) | オン | スタートメニューに Link Picker ([設定ウィンドウ](#設定)を開く) を追加する |
| Desktop shortcut (`DesktopShortcut`) | オフ | 同じショートカットをデスクトップに作成する |
| Add to PATH (`UserPath`) | オフ | インストール先をユーザーの `PATH` に追加する (ターミナルから `link-picker --settings` を実行するため) |

続けて、既定のブラウザにします。スタートメニューの Link Picker を開いて **既定のアプリの設定を開く** を押し、表示された画面で
**HTTP** と **HTTPS** の既定を Link Picker にします。既定のブラウザを変更できるのはユーザーだけです (Windows はアプリによる
変更を認めておらず、link-picker も変更しようとしません)。

- **サイレントインストール。** `msiexec /i link-picker-windows-x64.msi /qn /norestart` で既定の機能をインストールします。機能を選ぶなら
  `ADDLOCAL=Core,Registration,StartMenuShortcut,UserPath` (例) を、ほかのフォルダにインストールするなら
  `INSTALLFOLDER=<フォルダ>` を追加します。PowerShell では
  `Start-Process msiexec.exe -ArgumentList '/i link-picker-windows-x64.msi /qn /norestart' -Wait -PassThru` で、完了を
  待って終了コードを受け取れます (0 か、link-picker のウィンドウが exe を使用中で、再起動後に完了する場合は 3010)。`/norestart` を付けないと、
  再起動の必要なサイレントインストールは PC を再起動します。
- **更新。** 新しいバージョンの MSI を実行すると、インストール済みのバージョンと入れ替わります。選んだ機能とインストール先は引き継がれます。先に設定ウィンドウを閉じてください。
- **機能の変更。** **設定 → アプリ → インストールされているアプリ** の Link Picker の **変更** か、インストールに使った MSI で
  `msiexec /i link-picker-windows-x64.msi /qn /norestart ADDLOCAL=<追加する機能> REMOVE=<削除する機能>` を実行して変更します。新しいバージョンの
  MSI を使うと更新になり、そのとき `ADDLOCAL` は指定した機能だけをインストールするので、残したい機能をすべて指定してください。
- **`install` との併用。** MSI でインストールしている場合、`link-picker install` と `link-picker uninstall` は何も変更せず、エラーで終了します
  (インストール・更新・アンインストールは MSI で行います)。以前 `link-picker install` でインストールした PC で MSI を実行すると、MSI が同じフォルダ・同じ登録・
  同じショートカットを引き継ぎます。MSI でほかのフォルダにインストールした場合は、`%LOCALAPPDATA%\Programs\link-picker` の古いコピーを
  手動で削除してください。
- **設定との併用。** MSI は、修復・更新のときに選んだ機能を元に戻し、アンインストールのときに削除します。MSI を使わずに設定で on にしたもの (MSI で選ばなかった登録・スタートメニューのショートカットや、システムトレイの自動起動 `tray`) は MSI の管理対象になりません。アンインストールする前に設定で off にするか、**変更** で機能を追加してください。

### zip を使う

zip のブロックを解除してから展開し、`install` を実行します:

```powershell
Unblock-File .\link-picker-windows-x64.zip
Expand-Archive .\link-picker-windows-x64.zip -DestinationPath .
& .\link-picker-windows-x64\link-picker.exe install | Out-String
```

続けて、`install` が開く **設定** の画面 (既定のアプリ → Link Picker) で、**HTTP** と **HTTPS** の既定を Link Picker にします。

`install` は次のことを行います:

- exe を `%LOCALAPPDATA%\Programs\link-picker\link-picker.exe` にコピーする
- コピーした exe を、現在のユーザーだけのブラウザとして登録する (管理者権限は不要):
  `HKCU\Software\Clients\StartMenuInternet\LinkPicker`・`HKCU\Software\Classes\LinkPickerURL`・
  `HKCU\Software\RegisteredApplications` の値 `LinkPicker`
- スタートメニューに Link Picker (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk`。[設定ウィンドウ](#設定)を開く) を追加する
- `ms-settings:defaultapps?registeredAppUser=LinkPicker` を開く

link-picker は GUI のプログラムなので、PowerShell は終了を待ちません。`| Out-String` を付けると、終了を待って出力を順番どおりに表示します。

exe を自分でビルドする場合は、[ビルド](#ビルド)を参照してください。

## 使い方

### プロファイルとデスクトップを選ぶ

アプリでリンクをクリックすると、選択ウィンドウが現在のデスクトップの最前面に表示され、「開く」ボタンがカーソルの下に来ます。Windows のダーク / ライトテーマに自動で追従し、上部に URL のドメインを強調表示します。

- 左の列「開くブラウザ」には、プロファイルごとのカードが、[設定](#設定)で選んだ行と並び順で表示されます。プロファイル画像 (無い場合はテーマカラーの頭文字) とブラウザのミニバッジ、1 段目にプロファイル名、2 段目に `<メールアドレス> · <ブラウザ名>` (メールアドレスが無い場合は `<ブラウザ名>`) を表示します
- 右の列「開くデスクトップ」には、現在のデスクトップ (`現在` のバッジ付き) が先頭に、その後にほかのデスクトップがタスク ビューの順に並びます

| キー | 動作 |
| --- | --- |
| ↑ ↓ | 行を選ぶ |
| Tab・← → | もう一方の列に移動する |
| 1〜9 | ブラウザの列ではその番号の行、デスクトップの列ではその番号のデスクトップ (タスク ビューの N 番目) を選ぶ |
| Enter・ダブルクリック | リンクを開く |
| Esc | 何も開かずにウィンドウを閉じる |

- 前回開いたリンクのブラウザとプロファイル、それと現在のデスクトップが、はじめから選ばれています。link-picker はリンクを開くたびに、そのブラウザとプロファイル (デスクトップは保存しません) を `%APPDATA%\link-picker\state.json` に保存します (設定の `remember-last` を off にすると保存しません)。
- カーソルは「開く」の上にあるので、はじめから選ばれているものでよければ、リンクをクリックした所でもう一度クリックします。ウィンドウはカーソルから左上へ広がるように表示されるので、画面の左や上のほうで場所が足りないときは、代わりにカーソルをボタンの上へ動かします。設定の `open-button-at-cursor` を off にすると、ウィンドウはカーソルを中心に表示され、カーソルは動きません。
- リンクをダブルクリックしても、選ぶ前に開いてしまうことはありません。ウィンドウが表示された直後 (Windows のダブルクリックの速度が既定なら 0.5 秒足らず) は、ボタンがマウスのクリックを受け付けません。キーはすぐに使えます。
- 選択ウィンドウでは IME がオフになるので、数字キーでいつでも行を選べます。
- アプリが独自に決めたブラウザで開くリンク (Windows の一部やアプリの一部は Microsoft Edge で開きます) は、既定のブラウザを通らないので、link-picker には渡されません。

### 開いたページの履歴とシステムトレイ常駐

link-picker でリンクを開くたびに、URL・日時・ブラウザとプロファイル・デスクトップをローカルの `%APPDATA%\link-picker\history.json` に記録します (上限 `history-limit` の既定は 500 件、`history=off` で記録を止められます)。

履歴ウィンドウは `link-picker --history`・設定ウィンドウの **履歴を開く**・またはシステムトレイから開けます:

- 設定ウィンドウの **システムトレイに常駐する (サインイン時に自動起動)** (または `link-picker --settings set tray on`) を有効にすると、軽量なトレイ常駐プロセス (`link-picker --tray`) が動き、サインイン時にも自動で起動します。
- トレイアイコンの左クリック、またはグローバルショートカット (既定は `Ctrl+Alt+H`。`history-hotkey` で変更や `off` も可能) で、現在のデスクトップに履歴ウィンドウが表示されます。
- トレイアイコンの右クリックメニューから、履歴を開く・設定を開く・終了が選べます。

| 履歴ウィンドウのキー | 動作 |
| --- | --- |
| ↑ ↓ | 行を選ぶ (絞り込み欄で ↓ を押すと一覧に移動する) |
| Enter・ダブルクリック | **選んで開き直す**: 選択ウィンドウを開き、別のプロファイルやデスクトップで開き直す |
| Shift+Enter | **元のプロファイルで開く**: 元のブラウザとプロファイルのまま、現在のデスクトップですぐに開く (見つからない場合は選択ウィンドウを開く) |
| Ctrl+C | 選択中の URL をクリップボードへコピーする |
| Ctrl+F・`/` | 絞り込み欄に移動する (URL・ブラウザ / プロファイル・デスクトップ名の部分一致。大文字と小文字は区別しない) |
| Delete | 選択中の 1 件を履歴から削除する |
| Esc | 絞り込み欄に文字があればクリアし、無ければ閉じる |

### アンインストール

**MSI でインストールした場合。** **設定 → アプリ → インストールされているアプリ** で Link Picker をアンインストールするか、インストールに使った MSI で
`msiexec /x link-picker-windows-x64.msi /qn /norestart` を実行します。ファイル・登録・MSI のショートカット・`PATH` の項目を削除し、設定と前回の選択
(`%APPDATA%\link-picker`) は、再インストールに備えて残します。もう使わない場合は、そのフォルダを手動で削除してください。

**`install` でインストールした場合。** `uninstall` を実行します:

```powershell
& "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe" uninstall | Out-String
```

登録・link-picker のスタートメニューのショートカット・設定と前回の選択 (`%APPDATA%\link-picker`)・コピーした exe
(`%LOCALAPPDATA%\Programs\link-picker`) を削除します。実行中の exe は自分自身を削除できないので、`uninstall` を実行した exe は先に自分を
`%TEMP%\link-picker-uninstalled-<プロセス ID>.exe` へ移動し、手動で削除するまでそこに残ります。zip を展開したフォルダも残ります。

続けて、**設定 → アプリ → 既定のアプリ** で既定のブラウザを選び直します。

### コマンド

| コマンド | 動作 |
| --- | --- |
| `link-picker <URL>` | `http`・`https` の URL を開くための選択ウィンドウを表示する (Windows は `link-picker --single-argument <URL>` で起動する) |
| `link-picker --history` | 開いたページの履歴ウィンドウを開く (`history` も可) |
| `link-picker --tray` | システムトレイに常駐し、グローバルショートカットを有効にする |
| `link-picker --tray-quit` | システムトレイへの常駐を終了する |
| `link-picker --list` | 何も変更せずに一覧を表示する: ブラウザとプロファイル・デスクトップ・現在のデスクトップ・ブラウザのウィンドウ (それぞれのプロファイルとデスクトップ。タイトルは表示しない)。サインインしているプロファイルのメールアドレスも含まれるので、出力を人に見せる前に消すこと |
| `link-picker --settings …` | 設定を表示・変更する ([設定](#設定)) |
| `link-picker install`・`link-picker uninstall` | MSI を使わずにインストール・アンインストールする ([インストール](#zip-を使う)・[アンインストール](#アンインストール))。MSI でインストールしている場合は使えない |
| `link-picker --help`・`link-picker --version` | 使い方・バージョンを表示する |
| `link-picker` | 設定ウィンドウを開く (exe のダブルクリックも同じ) |

## 設定

![アニメーション: link-picker の設定ウィンドウ (日本語)。項目は、登録 (この exe で登録済みで、既定のブラウザは Link Picker)・言語・選択ウィンドウ (前回使ったブラウザとプロファイルを選んでおく・「開く」ボタンの上にマウスカーソルが来るように表示する)・ブラウザとプロファイル (Google Chrome · 仕事、Google Chrome · 個人、Microsoft Edge · テスト。それぞれにチェックボックス)・履歴とトレイ・スタートメニューとファイルの場所。Microsoft Edge · テスト のチェックを外すと、選択ウィンドウにその行が表示されなくなる。続けて言語で English を選ぶと、ウィンドウの表示がすぐに英語に切り替わる。](docs/images/readme-2-settings.ja.svg)

設定ウィンドウは、スタートメニュー (Link Picker)・`link-picker.exe` のダブルクリック・`link-picker --settings` で開きます。
ログオン セッションごとに 1 つだけ開き、もう一度開くと、すでにあるウィンドウが前面に表示されます。変更はすぐに反映されます。ウィンドウは前面に表示されるたびに読み直すので、コマンドで変更した内容も反映されます。

- **登録。** この exe がブラウザとして登録されているか、`http` と `https` の既定が Link Picker かを表示します。
  **既定のアプリの設定を開く** で Windows の設定の Link Picker のページを開き、そこで既定にします。
  **登録し直す**・**登録を解除する** は、`install`・`uninstall` と同じように、登録の書き込みと削除をします (exe のコピーや削除はしません)。
- **言語。** English・日本語・Windows の表示言語に合わせる (既定)。ウィンドウとコマンドの表示言語がすぐに切り替わります。
- **選択ウィンドウ。** 前回使ったブラウザとプロファイルを選んでおくかどうか (**前回の選択を消去** で、保存した選択を消去できます) と、「開く」ボタンの上にマウスカーソルが来るように表示するかどうか。
- **ブラウザとプロファイル。** チェックを外した行は、選択ウィンドウに表示されません。**上へ**・**下へ** で並び順を変えます。すべての行のチェックを外すと、選択ウィンドウにはすべての行が表示されます。
- **履歴とトレイ。** システムトレイ常駐 (サインイン時に自動起動)・履歴の記録・履歴を開くグローバルショートカットの変更と無効化・保存件数上限と現在の件数・履歴を開く / 消去。
- **スタートメニューとファイルの場所。** このウィンドウを開くスタートメニューのショートカット・バージョン・exe のフォルダ。

### コマンドで設定する

`link-picker --settings` で、スクリプトからも同じ設定ができます:

| コマンド | 動作 |
| --- | --- |
| `link-picker --settings list [--json]` | すべての設定の現在の値・既定値・状態を表示する |
| `link-picker --settings get <名前> [--json]` | 指定した設定の現在の値を表示する |
| `link-picker --settings set <名前> <値>`・`… set <名前>=<値> …` | 設定を変更する |
| `link-picker --settings check <名前>=<値> … [--json]` | 現在の値と比べる: 終了コードは、すべて一致すれば 0、一致しないものがあれば 1、指定の誤りか読み取れない値があれば 2 |
| `link-picker --settings forget-last` | 前回の選択を消去する |
| `link-picker --settings open-default-apps`・`… open-folder` | 既定のアプリの設定の Link Picker のページ・exe のフォルダを開く |
| `link-picker --settings open-history`・`… clear-history` | 履歴ウィンドウを開く・履歴をすべて消去する |
| `link-picker --settings help` | コマンドと設定の一覧を表示する |

| 設定 | 値 | 既定値 | 保存先 |
| --- | --- | --- | --- |
| `registered` | `on`・`off` | — | `HKCU` の登録 ([インストール](#インストール))。この exe で登録する |
| `default-browser` | `on`・`off` (読み取り専用) | — | Windows の `http` と `https` の既定 |
| `lang` | `en`・`ja`・`default` | `default` | `%APPDATA%\link-picker\settings.json` |
| `remember-last` | `on`・`off` | `on` | `settings.json` |
| `open-button-at-cursor` | `on`・`off` | `on` | `settings.json` |
| `history` | `on`・`off`・`default` | `on` | `settings.json` |
| `history-limit` | `1`〜`10000`・`default` | `500` | `settings.json` |
| `history-hotkey` | `<キー>` (例: `Ctrl+Alt+H`)・`off`・`default` | `Ctrl+Alt+H` | `settings.json` |
| `browser.<行>` | `on`・`off` | `on` | `settings.json` |
| `browser-order` | `<行>,<行>,…`・`default` | `default` | `settings.json` |
| `start-menu` | `on`・`off` | `off` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk` |
| `tray` | `on`・`off` | `off` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`LinkPicker`) とトレイ常駐プロセス |

- 行の名前は、ブラウザと (あれば) プロファイルのフォルダ名です: `chrome/Default`・`edge/Profile 1`。
  対応する Chromium 系ブラウザには短い名前があり (`chrome`・`chrome-beta`・`chrome-dev`・`chrome-canary`・`edge` とその各チャネル・`brave`・`brave-beta`・`brave-nightly`・`vivaldi`・`chromium`)、ほかのブラウザは `StartMenuInternet` のキーの名前です。`list` ですべての行を表示できます。
- `browser-order` は、指定した行をその順で先頭に並べ、ほかの行をその後ろに通常の順で並べます。
- `set` は、`settings.json` の設定をまとめて書き込んでから、登録、ショートカットの順に処理します。同じ内容でもう一度実行しても、何も変わりません。できなかったものがあれば終了コードは 1 になり、その行に理由を表示します。
- `default-browser` は読み取り専用です。既定のブラウザを選べるのはユーザーだけで、既定のアプリの設定で選びます。
- `remember-last` を off にすると、前回の選択も保存しません。
- `open-button-at-cursor` が on なら、選択ウィンドウは「開く」ボタンがカーソルの下に来るように表示されます。off なら、カーソルを中心に表示されます。
- `settings.json` の不明なフィールドはそのまま残し、無効な値は既定値として扱います。
- コマンドの表示言語も `lang` に従います。名前・値・JSON はどちらの言語でも同じです。

たとえば PowerShell では次のように使います:

```powershell
$lp = "$env:LOCALAPPDATA\Programs\link-picker\link-picker.exe"
& $lp --settings check registered=on default-browser=on | Out-String
& $lp --settings set lang=ja "browser.edge/Default=off" | Out-String
```

## 仕組み

link-picker は、文書化されて公開されている Windows の API だけを使います。Windows のビルドごとに ID が変わる、文書化されていない仮想デスクトップの
インターフェイス (`IVirtualDesktopManagerInternal` など) は使いません。

- **ブラウザとしての登録。** `install` と MSI は、ブラウザと同じ形で link-picker を登録します (`StartMenuInternet` の capabilities と、
  `http`・`https` の URL associations・ProgID・`RegisteredApplications`)。既定にする操作は、Windows の設定でユーザーが行います。
  Chrome・Edge と同じく、登録するコマンドは `"<exe>" --single-argument %1` です。link-picker は生のコマンドラインの残りを
  1 つの URL として読み取るので、引用符を含む URL で引数を追加することはできません。`http`・`https` の URL だけを受け付け、Chromium 系ブラウザには `--` の後ろに渡します。
- **ブラウザとプロファイル。** ブラウザは `StartMenuInternet` (HKLM・その 32 ビットのビュー・HKCU) から読み取ります。対応する
  Chromium 系ブラウザのプロファイルは、`User Data` フォルダの `Local State` ファイルの `profile.info_cache` から、プロファイル画像のファイル名やテーマカラーとあわせて読み取ります。
- **選択ウィンドウ。** Win32・Windows 11 の DWM 属性・Direct2D・DirectWrite・WIC で描画し、Windows の `AppsUseLightTheme` に自動で追従します。プロファイル画像とブラウザ本体の exe アイコンはバックグラウンドスレッドで非同期にデコードするため、最初は代わりのアバターですぐに表示し、読み込みが終わり次第差し替えます。
- **「開く」をカーソルの下に表示。** link-picker は、「開く」ボタンがカーソルの位置に来るようにウィンドウを配置し、その画面の作業領域に収めます。ウィンドウはボタンから左上へ広がるので、画面の左や上のほうではこの配置に収まりません。そのときはカーソルをボタンの上へ動かします (`SetCursorPos`)。ダブルクリックの 2 回目のクリックは、1 回目から Windows のダブルクリックの間隔 (`GetDoubleClickTime`。既定は 0.5 秒) 以内に来ます。そのため、リンクをクリックしてからその間隔の間と、ウィンドウが表示されてから少なくともその半分の間は、ボタンがマウスのクリックを受け付けません (リンクをクリックした時刻には、link-picker が起動する前の最後の入力の時刻を使います)。
- **デスクトップ。** 並び順と名前は、エクスプローラーが `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops` に保存するレジストリの値から読み取ります。これは文書化されたインターフェイスではなく、変わることがあります。現在のデスクトップは、レジストリの値
  `CurrentVirtualDesktop` を、link-picker 自身のウィンドウがあるデスクトップ (`IVirtualDesktopManager::GetWindowDesktopId`) で確かめて決めます。
- **現在のデスクトップで開く。** 対応する Chromium 系ブラウザでは、link-picker は選んだブラウザの exe のトップレベルウィンドウを調べ、ウィンドウごとのプロファイルを AppUserModelID
  (`SHGetPropertyStoreForWindow`) で見分けます (たとえば `Chrome.UserData.Profile1` は、プロファイルのフォルダ `Profile 1` です)。その
  プロファイルのウィンドウが現在のデスクトップにあれば (`IVirtualDesktopManager`)、そのウィンドウを前面に表示し (最小化されていれば元に戻し)、
  `--profile-directory=<フォルダ> -- <URL>` でブラウザを起動します。ブラウザはそのウィンドウにタブを開きます。ウィンドウが無いか、0.5 秒以内に前面に表示されなければ `--new-window` を追加し、新しいウィンドウが現在のデスクトップに開きます。ほかのブラウザでは、現在のデスクトップにそのブラウザのウィンドウがあれば前面に表示し、URL だけを渡して起動します。
- **ほかのデスクトップで開く。** `MoveWindowToDesktop` で移動できるのは、自分のプロセスのウィンドウだけです。そこで link-picker は、透明にした自分のウィンドウをそのデスクトップに移動して前面に表示し、Windows は前面のウィンドウがあるデスクトップに切り替わります。1 秒以内に切り替わらなければ、
  Ctrl+Win+← か → を必要な回数だけ押します (`SendInput`)。切り替わったら、上と同じように開きます。
- **前面に表示する。** プログラムが自分のウィンドウを前面に表示できるのは、限られた場合だけです。link-picker のウィンドウは最前面に表示されます。ブラウザを起動した後は、ブラウザのウィンドウが前面に表示されるか、起動したプロセスが (実行中のブラウザに URL を渡して) 終了するまで、最長 5 秒待ちます。

設計ドキュメント (日本語) は
[docs/superpowers/specs/2026-12-13-link-picker-design.md](docs/superpowers/specs/2026-12-13-link-picker-design.md)、設定については
[docs/superpowers/specs/2026-12-14-settings-design.md](docs/superpowers/specs/2026-12-14-settings-design.md)、インストーラーとリリースについては
[docs/superpowers/specs/2026-12-15-installer-design.md](docs/superpowers/specs/2026-12-15-installer-design.md)、履歴とトレイ常駐については
[docs/superpowers/specs/2026-12-22-history-tray-design.md](docs/superpowers/specs/2026-12-22-history-tray-design.md)、選択ウィンドウのモダンな UI とプロファイルアイコンについては
[docs/superpowers/specs/2026-12-26-modern-picker-ui-design.md](docs/superpowers/specs/2026-12-26-modern-picker-ui-design.md)、「開く」をカーソルの下に表示することについては
[docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md](docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md) にあります。

## ビルド

1 つの Rust クレートです。Windows に依存しないコアが `src/` (テストは Linux でも実行できます)、Win32 の呼び出しが `src/win/`
(`windows` クレートを使用) にあります。

- **Windows (MSVC) でビルドする。** rustup と Visual Studio Build Tools (C++ のツール) があれば `cargo build --release` でビルドできます。ツールチェーンは
  `rust-toolchain.toml` のバージョンを rustup がインストールします。exe は `target\release\link-picker.exe` です。
- **Linux・WSL でビルドする (Nix でクロスビルド)。** `nix/` の flake の devShell に、Rust と MinGW-w64 があります。リポジトリの
  ルートで次のように実行します:

  ```sh
  nix develop "path:$PWD/nix" --command cargo build --release --target x86_64-pc-windows-gnu
  ```

  exe は `target/x86_64-pc-windows-gnu/release/link-picker.exe` です。`path:` は `nix/` だけを読むので、リポジトリは
  Nix ストアにコピーされません。

### zip と MSI

Go (`mise.toml` で固定) を使います。MSI には、Windows の PowerShell 7 と [WiX Toolset v3.14](https://github.com/wixtoolset/wix3/releases) も使います:

```powershell
go tool windows-dist --exe target\release\link-picker.exe --out dist
.github\scripts\windows-msi.ps1 -Zip dist\link-picker-windows-x64.zip -Out dist
```

`go tool windows-dist` (`cmd/windows-dist`。Go の標準ライブラリだけを使用) は、exe が `Cargo.toml` のバージョンかどうかを確認して zip を作ります。
`windows-msi.ps1` は、その zip から `installer/windows/link-picker.wxs` で MSI を作るので、2 つの中身は同じになります。どちらも `.sha256` ファイルを書き出します。CI は、WiX が
入っている GitHub の `windows-2025` ランナーで実行します。

### テスト

```sh
nix develop "path:$PWD/nix" --command cargo test
nix develop "path:$PWD/nix" --command cargo clippy --all-targets --target x86_64-pc-windows-gnu -- -D warnings
```

`cargo test` は、コアのテスト (URL・引数・`Local State`・デスクトップの ID・AppUserModelID・ブラウザに渡す引数・登録の値・選択ウィンドウの行と表示位置・擬似的な OS で実行する設定とそのコマンド)
をどの OS でも実行します。Windows では、さらに `tests/settings.rs` を実行します。ビルドした exe を、`APPDATA` と `LOCALAPPDATA` に一時フォルダを、`LINK_PICKER_TEST_REGISTRY` に `HKCU` の下の一時的なキーを指定して起動するので、実際の登録・設定・スタートメニューには触れません。設定ウィンドウのテストは、環境変数 `CI` があるときだけ実行します。`tests/picker.rs` は、選択ウィンドウを表示してマウスを動かし、クリックするので (ブラウザはダミーです)、これも `CI` があるときだけ実行します。

`tests/installer.rs` は、MSI のソースをどの OS でも確認します: `install` と同じ値で登録すること、同じスタートメニューのショートカットを作成すること、
現在のユーザーだけにインストールすること、UpgradeCode を変えないこと、独自のコードを実行しないことなど。`tests/windows/msi-install.test.ps1` は、MSI を
現在のユーザーにインストール・変更・更新・アンインストールするので、`CI` があるとき (GitHub のランナー) だけ実行します。
`go test ./...` は Go の補助ツール (`release-notes`・`windows-dist`・`make-readme-svgs`) をテストします。

### README の図

上のアニメーションは、英語版も日本語版も `go tool make-readme-svgs` (`cmd/make-readme-svgs`。Go の標準ライブラリだけを使用) で作ります。SVG を直接編集せず、`internal/readmesvg/` の Go コードを変更してください:

```sh
go tool make-readme-svgs          # SVG を書き出す
go tool make-readme-svgs --check  # 書き出さずに比較する (CI)
```

### 依存関係

- `Cargo.lock` には、公開から 7 日以上たったバージョンのクレートだけを入れます。新しすぎるものは
  `cargo update -p <クレート> --precise <バージョン>` で下げます。
- `mise.toml`・`mise.lock` は Go と静的解析ツールを `minimum_release_age = "7d"` で固定します。
- `nix/flake.lock` は `nix run 'github:pollenjp/dotfiles?dir=nix#flake-lock-age' -- update nix` で更新します (公開から 7 日以上たったリビジョンを選びます。`nix flake update` をそのまま使わないでください)。CI でも確認します。

### リリース

1. `Cargo.toml` のバージョンを決め、`CHANGELOG.md` にそのバージョンの節 `## <バージョン> — <日付>` を追加する。
2. タグ `v<バージョン>-rc.1` を push する。`release` ワークフローが zip と MSI を作ってテストし、`CHANGELOG.md` の節を本文にした下書きの
   リリース (プレリリースのマーク付き) を作る。内容を確認してから、下書きとタグを削除する
   (`gh release delete v<バージョン>-rc.1 --cleanup-tag --yes` と `git tag -d v<バージョン>-rc.1`)。
3. タグ `v<バージョン>` を push し、下書きのリリースを確認してから公開する。

タグ・`Cargo.toml` のバージョン・`CHANGELOG.md` の節がそろっていなければ、ワークフローは何も作らずに止まります。

### CI

GitHub Actions を、GitHub が提供するランナーだけで実行します:

- `ci`: `windows-2025` で `cargo fmt --check`・clippy・テスト (ビルドした exe とそのウィンドウのテストも)・MSVC のリリースビルドを実行する。続けて
  zip と MSI を作り、MSI をランナーのユーザーでインストール・変更・更新・アンインストールして、`.sha256` と一緒にアーティファクト
  `link-picker-windows-x64` としてアップロードする。`ubuntu-latest` で `nix/flake.lock` の経過日数と、devShell でのテストと GNU のクロスビルドを確認する。
  文書だけの変更では実行しない。
- `readme-images`: README の SVG とその代替テキスト (alt) が、作成ツールの出力と一致するかを確認する。
- `release-notes`: `Cargo.toml` のバージョンで `go tool release-notes` がリリースの本文を作れるかを確認する (`CHANGELOG.md`・`Cargo.toml`・ツールを変更したとき)。
- `release`: タグ `v*` で、下書きのリリースを作る ([リリース](#リリース))。

## ライセンス

[MIT](LICENSE)
