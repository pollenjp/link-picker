# link-picker 履歴とシステムトレイ常駐・ショートカット設計

- **この文書**
  - 日付は 2026-12-22
  - ユーザーが承認した方針 (案 A トレイ分離型・履歴の保存と閲覧・システムトレイ常駐・グローバルショートカット・`Enter` / `Shift+Enter` の操作分担) の書き写しと、実装の細部・こちらの判断 (builder check) をまとめる
  - 前の設計 `2026-12-13-link-picker-design.md`・`2026-12-14-settings-design.md`・`2026-12-15-installer-design.md` の上に足す

## 1. 依頼と目的

- **依頼**
  - link-picker で開いたページを履歴として保存する機能を足す
  - system tray にアイコンを常駐させ、アイコンのクリックまたはグローバルショートカットから履歴ウィンドウを呼び出せるようにする
  - 主な用途は「さっき開いた URL を別の profile / desktop で開き直す」「元の profile のままもう一度開く」
- **承認済みの方針 (書き写し)**
  - **常駐構成は案 A (トレイ分離型)**: トレイ常駐プロセス (`link-picker --tray`) はトレイアイコン・グローバルショートカット・履歴ウィンドウ呼び出しに専念し、リンク押下時は従来どおり `link-picker --single-argument <URL>` が都度起動して開いた履歴をファイルへ記録する
  - **履歴ウィンドウのキー操作**: `Enter` (およびダブルクリック) = 選んで開き直す (既存の選ぶ窓を開く)、`Shift+Enter` = 元の profile のまま今の desktop で即開く
  - **グローバルショートカットの既定値**: `Ctrl+Alt+H` (設定画面と `--settings` CLI で変更・`off` にできる)

## 2. ゴール・ゴールでないもの・失敗とみなすもの

- **ゴール**
  - リンクを開くのに成功するたびに、`%APPDATA%\link-picker\history.json` へ外部通信なしで記録される
  - `link-picker --tray` で軽量な常駐トレイアイコンが動き、左クリックまたはグローバルショートカットで今の仮想デスクトップに履歴ウィンドウが素早く出る
  - 履歴ウィンドウから、1 操作で「選んで開き直す (`Enter`)」「元の profile のまま即開く (`Shift+Enter`)」「URL をコピー (`Ctrl+C`)」・絞り込み・個別削除・全消去ができる
  - `link-picker --history` で常駐なしでも履歴ウィンドウ単体を開ける
  - 履歴とトレイの設定 (`history`・`history-limit`・`history-hotkey`・`tray`) が、既存の設定層 (設定窓・`--settings` CLI) と同じ作法で読み書き・`check` できる
  - `install` / `uninstall` / MSI の更新・アンインストール時に、常駐トレイが exe をロックし続けないよう安全に終了できる
- **ゴールでないもの**
  - Web ページのタイトル (`<title>`) を HTTP で取得すること (外部通信をしない・認証が必要なページでは取れない)
  - リンク押下イベントを IPC で常駐プロセスへ集約すること (案 B は却下)
  - 複数 PC 間の履歴同期・ブラウザ自身の履歴の読み込み
  - 既定のアプリ設定の自動変更・非公開の仮想デスクトップ API の利用
- **失敗とみなすもの (動いても)**
  - `history.json` の破損・ロック競合・書き込み失敗によってリンクが開けなくなること
  - 常駐トレイが停止・未起動の状態でリンククリックや選ぶ窓が動かなくなること
  - 常駐トレイが残ったせいで `install` / `uninstall` が失敗し続けたり、`uninstall` 後に link-picker の `HKCU\...\Run` 登録が残ったり、他アプリの `Run` 値を消したりすること
  - 新しい外部 crate を不用意に追加したり、7 日猶予の依存ポリシーを破ること

## 3. 案

