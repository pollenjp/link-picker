# link-picker 設定 (コマンドと窓) 設計

- **この文書**
  - 日付は 2026-12-14
  - ユーザーが承認した方針 (op-reason と同じ形の設定のコマンドと窓・その項目・窓の言語の切り替え・PR の分け方) の書き写しと、実装者が細部で決めたことをまとめる
  - 前の設計 `2026-12-13-link-picker-design.md` の上に足す
  - 倣うのは op-reason の設定の設計 (`2026-11-23-settings-design.md`) と言語の切り替えの設計 (`2026-11-15-language-toggle-design.md`)
- **PR の分け方**
  - この文書は 1 本目の PR (設定) の設計
  - 2 本目の PR (ユーザーごとの MSI と zip・tag からの Release) は、1 本目の merge の後に別の文書で設計する
  - 2 本目が頼る所 (ショートカットの形・登録の値・`registered` の比べ方) は §15 に書く

## 1. 依頼と目的

- **依頼**
  - op-reason と同じ形の設定 (コマンドと窓) を link-picker に足す
  - コマンドと窓は同じ層を通る
- **今のようす**
  - 設定は無く、前に選んだブラウザと profile の控え (`%APPDATA%\link-picker\state.json`) だけがある
  - 引数なしで起こすと、使い方の message box を出す
  - 窓の字は日本語だけ
  - 登録は `install` (exe を写して HKCU に登録する) と `uninstall` だけでできる
- **承認済みの方針 (書き写し)**
  - 設定の層は `link-picker --settings list|get|set|check` (op-reason と同じ形。`check` の終了コード・`--json` も)
  - 設定の窓は、引数なしで起こす・ダブルクリック・スタートメニューのショートカットで開き、ログオンごとに 1 つで、もう一度起こすと前に出す
  - 項目は 登録・言語・前の選択・ブラウザと profile・スタートメニュー (§4)
  - 言語は `en`・`ja`・`default` (Windows の表示言語に合わせる) で、選ぶ窓と設定の窓の字を両方にし、変えたらすぐ切り替える
  - 値の置き場所と形・窓の作り・字の表は、この文書で決める
  - 今の `state.json` を持つ人が、そのまま使えるようにする

## 2. ゴール・ゴールでないもの・失敗とみなすもの

- **ゴール**
  - 設定の一覧 (§4) の、どの設定にも同じ 3 つの操作 (今の値を読む・そうする・欲しい値と比べる) がある
  - コマンド (§6) は JSON と終了コードで「同じ」「違う」「失敗」を分け、script が `check` してから `set` でき、`set` を打ち直しても何も変わらない
  - 窓 (§7) は Windows の標準の部品で作り、すべての操作がコマンドと同じ層を通る
  - 選ぶ窓・設定の窓・コマンドの出力の字が、英語と日本語で切り替わる
- **ゴールでないもの**
  - 既定のブラウザを link-picker が切り替えること (Windows はアプリに既定を切り替えさせず、選ぶのはユーザー)
  - 設定の変更の記録 (op-reason の `log.jsonl` のような記録)
  - 英語と日本語のほかの言語・Firefox の profile・exe のアイコン
  - 開いている選ぶ窓の字を、言語を変えたときに替えること (選ぶ窓はリンクのたびに起こすので、次から効く)
  - インストーラーと Release (2 本目の PR)
- **失敗とみなすもの (動いても)**
  - リンクを開けなくなること: settings.json が壊れている・全部の行を隠したときも、選ぶ窓は出て開ける
  - link-picker が作っていないもの (同じ名前の別のショートカットなど) を変える・消すこと
  - 今の `state.json` を持つ人の前の選択が消える・読めなくなること
  - 選ぶ窓の出るのが遅くなること (リンクのたびに起こす)

## 3. 案

| 問い | 考えた案 | 選んだ案とわけ |
| --- | --- | --- |
| 共通の設定の仕方 | (a) settings.json だけ (b) 設定ごとに「読む・そうする・比べる」を持つ層を、ファイルと OS の上に置く (c) 面ごとに作る | **(b)** (承認済み)。登録・既定のブラウザ・ショートカットはファイルに載らず、(c) は面がずれる |
| 層の置き場 | (a) `src/win/` だけ (b) 一覧・値・ファイル・比べ方と決めごとを芯 (`src/settings/`) に置き、OS は trait の向こうにする | **(b)**。何をするか・断るかを Linux の `cargo test` で、偽の OS で試せる (op-reason と同じ) |
| 窓の部品 | (a) Win32 の標準の部品 (b) WebView2・egui などの窓 | **(a)**。選ぶ窓と同じ作りで、すぐ出て、依存の crate を足さない |
| 窓のプロセス | (a) その exe のプロセスで開く (b) op-reason のように、コンソールの無い別のプロセスを起こす | **(a)**。link-picker は GUI の exe (`windows_subsystem = "windows"`) なので、閉じるまで待つ端末が無い |
| 設定の置き場 | (a) `%APPDATA%\link-picker\settings.json` (b) `state.json` に混ぜる (c) レジストリ | **(a)**。`state.json` はリンクを開くたびに書くので分け、今の `state.json` の形を変えない。`%APPDATA%` (ローミング) は `state.json` と同じ |
| 言語の `default` | (a) Windows の表示言語 (b) op-reason のように英語 | **(a)** (承認済み)。今の日本語の利用者は、既定のまま日本語で使い続けられる |
| ブラウザと profile の行の名前 | (a) exe のパス (b) 知っているブラウザは表の短い名前、知らないブラウザは StartMenuInternet のキー | **(b)**。コマンドで打てる長さにする。exe のパスは版の更新や install の形 (per-user と per-machine) で変わりうる |

## 4. 設定の一覧