| 問い | 考えた案 | 選んだ案とわけ |
| --- | --- | --- |
| 常駐プロセスの役割 | (A) トレイ・ホットキー・履歴表示に専念し、リンク押下は従来どおり都度起動して `history.json` 経由で連携 (B) リンク押下も IPC で常駐へ集約する統合デーモン | **(A)** (承認済み)。既存の `picker.rs` / `open.rs` の安定性・仮想デスクトップ判定の単純さを保ち、常駐が落ちても主機能に影響しない |
| 履歴の既定操作 (`Enter`) | (a) `Enter` = 選んで開き直す / `Shift+Enter` = 元の profile で即開く (b) 逆 | **(a)** (承認済み)。別 profile / desktop での開き直しを最短にしつつ、元の profile での再オープンも 1 操作で呼べる |
| ショートカット既定値 | (a) `Ctrl+Alt+H` (b) `Win+Alt+H` (c) 既定 `off` | **(a)** (承認済み)。押しやすく、衝突時は設定で変更・`off` にできる |
| 履歴ファイルの形式 | (a) `%APPDATA%\link-picker\history.json` (JSON object + 原子的置換) (b) JSONL 追記 (c) SQLite | **(a)**。件数上限 (既定 500 件) の切り捨て・個別削除・全消去が単純で、既存の `settings.json` (mutex + 一時ファイル置換) と仕組みを揃えられ、外部 crate も増えない |
| 履歴の保存情報 | (a) URL・日時・ブラウザ/profile・desktop 名のみ (b) HTTP で `<title>` も取得 | **(a)**。外部通信ゼロで即保存でき、認証付きページでも安全 |

## 4. 履歴データ (`%APPDATA%\link-picker\history.json`)

```json
{
  "v": 1,
  "entries": [
    {
      "openedAt": "2026-12-22T09:50:12Z",
      "url": "https://example.com/docs",
      "browserId": "chrome/Profile 1",
      "browserExe": "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
      "profile": "Profile 1",
      "browserLabel": "Google Chrome · Work",
      "desktopName": "Desktop 2"
    }
  ]
}
```

- **置き場所と形式**: `%APPDATA%\link-picker\history.json` (BOM なし UTF-8 JSON)。`entries` は新しい順 (先頭が最新)。
- **記録のタイミング**: 選ぶ窓または履歴ウィンドウの「元の profile で開く」で **ブラウザの起動に成功したときだけ** 記録する (Esc キャンセルや起動失敗時は記録しない)。`history` 設定が `off` なら記録しない。
- **同じ URL の重複**: 同じ URL を別の profile や別時刻に開き直すことが主用途なので、開いた事実ごとに新しいエントリを先頭へ積む。
- **上限と切り捨て**: `history-limit` (既定 `500`、許容範囲 `1..=10000`) を超えた古いエントリは末尾から捨てる。
- **同時書き込み・破損耐性**:
  - 名前付き mutex `Local\link-picker-history` (最大 5 秒待ち、取れなくても続行) + 同一フォルダ一時ファイル (`history.json.<pid>.tmp`) への書き出し → `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)` で原子的置換する。
  - 読み込み時にファイルが無い・壊れている・不正なエントリが含まれる場合は、読めるエントリだけ残す (全体が読めなければ空)。
  - 履歴の保存失敗は、リンクを開く主処理の成功を覆さない (best-effort)。
- **時刻表現**: UTC RFC3339 (`YYYY-MM-DDTHH:MM:SSZ`)。外部 crate を足さず Win32 `GetSystemTime` / `SystemTimeToTzSpecificLocalTime` と自前のフォーマット・パースで実装する。

## 5. 履歴ウィンドウ (`link-picker --history`)

- **窓の形**: 素の Win32 API (PerMonitorV2 DPI・日英 `Lang` 対応・Windows UI フォント `lfMessageFont`・`src/win/icon.rs` のアプリアイコン)。
- **単一インスタンスと仮想デスクトップ**:
  - mutex `Local\link-picker-history-window`・class `LinkPickerHistory`。
  - すでに開いている場合は、カスタムメッセージ `LinkPickerHistoryReload` で既存の窓に「最新 `history.json` の再読み込み・今の仮想デスクトップへの移動 (可能な場合)・手前表示」を依頼する (別 desktop に残って見えない事態を防ぐため、`Vdm::move_to` または窓の非表示→再表示で今の desktop の手前へ出す)。
  - 新規表示時はカーソルのある画面の作業領域内でカーソル付近に配置する (`picker.rs` と同じ考え方)。
- **部品とレイアウト**:
  - 上部: 絞り込み欄 (`EDIT` コントロール。URL・`browserLabel`・`desktopName` の大文字小文字無視の部分一致で即フィルタ)
  - 中央: 履歴一覧 (`WC_LISTVIEWW`、`LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER`)。列は「時刻 (ローカル `MM/DD HH:MM`、当日なら `HH:MM`)」「ブラウザ・profile」「URL」。初期選択は先頭行 (直前の履歴)、初期フォーカスは一覧。
  - 下部: 選択中の URL 全文 (`STATIC` + `SS_ENDELLIPSIS`)・操作ヒント行・ボタン群 (`選んで開き直す`・`元の profile で開く`・`URL をコピー`・`削除`・`すべて消去`・`閉じる`)。