| 名前 | 種類 | 値 | 既定 | 置き場所 |
| --- | --- | --- | --- | --- |
| `lang` | file | `en`・`ja`・`default` | `default` (Windows の表示言語が日本語なら `ja`、ほかは `en`) | settings.json の `lang` |
| `remember-last` | file | `on`・`off` | `on` | settings.json の `rememberLast` |
| `browser.<行>` | file | `on` (選ぶ窓に出す)・`off` (隠す) | `on` | settings.json の `hidden` (隠す行の並び) |
| `browser-order` | file | 行の名前を `,` で区切った並び・`default` | `default` (今の並び) | settings.json の `order` |
| `registered` | system | `on`・`off` | なし | HKCU の `Software\Clients\StartMenuInternet\LinkPicker`・`Software\Classes\LinkPickerURL`・`Software\RegisteredApplications` の `LinkPicker` |
| `default-browser` | system (読むだけ) | `on`・`off` | なし | Windows の http と https の既定 |
| `start-menu` | system | `on`・`off` | `off` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk` |

`list` と窓には、設定でない情報と操作も並ぶ:

| もの | 中身 | 操作の語 |
| --- | --- | --- |
| 控え | 前に選んだブラウザと profile (`state.json`) | `forget-last` (控えを消す) |
| 既定のアプリの設定 | `ms-settings:defaultapps?registeredAppUser=LinkPicker` | `open-default-apps` (開く) |
| 版と置き場所 | 版と、動いている exe のパス | `open-folder` (exe のフォルダを Explorer で開く) |

- **file の設定**
  - settings.json に無ければ既定が効き、`set <名前> default` で消す
  - settings.json の受け付けない値は無視して既定を効かせ、`list` がそう言う (state `ignored`)
- **`browser.<行>` の行の名前**
  - 知っているブラウザ (Chromium 系) の名前は、知っているブラウザの表に足す短い名前 (§4.1)
  - 知らないブラウザ (Firefox など) の名前は、StartMenuInternet のキーの名前 (`Firefox-308046B0AF4A39CB` など)
  - profile のある行は `<ブラウザの名前>/<profile のフォルダ名>` (`chrome/Profile 1`)、profile の無い行はブラウザの名前だけ
  - 大文字小文字を区別せずに比べる
  - 今は無い行の名前も受け付ける (profile を作る前に隠しておける)
  - 同じ名前になる 2 つの行 (同じブラウザが 2 か所に入っているなど) は、同じ設定を分け合う
- **`browser-order`**
  - 並びに書いた行を前から順に並べ、書いていない行はその後ろに今の並び (ブラウザの表の順と profile の順) で置く
  - 前後の空白は捨て、同じ行を 2 度書いたら前のものだけを使う
  - 今は無い行の名前は、並びには残すが、選ぶ窓には出ない
- **`registered`**
  - `on` は、登録の値がこの exe (`set` を打った exe) を指していること
  - 値を比べるのは、働きにかかわるもの (リンクを開くコマンド・URL の結びつき・ProgID・StartMenuInternet・RegisteredApplications) だけにする
  - 見せる名前・説明・アイコンの違いは、違いに数えない (古い版の `install` が書いた日本語の説明も、そのまま `on`)
  - キーがどれも無ければ `off` (state `missing`)
  - ほかの exe を指していれば `off` で、state `other-exe` にその exe を添える
  - 値の一部だけがあれば `off` で、state `partial`
  - `set registered on` はこの exe で書き直し、`off` は 3 つのキーと値を消す (指している exe を問わない。名前で link-picker のものと分かる)
- **`default-browser`**
  - http と https の両方の既定が Link Picker (ProgID `LinkPickerURL`) なら `on`、ほかは `off`
  - `off` のとき、state にそれぞれの今の既定の ProgID を添える
  - 読むだけで、`set` に渡すと使い方の誤り (終了コード 2) にして、既定のアプリの設定で選ぶよう言う
- **`start-menu`**
  - `on` は、ショートカットがあり、この exe を `--settings` で起こすこと
  - 同じ形でほかの exe を指していれば `off` で、state `other-exe` (`set start-menu on` で作り直す)
  - `link-picker.exe` を `--settings` で起こさない同じ名前のショートカットは `foreign` で、作り直しも消しもしない

### 4.1 知っているブラウザの短い名前

| 名前 | 短い名前 |
| --- | --- |
| Google Chrome | `chrome` |
| Google Chrome Beta | `chrome-beta` |
| Google Chrome Dev | `chrome-dev` |
| Google Chrome Canary | `chrome-canary` |
| Microsoft Edge | `edge` |
| Microsoft Edge Beta | `edge-beta` |
| Microsoft Edge Dev | `edge-dev` |
| Microsoft Edge Canary | `edge-canary` |
| Brave | `brave` |
| Brave Beta | `brave-beta` |
| Brave Nightly | `brave-nightly` |
| Vivaldi | `vivaldi` |
| Chromium | `chromium` |

## 5. settings.json

```json
{"v":1,"lang":"ja","rememberLast":false,"hidden":["chrome/Profile 2","edge/Default"],"order":["chrome/Profile 1","chrome/Default"]}
```

- **置き場所と形**
  - `%APPDATA%\link-picker\settings.json` (控えの `state.json` の隣) に、BOM の無い UTF-8 の JSON で置く
  - `v` はファイルの形の版で 1
  - `lang` は `en`・`ja`、`rememberLast` は真偽、`hidden` と `order` は行の名前の文字列の並び
  - 無いフィールドは既定
- **読む**
  - ファイルが無い・JSON の object でないときは、全部が既定
  - object でないファイルは、`list` が file の設定に `broken` と出す (次の書き込みで置き換える前に分かるように)
  - 型の違う値・知らない値は、そのフィールドだけ既定にし、`list` が `ignored` と出す
  - 頭の BOM は飛ばし、UTF-8 でない字は置き換えて読む (読めない字のファイルは、object でないファイルと同じに扱う)
- **書く**
  - 書く人 (コマンドと設定の窓) は、ファイルを読み、自分のフィールドを変え、知らないフィールドを残して書く
  - 同じフォルダの一時ファイルに書いてから、元のファイルの上に名前を替えて置く (読む人が半端なファイルを見ない)
  - 書く間は名前付きの mutex `Local\link-picker-settings` を持ち、5 秒待っても取れなければ持たずに書く (止まった書き手が、ほかの書き手を止めないように)
  - 選ぶ窓は settings.json を読むだけで書かない
- **`state.json` との関係**
  - `state.json` の形と置き場所は変えない (今の控えは、そのまま次の選ぶ窓で効く)
  - `remember-last` が `off` のとき、選ぶ窓は控えを読まず書かない (前の選択を残さない)
  - `forget-last` は `state.json` を消す

## 6. コマンド

### 6.1 語

```text
link-picker --settings                             設定の窓
link-picker --settings help                        この使い方
link-picker --settings list [--json]               すべての設定: 今の値・既定・置き場所と今のようす
link-picker --settings get <名前> [--json]         1 つの設定の今の値
link-picker --settings set <名前> <値>             そうする。<名前>=<値> … で、いくつも
link-picker --settings check <名前>=<値> … [--json]  欲しい値と今の値を比べる
link-picker --settings forget-last                 控え (前の選択) を消す
link-picker --settings open-default-apps           既定のアプリの設定で Link Picker のページを開く
link-picker --settings open-folder                 この exe のフォルダを Explorer で開く
```

- **`--settings` の置き場所**
  - 最初の引数のときだけ効く (`link-picker` の後ろ)
  - 引数なしの `link-picker` も、設定の窓を開く (今の使い方の message box の代わり)
- **`set` の順**
  - 名前の並びによらず、file の設定を 1 度に書いてから、`registered`、`start-menu` の順にする
- **`<名前>=<値>` の割り方**
  - 最後の `=` で割る (値は `=` を含まない)
  - 同じ名前を 2 度書くと使い方の誤り
- **字**
  - 出す字は言語 (§9) に従い、名前・値・JSON はどちらの言語でも同じ

### 6.2 出力

- **`list`**
  - 1 つの設定に 1 行で、名前・今の値・既定・置き場所と今のようすを並べる
  - `browser.<行>` の行は、選ぶ窓に出る並び (`browser-order` を効かせたもの) で並べ、ようすの欄にブラウザと profile の見せる名前を出す
  - 最後に、控え・版と exe の置き場所・settings.json の置き場所を並べる
- **`get`**
  - 値だけを出す (`on`・`ja`・`chrome/Profile 1,chrome/Default`・`default`)
  - 読めなかった値は何も出さず、わけを 1 行出す
- **`check`**
  - 欲しい値ごとに 1 行で `same` か `different` と、今の値とわけを出す
  - 例: `registered: different: registered for C:\other\link-picker.exe`
- **`set`**
  - 変えたものごとに 1 行で、何をしたか (変えた・前からそう・できなかったとわけ) を出す

`--json` (`list`・`get`・`check`):

```json
{"v":1,"same":false,"settings":[{"name":"registered","kind":"system","wanted":"on","value":"off","default":null,"same":false,"state":"other-exe","detail":{"exe":"C:\\other\\link-picker.exe"},"where":"HKCU\\Software\\Clients\\StartMenuInternet\\LinkPicker"}]}
```

- `state` は短い符号 (`ok`・`missing`・`ignored`・`broken`・`other-exe`・`partial`・`foreign`・`not-default`・`unreadable`)
- `same` と `wanted` は `check` だけに出る
- `list --json` は `info` に控え・版・exe・settings.json の置き場所を足す
- `browser.<行>` の `detail` には、行の見せる名前 (`label`) と、今その行があるか (`present`) を入れる

### 6.3 終了コード

| コマンド | 0 | 1 | 2 |
| --- | --- | --- | --- |
| `check` | どの値も欲しいとおり | 違う値がある | 使い方の誤り、または読めない値がある |
| `set`・`forget-last`・`open-default-apps`・`open-folder` | した (どの値も頼んだとおり) | できなかったものがある (それぞれわけを出す。ほかはした) | 使い方の誤り (何もしていない) |
| `get` | 読めた | — | 使い方の誤り、または読めない |
| `list`・`help` | 読めた (読めない値は、その行で言う) | — | 使い方の誤り |

- `check` は op-reason と同じく `diff`・`cmp` に倣う (0 同じ・1 違う・2 困った)
- 出力の出し先と字の code page は、今の CLI と同じ (§10 の前の設計の「出力の出し先」)

## 7. 設定の窓

### 7.1 開き方

- **開く口**
  - 引数なしで起こす (エクスプローラーでのダブルクリック・端末で `link-picker`)
  - `link-picker --settings`
  - スタートメニューのショートカット (`start-menu`。exe を `--settings` で起こす)
- **ログオンごとに 1 つ**
  - 窓は名前付きの mutex `Local\link-picker-settings-window` を持つ
  - 2 つ目のプロセスは、窓の class (`LinkPickerSettings`) で 1 つ目の窓を探して前に出し、終わる
  - 1 つ目の窓がまだ無い (作っている途中・閉じた直後) ときは、10 秒まで待って探し直す

### 7.2 窓の形

ふつうの窓 (フォーカスを取り、タスクバーに出る) で、大きさは変えられない。字は言語 (§9) に従う。

```text
Link Picker の設定                                                   [_][x]
┌ 登録 ───────────────────────────────────────────────────────────────┐
│ ブラウザとして: この exe で登録してあります                              │
│ 既定のブラウザ: Link Picker (http・https)                                │
│ [既定のアプリの設定を開く]  [登録し直す]  [登録を外す]                   │
└──────────────────────────────────────────────────────────────────────┘
┌ 言語 ───────────────────────────────────────────────────────────────┐
│ 窓とコマンドの言葉  [Windows の表示言語に合わせる (日本語)       ▼]      │
└──────────────────────────────────────────────────────────────────────┘
┌ 前の選択 ───────────────────────────────────────────────────────────┐
│ [x] 前に開いたブラウザと profile を選んでおく                            │
│ 控え: Google Chrome · 仕事                               [控えを消す]   │
└──────────────────────────────────────────────────────────────────────┘
┌ ブラウザと profile ─────────────────────────────────────────────────┐
│ チェックを外した行は、選ぶ窓に出しません。                               │
│ ┌────────────────────────────────────────────────┐  [上へ]           │
│ │[x] Google Chrome · 仕事  a@example.com         │  [下へ]           │
│ │[ ] Google Chrome · 個人                        │  [元の並びに戻す] │
│ │[x] Microsoft Edge · 試験                       │                   │
│ └────────────────────────────────────────────────┘                   │
└──────────────────────────────────────────────────────────────────────┘
┌ スタートメニューと置き場所 ─────────────────────────────────────────┐
│ [x] スタートメニューに Link Picker (この設定の窓) を置く                 │
│ 版 0.1.0 · C:\Users\<you>\AppData\Local\Programs\link-picker\link-picker.exe │
│                                                        [フォルダを開く] │
└──────────────────────────────────────────────────────────────────────┘
<最後にしたことの結果>                                         [閉じる]
```

- **部品**
  - comctl32 の版 6 (manifest で入れてある)・Per-Monitor V2 の DPI・Windows の UI の字体 (`lfMessageFont`)
  - group box と押しボタンとチェックボックス (`BUTTON`)・言語の `COMBOBOX` (`CBS_DROPDOWNLIST`)・行の `SysListView32` (report 形・列の見出しなし・`LVS_EX_CHECKBOXES`・1 行だけ選ぶ)・字の `STATIC`
  - Tab の順とキーはダイアログと同じ (`IsDialogMessage`)、Esc と「閉じる」で閉じる
- **置き場所と大きさ**
  - カーソルのある画面の作業領域の真ん中に出す
  - 大きさは DPI で決め、`WM_DPICHANGED` で字と並びを作り直す
- **操作**
  - どの部品も §6 と同じ層 (`set` と操作の語) を呼ぶ
  - 結果は窓の下の行に出し、できなかったときはわけを出す
  - 窓が前に出たとき (`WM_ACTIVATE`) と、操作のたびに読み直す (コマンドで変えた値も映る)
- **登録の行**
  - 「ブラウザとして」は `registered` のようす (この exe で登録してある・登録していない・ほかの exe で登録してある (その exe)・登録が欠けている)
  - 「既定のブラウザ」は `default-browser` のようすで、Link Picker でないときは「既定のアプリの設定で Link Picker を選ぶ」と添える
  - 「登録し直す」は `set registered on`、「登録を外す」は `set registered off`、「既定のアプリの設定を開く」は `open-default-apps`
  - 登録していないときは「登録を外す」を押せなくし、「登録し直す」の字を「登録する」にする
- **言語の行**
  - 選べるのは `English`・`日本語`・`Windows の表示言語に合わせる (<今の言語>)` (英語では `Same as Windows (<今の言語>)`)
  - 選んだらすぐ `set lang …` を書き、窓の題とすべての字を替えて並べ直す
- **前の選択**
  - チェックボックスは `remember-last`
  - 控えの行は、控えのブラウザと profile の見せる名前 (今の行に無ければ exe とフォルダ名) か「なし」
  - 「控えを消す」は `forget-last` (控えが無いときは押せない)
- **ブラウザと profile**
  - 全部の行 (隠した行も) を選ぶ窓の並びで出し、チェックが入った行が選ぶ窓に出る
  - チェックを付け外しすると `set browser.<行> on|off` を書く
  - 「上へ」「下へ」は選んだ行を 1 つ動かし、今出ている全部の行の並びを `browser-order` に書く
  - 「元の並びに戻す」は `set browser-order default`
  - 行の字は、選ぶ窓の行と同じ「ブラウザ · profile  メール」で、頭の数字は付けない
- **スタートメニューと置き場所**
  - チェックボックスは `start-menu` で、`foreign` のときは押せなくし、わけを出す
  - 版と exe のパスの行と、「フォルダを開く」(`open-folder`)

## 8. 選ぶ窓への効き方

- **行**
  - `browser-order` で並べ、`browser.<行>` が `off` の行を除いてから、頭の数字 (1〜9) を付ける
  - 除くと 1 行も残らないときは、隠した行も出す (リンクを開けなくならないように)
- **初めの選択**
  - `remember-last` が `on` なら、今までどおり控えの行を選んでおく (隠した行なら、同じブラウザの出ている最初の行、無ければ 1 行目)
  - `off` なら 1 行目を選んでおき、開いても控えを書かない
- **字**
  - 起こしたときの言語 (§9) で出す

## 9. 言語

- **決め方**
  - settings.json の `lang` が `en`・`ja` なら、それ
  - 無い・`default`・受け付けない値なら、Windows の表示言語 (`GetUserDefaultUILanguage` の主言語が日本語なら `ja`、ほかは `en`)
- **言語に従うもの**
  - 選ぶ窓・設定の窓・message box
  - コマンドの出力 (`--help`・`--list`・`install`・`uninstall`・`--settings` の文・誤りの文)
  - 名付けていない desktop の名前 (「デスクトップ N」・`Desktop N`)
- **従わないもの**
  - `--settings` の名前・値・JSON の符号
  - レジストリに書く見せる名前と説明 (英語の 1 つに決める。2 本目の PR の MSI と同じ値にするため)
- **字の表**
  - 字は `src/text/` (選ぶ窓は `picker.rs`、コマンドは `cli.rs`、設定は `settings.rs`) に、言語ごとの表 (構造体の定数と、引数を取る関数) として集める
  - README の図の script (`docs/images/make_readme_svgs.py`) は、選ぶ窓の字をこの表から写して突き合わせる
  - 英語の選ぶ窓の字:

| もの | 日本語 | 英語 |
| --- | --- | --- |
| 題 | リンクを開く — link-picker | Open a link — link-picker |
| 左の見出し | 開くブラウザ | Browser and profile |
| 右の見出し | 開く desktop | Desktop |
| キーの案内 | ↑↓ 選ぶ　Tab・←→ 列を移る　数字 その番号の行を選ぶ　Enter 開く　Esc やめる | ↑↓ select   Tab, ←→ other list   digit: that row   Enter open   Esc cancel |
| ボタン | 開く・やめる | Open・Cancel |
| この desktop | この desktop (<名前>) | This desktop (<名前>) |
| 名前の無い desktop | デスクトップ N | Desktop N |

## 10. install・uninstall の変わり方

- **`install`**
  - 今の手 (写す・この写しで登録する・既定のアプリの設定を開く) に、スタートメニューのショートカット (写した exe を `--settings` で起こす) を置く手を足す
  - 名前の同じ `foreign` のショートカットがあれば、置かずにそう言う
- **`uninstall`**
  - 今の手 (登録を消す・`%APPDATA%\link-picker` を消す・置き場所を消す) に、link-picker のショートカット (`link-picker.exe` を `--settings` で起こすもの) を消す手を足す
  - `%APPDATA%\link-picker` には settings.json も入るので、設定も消える
- **登録の説明**
  - レジストリに書く説明 (`ApplicationDescription`) を、英語の `Asks which browser profile and virtual desktop to open each link in` に替える (§9)
  - 前の版の日本語の説明は、`registered` の比べ方 (§4) では違いに数えない

## 11. 安全

- すべて動かした利用者の権限で、管理者の権限なしに動く (manifest の `asInvoker`)
- 書くのは HKCU の link-picker の名前のキーと、`%APPDATA%` の下の link-picker のファイルとショートカットだけ
- 既定のブラウザは読むだけで、既定のアプリの設定を開くまでにする
- `foreign` のショートカットは変えない・消さない
- 外のプログラム (Explorer・設定の画面) には、コマンドの文字列に組まずに、引数として渡す (`ShellExecuteW` の file と parameters)

## 12. 試験

- **Linux (芯の `cargo test`)**
  - 一覧・名前と値の読み・値の字
  - settings.json の読み (無い・壊れた・object でない・知らない値) と書き (知らないフィールドを残す)
  - 偽の `System` で、`list`・`get`・`set`・`check` と操作の語を、§4 の state ごとに確かめる
  - コマンドの引数の読み・出力・JSON・終了コードを、両方の言語で確かめる
  - 選ぶ窓の行 (`browser-order` と `browser.<行>`・全部隠したとき)・初めの選択 (`remember-last`)
  - 字の表 (両方の言語に同じ項目がある)
- **Windows の CI (`tests/settings.rs`。GitHub の runner)**
  - 置き場所を替える口 (§13) で一時フォルダと一時のレジストリのキーに向け、build した exe を起こす
  - file の設定の `set`・`get`・`check` と settings.json の中身・終了コード
  - `registered` の on と off・`default-browser` の読み (一時のキーに置いた UserChoice で)・`start-menu` の on と off (一時の `%APPDATA%` に .lnk ができる)
  - `install` と `uninstall` (一時の置き場所で)
  - 窓が開く・2 つ目のプロセスは窓を増やさずに終わる・`WM_CLOSE` で閉じる
- **手元 (この WSL の interop)**
  - cross build した exe を、置き場所を替える口で一時フォルダに向けて起こし、設定の窓を目で見る
  - 本物の登録・既定のブラウザ・スタートメニュー・控え・置き場所には向けない

## 13. 試験のための置き場所を替える口

- **ファイル**
  - settings.json・state.json・スタートメニューの .lnk は `APPDATA`、置き場所とブラウザの User Data は `LOCALAPPDATA` の環境変数から作る (今と同じ)
  - 試験はこの 2 つを一時フォルダに向ける
- **レジストリ**
  - 環境変数 `LINK_PICKER_TEST_REGISTRY` があれば、登録のキーの読み書きと、既定のブラウザの読みを、`HKCU\<その値>` の下でする
  - そのとき既定のブラウザは、`HKCU\<その値>\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\<http|https>\UserChoice` の `ProgId` から読む
  - `install` は、この口があるとき既定のアプリの設定を開かない
  - ブラウザの一覧 (StartMenuInternet の読み) は、この口があっても本物を読む (読むだけ)
  - 試験の名前の口で、CI の外でも効く (手元の interop で本物の登録に触れずに試すため)

## 14. 文書と図

- **README (英語と日本語)**
  - 節「Settings」(「設定」) を足す (窓の図・コマンド・設定の一覧・終了コード)
  - 「窓の字は日本語だけ」を、言語の設定の説明に直す
  - 使い方の節の選ぶ窓の字を、README の言語の字にする
  - `install`・`uninstall`・コマンドの表を、ショートカットと設定に合わせて直す
- **図**
  - 選ぶ窓の動く SVG (`readme-1-pick`) は、英語版の図に英語の選ぶ窓を、日本語版の図に日本語の選ぶ窓を描く
  - 設定の窓の図 (`readme-2-settings`) を足し、同じ script で英語と日本語の 2 枚を作る
  - profile の名前は架空のものにする
  - `--check` は、どちらの図の字も `src/text/` に今もあるかを確かめる

## 15. 2 本目の PR (インストーラー) に渡すこと

- **スタートメニューのショートカット**
  - 名前 `Link Picker.lnk`・置き場所 `%APPDATA%\Microsoft\Windows\Start Menu\Programs`
  - 対象は exe、引数は `--settings`、作業フォルダは exe のフォルダ、説明は `Link Picker settings`、表示はふつう (GUI の exe なので、最小化で起こすと設定の窓が最小化で開く)
  - MSI が同じ形で置けば、入れた直後の `get start-menu` は `on`
- **登録の値**
  - MSI の Registry の表は、`src/register.rs` の `registration` と同じキーと値を書く (説明は英語の 1 つ)
  - 入れた直後に、入れた exe で `check registered=on` が 0 を返すことを、MSI の試験で確かめられる
- **入れ終えた後の案内**
  - 設定の窓は、既定のブラウザが Link Picker でないとき、既定のアプリの設定を開くボタンと案内を出す

## 16. 実装者に任せること

- 窓の部品の並びと大きさ (§7.2 の中で)・コマンドと窓の文の言い回し・state の符号の細部・trait の切り方・待つ時間 (書いてあるもの以外)
- 決めたことは下の表に足す

## 17. 実装者が決めたこと

この表の「(builder check)」は、spec を読んだ subagent が挙げた点を、こちらで決めたもの。

| 決めたこと | わけ |
| --- | --- |
| 既定のブラウザは `IApplicationAssociationRegistration::QueryCurrentDefault(scheme, AT_URLPROTOCOL, AL_EFFECTIVE)` で読み、`UserChoice` の `ProgId` は試験の口があるときだけ読む (builder check) | シェルが開くときに使う既定を返す。新しい Windows 11 では `UserChoice` が古いまま残ることがある |
| ほかの exe を指す link-picker のショートカットは、`start-menu on` で作り直し、`off` で消す。`foreign` は `on` で断り、`off` では前から `off` と扱う (builder check) | 形で link-picker のものと分かるショートカットだけを触る |
| 読めない settings.json (使用中などの I/O の誤り) は上書きせず、file の設定の `set` を失敗にする。置き換えるのは JSON の object でないファイルだけ (builder check) | 読めないだけのファイルを、既定で書き潰さない |
| `browser-order` の `check` は、大文字小文字・前後の空白・重なりを問わずに比べる (builder check) | `set` が同じ形に寄せて書くので、`check` してから `set` で終わりがそろう |
| 行の名前は大文字小文字を区別せずに比べ、同じ名前になる行は `list` と窓で 1 行にまとめる | Windows のフォルダ名とレジストリのキーは大文字小文字を区別しない |
| settings.json は既定の値を書かない (`set remember-last on` は、そのフィールドを消すのと同じ) | 同じ設定が 1 つの形になり、`v` と知らないフィールドだけが残る |
| file の設定の書き手は、mutex `Local\link-picker-settings` を 5 秒まで待ち、取れなければ持たずに書く | 止まった書き手が、ほかの書き手を止めない (op-reason と同じ) |
| 字の表は `src/text/` の 4 つの file (`mod.rs` の言語と字の幅・`picker.rs`・`cli.rs`・`settings.rs`) に分けた | 選ぶ窓・コマンド・設定で、直す所を分ける |
| 選ぶ窓の英語の字は §9 の表のとおり。コマンドの英語の字も表に足した | 英語の利用者が、英語の Windows で既定のまま読める |
| コマンドの出力の出し先は、プロセスで 1 度だけ決める | 親のコンソールにつなぐのは 1 度しかできず、`--settings` の出力と誤りを続けて出すため |
| 設定の窓は `WS_CLIPCHILDREN` を付けず、group box を最後に作って中の部品の下に置く | group box は枠と見出しだけを描く。Tab の順は作った順になる |
| 行のチェックの付け外しは `LVN_ITEMCHANGED` の中で書かず、窓に `WM_APP + 1` を置いて、通知を返した後に書いて詰め直す | 通知の中で行を消して詰め直すと、ListView が自分の通知の途中で行を失う |
| 窓の下の行には、最後にしたことの文 (コマンドの `set` と同じ文) を出す | 窓とコマンドが同じ層を通ることが、そのまま見える |
| 窓は大きさを変えられず、折り返す文 (既定のブラウザの案内・結果の行) の高さに合わせて、左上を保って大きさを替える | 字の言語や結果の長さで、中身がはみ出さない |
| 「登録を外す」は、登録が無いとき (`missing`) だけ押せなくする | ほかの exe の登録や欠けた登録も、窓から外せる |
| `install` はスタートメニューのショートカットを置き、試験の口があるときは既定のアプリの設定を開かない。`uninstall` は link-picker のショートカットを消し、`foreign` は残す | MSI の既定 (スタートメニューに置く) とそろえ、試験の CI で設定の画面を開かない |
| 試験の口 `LINK_PICKER_TEST_REGISTRY` は CI の外でも効く。Windows の試験の窓の試験だけは `CI` があるときに流す | 手元の interop で本物の登録に触れずに試せる。窓はログオンごとに 1 つなので、机の上で利用者の窓を閉じない |
| README の英語の図には英語の選ぶ窓を描き、設定の窓の図 (`readme-2-settings`) を足した。図の字は `src/text/` から写し、`--check` が突き合わせる | 英語版と日本語版の README が、それぞれの言語の窓を見せる |
| exe のパスは長い名前 (`GetLongPathNameW`) にそろえる: 動いている exe・`install` が登録する写し・ショートカットの対象 (読むときは環境変数を広げた形で読む) (review) | 同じ exe を 8.3 の短い名前のパス (GitHub の runner の `%TEMP%` など) と長い名前のパスで比べても、同じと分かるように |
| 試験の口 `LINK_PICKER_TEST_REGISTRY` があるのに使えない (空・空白と `\` だけ・Unicode でない) ときは、登録の読み書きと既定のブラウザの読みを誤りにし、本物のレジストリへ戻らない (review) | 渡し方の誤りで、毎日使う PC の本物の登録を替えないように |
| 名前を替えた exe (`link-picker (1).exe` など) が置いたショートカットも、対象が動いている exe なら link-picker のものと読む (review) | ブラウザが重なった名前で落とした exe からも、`start-menu` を付け外しできるように |
| settings.json の一時ファイルの名前にプロセスの ID を入れる (review) | mutex を待ちきれずに 2 つの書き手が並んでも、一時ファイルを分け合わない |
| 設定の窓は、言語の選び場所の `CBN_SELCHANGE` の中で項目を詰め直さず、窓に `WM_APP + 2` を置いて後で替える。押せなくする部品にフォーカスがあれば、先に次の部品へ移す。部品を作れなかったときは、窓から `App` を外してから窓を閉じる (review) | 部品の通知の中で、その部品の中身を替えない。押せない部品にフォーカスが残るとキーが効かない。消えた `App` を窓の手続きが読まない |
| Windows の試験は、一時フォルダを長い名前で作り、exe を待つ長さに上限を置き、窓の試験で起こした子は標準の入出力を持たせずに落とすと止める。名前を替えた exe と、空の試験の口 (CI だけ) の試験を足した (review) | runner の短い名前の `%TEMP%` で試験が外れない。落ちた試験が CI の job を 30 分止めない |
| 手元の確かめは、cross build した exe を `WSLENV` で一時の `APPDATA`・`LOCALAPPDATA` と試験の口に向けて起こし、`--settings list --json` の置き場所が一時の所を指すのを確かめてから、file の設定・ショートカット・窓を試した。レジストリに書く試験は CI に任せた | 利用者が毎日使う PC の、本物の登録と既定のブラウザを変えない |