- **キー操作**:
  - `↑` / `↓`: 行の移動 (絞り込み欄で `↓` を押すと一覧へ移動)
  - `Enter` / ダブルクリック: **選んで開き直す** (`link-picker.exe --single-argument <URL>` を別プロセスで起動し、履歴ウィンドウを閉じる)
  - `Shift+Enter`: **元の profile のまま今の desktop で開く** (現在のブラウザ一覧から `browserId` または `browserExe` + `profile` で解決して `open::open_in_current_desktop` で開き、成功したら履歴にも記録して閉じる。元のブラウザ・profile が見当たらない場合は「選んで開き直す」へフォールバックする)
  - `Ctrl+C`: 選択中の URL をクリップボードへコピー
  - `Ctrl+F` / `/`: 絞り込み欄へフォーカス
  - `Delete`: 選択中の 1 件を履歴から削除 (一覧フォーカス時)
  - `Esc`: 絞り込み欄に文字があればクリア、無ければウィンドウを閉じる

## 6. システムトレイ常駐 (`link-picker --tray`) とグローバルショートカット

- **単一インスタンス**: mutex `Local\link-picker-tray`・隠しトップレベルウィンドウ class `LinkPickerTray`。すでに起動済みなら何もせず終了コード 0 で戻る。
- **トレイアイコン (`Shell_NotifyIconW`)**:
  - アイコンは `src/win/icon.rs` で exe に埋め込んだ resource ID 1 を `LoadImageW` で読み込み、読み込めなければ `IDI_APPLICATION` にフォールバックする。
  - `RegisterWindowMessageW("TaskbarCreated")` を受け取ったらアイコンを再登録する (Explorer 再起動耐性)。
  - 左クリックで履歴ウィンドウを開く (`link-picker.exe --history` を起動、または既に開いていれば手前へ出す)。
  - 右クリックでコンテキストメニューを表示 (`SetForegroundWindow` + `TrackPopupMenu` + `PostMessageW(hwnd, WM_NULL, ...)`):
    - `履歴を開く (<ショートカット>)` (既定太字)
    - `設定...` (`link-picker.exe --settings` を起動)
    - 区切り線
    - `終了` (`WM_CLOSE` を送って終了)
- **グローバルショートカット (`RegisterHotKey`)**:
  - 既定値 `Ctrl+Alt+H`。修飾キー (`Ctrl` / `Alt` / `Shift` / `Win`、1 つ以上必須) + 主キー (`A`-`Z`・`0`-`9`・`F1`-`F12`)。`MOD_NOREPEAT` を付ける。
  - 押下時は履歴ウィンドウを開く (トレイ左クリックと同じ動き)。
  - 登録に失敗 (他アプリと衝突) してもトレイ自体は落とし続けず、ツールチップとカスタムメッセージ `LinkPickerTrayStatus` 経由で設定画面に状態を伝える。
  - 設定変更時は、カスタムメッセージ `RegisterWindowMessageW("LinkPickerTrayReload")` を `LinkPickerTray` 窓へ `PostMessageW` し、トレイ側で `settings.json` を読み直してホットキー・言語・ツールチップを更新する。
- **安全な終了 (`--tray-quit` と `WM_CLOSE`)**:
  - `LinkPickerTray` の `WM_CLOSE` / `WM_ENDSESSION` はアイコン削除 (`NIM_DELETE`)・ホットキー解除 (`UnregisterHotKey`) を行って即座に終了する。
  - `link-picker --tray-quit` (および内部関数) は `FindWindowW(w!("LinkPickerTray"), None)` に `WM_CLOSE` を送り、終了を最大 3 秒待つ。常駐していなければ何もせず終了コード 0。

## 7. 設定 (`settings.json`・`--settings` CLI・設定の窓)

既存の設定層 (`src/settings/catalog.rs`・`file.rs`・`engine.rs`・`cli.rs`・`win/settings/window.rs`) に次の 4 項目と 2 操作を足す。

| 名前 | 種類 | 値 | 既定 | 置き場所 |
| --- | --- | --- | --- | --- |
| `history` | file | `on`・`off`・`default` | `on` | `settings.json` の `history` (`false` のときのみ書く) |
| `history-limit` | file | `1`〜`10000`・`default` | `500` | `settings.json` の `historyLimit` |
| `history-hotkey` | file | ホットキー文字列・`off`・`default` | `Ctrl+Alt+H` | `settings.json` の `historyHotkey` |
| `tray` | system | `on`・`off` | `off` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` の値 `LinkPicker` (`"<exe>" --tray`) + トレイプロセスの起動/終了 |

追加操作 (`--settings` サブコマンド):
- `link-picker --settings open-history`: 履歴ウィンドウを開く
- `link-picker --settings clear-history`: 履歴を全消去する

- **`tray` 設定の挙動**:
  - `on` の判定: `HKCU\...\Run` の `LinkPicker` がこの exe を `--tray` で起動するコマンドになっていること (試験時は `LINK_PICKER_TEST_REGISTRY` の下に書く)。他の exe で `--tray` を指せば `other-exe`、`--tray` でない値なら `foreign`、無ければ `missing`。
  - `set tray on`: `Run` に登録し、トレイが動いていなければ (試験時を除き) `link-picker.exe --tray` を起動する。`foreign` のときは他アプリの値を上書きせず失敗にする。
  - `set tray off`: `Run` の `LinkPicker` を消し (`foreign` なら触れず `already off`)、動いているトレイを終了する (試験時を除く)。
  - `settings.json` を書き換えたときは、動いているトレイへ再読み込みメッセージを送る (試験時を除く)。
- **設定の窓**:
  - 「履歴とトレイ」グループを追加: トレイ常駐 (サインイン時自動起動) チェックボックス、履歴を記録するチェックボックス、履歴を開くショートカットの編集と適用/無効化 (トレイ側で衝突していれば状態表示)、保存件数上限の編集と現在件数の表示、「履歴を開く」「履歴を消去」ボタン。

## 8. CLI・`install` / `uninstall`・MSI 連携

- **追加 CLI コマンド**:
  - `link-picker --history` (`history` も可): 履歴ウィンドウを開く
  - `link-picker --tray`: システムトレイに常駐する
  - `link-picker --tray-quit`: 動いているシステムトレイ常駐を終了する
- **`install` / `uninstall`**:
  - `install`: exe のコピー前に動いているトレイを終了させる (`--tray-quit` と同じ処理、試験時を除く)。コピー前にトレイが動いていた、または `Run` に link-picker の登録があった場合は、インストール後に `Run` のパスを新しい exe へ更新し (登録があった場合)、新しい exe でトレイを再起動する (試験時を除く)。
  - `uninstall`: 登録削除・`Run` 値削除の前に動いているトレイを終了させる (試験時を除く)。`Run` の `LinkPicker` 値が link-picker のものであれば消し、他アプリの値 (`foreign`) なら残す。`%APPDATA%\link-picker` の削除により `history.json` も消える。
- **MSI (`installer/windows/link-picker.wxs`)**:
  - 既存の制約 (per-user・UpgradeCode 不変・既存 Feature ID 不変・自前の custom action でコードを動かさない) を維持する。
  - トレイの隠しトップレベルウィンドウが `WM_CLOSE` で即終了する作りにより、MSI のアップグレード・アンインストール時の Restart Manager / ファイル置換に協力できる。
  - Windows Installer には「インストール時に書かなかった単一のレジストリ値だけをアンインストール時に消す」宣言的な表が存在しない (`RemoveRegistryValue` はインストール時に消す動作、`RemoveRegistryKey` は `Run` キー全体を消してしまうため使用不可)。そのため、既存の設計 (`2026-12-15-installer-design.md` §9) の「MSI の外で設定を on にしたものはアンインストール前に設定で off にする」方針に揃え、MSI で `tray` を有効にしていた場合はアンインストール前に設定で off にする旨を README に明記する。

## 9. モジュール構成と試験方針

- **Windows 非依存の芯 (`src/` 直下 — Linux / Windows 両方で `cargo test`)**:
  - `src/history.rs`: 履歴データの型・JSON パース/シリアライズ・上限切り捨て・追加・削除・部分一致フィルタ・UTC RFC3339 フォーマットとパース・元のブラウザ/profile 解決
  - `src/hotkey.rs`: ホットキー文字列のパース・正規化・修飾キーと仮想キーコードの対応・`off` / `default`
  - `src/cli.rs`: `--history`・`--tray`・`--tray-quit` のパース
  - `src/register.rs`: `HKCU\...\Run` の定数・`tray_command`・`tray_reg_state`
  - `src/settings/`: `catalog.rs`・`file.rs`・`engine.rs`・`fake.rs`・`cli.rs` に 4 項目と 2 操作を追加
  - `src/text/`: `history.rs` の新設と `cli.rs`・`settings.rs` への日英文言追加
- **Windows 実装 (`src/win/`)**:
  - `src/win/history_store.rs`: `history.json` の mutex 付き原子的読み書き・システム時刻取得・ローカル時刻表示
  - `src/win/history_window.rs`: Win32 履歴ウィンドウ・絞り込み・再オープン・クリップボードコピー・単一インスタンスと仮想デスクトップ移動
  - `src/win/tray.rs`: トレイ常駐・`Shell_NotifyIconW`・`RegisterHotKey`・`TaskbarCreated`・右クリックメニュー・`--tray-quit`・再読み込み通知・状態問い合わせ
  - `src/win/open.rs` / `picker.rs`: 開く成功時の履歴記録と、履歴からの直接起動ヘルパー
  - `src/win/settings/`: `tray` (`Run` レジストリ + トレイ起動/停止) と設定窓の「履歴とトレイ」セクション追加
- **試験**:
  - `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings`・`cargo test`・`cargo build --release` を Windows 上で通す。
  - `tests/settings.rs`・`tests/installer.rs` に新設定項目・`Run` キー・安全制約の試験を追加する (必ず `LINK_PICKER_TEST_REGISTRY` と一時 `APPDATA` を使い、実環境に触らない)。

## 10. こちらの判断 (builder check)

承認後にこちらで決めた細部 (PR 本文にも並べる):
1. **新規外部 crate は追加しない**: RFC3339 時刻変換・JSON 読み書き・Win32 クリップボード/トレイ/ホットキーは、既存の `serde_json`・`windows`・`windows-registry` と標準ライブラリだけで実装し、7 日猶予ルールとバイナリ軽量性を保つ。
2. **履歴記録のタイミング**: ブラウザ起動に成功したときのみ記録し、Esc キャンセルやエラー時は記録しない。記録自体の失敗でリンク起動を失敗扱いにしない。
3. **履歴の重複扱い**: 同じ URL を別 profile / 別時刻に開き直すのが主用途のため、重複マージせず新しいエントリを先頭へ積む。
4. **元の profile が見つからないときのフォールバック**: `Shift+Enter` (元の profile で即開く) の対象ブラウザ/profile が削除・アンインストールされていた場合はエラーで止めず、既存の選ぶ窓 (picker) を開いて別ブラウザを選べるようにする。
5. **設定窓のショートカット衝突通知**: `RegisterHotKey` は他アプリと衝突しうるため、トレイ常駐は落とさずツールチップで示すとともに、カスタムメッセージ `LinkPickerTrayStatus` (`SendMessageTimeoutW`) で設定画面にも衝突状態を伝える。
6. **MSI の既定機能と `Run` 値の扱い**: `tray` はユーザー設定 (`--settings set tray=on` または設定画面のチェック) で有効化する形とし、MSI インストールだけで勝手に常駐起動はしない。また Windows Installer にはインストール時に作っていない単一レジストリ値をアンインストール時に消す宣言的な手段が無い (`RemoveRegistryValue` はインストール時削除、`RemoveRegistryKey` は `Run` キーごと消すため不可) ため、自前 custom action なし制約を優先し、MSI 外で有効化した `tray` はアンインストール前に設定で off にする方針 (`2026-12-15-installer-design.md` §9 と同じ) とする。
7. **他アプリの `Run\LinkPicker` 値の保護**: `HKCU\...\Run` の `LinkPicker` 値が `--tray` を含まない他アプリの値 (`foreign`) だった場合、`set tray on` は上書きせず断り、`set tray off` と `uninstall` も消さずに残す (`start-menu` の `foreign` と同じ方針)。
8. **アプリアイコンの共有**: 先行して組み込まれた `src/win/icon.rs` (`assets/icon.ico` resource ID 1) を履歴ウィンドウ・トレイアイコンにも使い、読み込み失敗時は `IDI_APPLICATION` へフォールバックする。
