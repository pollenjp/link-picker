# link-picker ポップアップ (選ぶ窓) の現代風 UI 刷新とプロファイルアイコン表示設計

- **この文書**
  - 日付は 2026-12-26
  - ユーザーが承認した方針 (案 A: Win32 + Windows 11 DWM + Direct2D / DirectWrite / WIC カスタム描画・Windows テーマ自動追従・プロファイルアイコンの非同期読み込み) の書き写しと、実装の細部・こちらの判断 (builder check) をまとめる
  - 前の設計 `2026-12-13-link-picker-design.md`・`2026-12-14-settings-design.md`・`2026-12-15-installer-design.md`・`2026-12-22-history-tray-design.md` の上に足す

## 1. 依頼と目的

- **依頼**
  - URL をクリックしたときに出るポップアップ画面 (選ぶ窓: `src/win/picker.rs`) を、もっとスタイリッシュな色合い・現代風の UI にアップグレードする
  - ブラウザ・プロファイルを選択するとき、そのプロファイルで使われているアイコンも表示できるようにする
- **承認済みの方針 (書き写し)**
  - **描画方式は案 A**: 素の Win32 ウィンドウ + Windows 11 DWM (`DwmSetWindowAttribute`) + Direct2D / DirectWrite / WIC によるカスタム描画へ刷新する
  - **テーマ**: Windows のダーク / ライト設定 (`AppsUseLightTheme`) に自動追従する
  - **プロファイルアイコンの非同期読み込み**: 画像のデコードやアイコン抽出で初回表示を遅らせないよう、先にウィンドウを表示してフォールバックのアバターを出し、バックグラウンドスレッドで読み込んだアイコンが届き次第再描画する

## 2. ゴール・ゴールでないもの・失敗とみなすもの

- **ゴール**
  - リンク押下時の選ぶ窓が、現行と同等の起動速度 (数十 ms) を保ったまま、Windows 11 に馴染む洗練されたモダン UI で表示される
  - Windows のダーク / ライトテーマに自動で追従し、タイトルバー・枠線・背景・カード・アクセント色・テキストコントラストが統一される
  - 各ブラウザ行にプロファイルアイコンが表示される:
    - Chromium 系で GAIA / プロファイル画像 (`gaia_picture_file_name` 等) がある行: 丸型クリップしたプロファイル画像 + 右下にブラウザ本体の exe アイコンのミニバッジ
    - Chromium 系でプロファイル画像が無い行: `Local State` のテーマカラー (`profile_highlight_color` / `default_avatar_fill_color`) を背景にした丸型イニシャルアバター + 右下にブラウザ本体の exe アイコンのミニバッジ
    - 非 Chromium ブラウザ (Firefox 等): ブラウザ本体の exe アイコン
  - プロファイル画像・ブラウザアイコンの読み込みはバックグラウンドスレッドで非同期に行い、初回表示をブロックしない
  - 既存のキーボード操作 (`↑↓`・`Tab`・`←→`・`1〜9`・`Enter`・`Esc`・IME 無効化)・マウス操作 (クリック・ダブルクリック・ホイールスクロール)・PerMonitorV2 DPI・`open.rs` の仮想デスクトップ切り替えと透明化 (`set_alpha`) がすべて壊れずに動く
  - 追加の外部 crate ゼロ、`x86_64-pc-windows-gnu` (Linux Nix devShell) クロスビルドと Windows MSVC ビルド (VC++ ランタイム非依存チェック含む)・全テストが通る
- **ゴールでないもの**
  - 設定の窓 (`src/win/settings/window.rs`)・履歴ウィンドウ (`src/win/history_window.rs`)・システムトレイメニューの今回の刷新 (別 PR で同じデザイン言語に横展開できる構成にはしておく)
  - テーマ手動切替設定 (`settings.json` の新項目追加)
  - WebView2 / egui / WinUI 3 等へのフレームワーク移行や、トレイ常駐へのピッカー統合
  - 非公開の Windows API の利用
- **失敗とみなすもの (動いても)**
  - アイコン読み込みが UI スレッドをブロックしてポップアップの出現が目に見えて遅くなること
  - 画像の欠損・破損・ロック・アクセス拒否でパニックやウィンドウ生成失敗が起きること
  - `WM_DPICHANGED` や `open::set_alpha` (透明化→エラー時復帰) や `D2DERR_RECREATE_TARGET` 後に描画が崩れたり真っ黒・真っ白になること
  - 既存のキーボードショートカット (`1〜9`・`Tab`・`←→`・`↑↓`・`Enter`・`Esc`) や `src/text/picker.rs` / `readme-images` CI との整合が壊れること
  - 新規外部 crate を追加したり、VC++ ランタイムへの動的依存が入ったり、`x86_64-pc-windows-gnu` クロスビルドが落ちること

## 3. 案

| 問い | 考えた案 | 選んだ案とわけ |
| --- | --- | --- |
| ポップアップ描画方式 | (A) Win32 + DWM + Direct2D / DirectWrite / WIC カスタム描画 (B) 既存 ListBox のオーナードロー (GDI) (C) WebView2 等のリッチフレームワーク移行 | **(A)** (承認済み)。起動数十 ms・単一バイナリ・追加 crate 0・VC++ 非依存・GNU クロスビルドを維持しつつ、角丸カード・円形アバター・高精細テキスト描画を実現できる |
| テーマ・配色 | (a) Windows のダーク/ライト設定に自動追従 (b) 常にダーク固定 (c) 設定項目を追加して選択可能 | **(a)** (承認済み)。OS の外観と自然に調和し、設定項目を増やさずに済む |
| プロファイルアイコンの読み込みタイミング | (a) ウィンドウ表示前に全画像を同期デコード (b) 先にフォールバックアバターで即時表示し、バックグラウンドスレッドで非同期デコードして再描画 | **(b)** (承認済み)。プロファイル数が増えてもポップアップ出現レイテンシへの影響がゼロ |
| Chromium 系の画像無しプロファイル表現 | (a) `profile_highlight_color` / `default_avatar_fill_color` の丸型イニシャルアバター + ブラウザバッジ (b) ブラウザ exe アイコンのみ | **(a)**。複数プロファイル間の視覚的な見分けやすさが保たれ、GAIA 画像ありの行ともデザインテイストが統一される |

## 4. プロファイルメタデータとアイコン解決 (`src/profile.rs`・`src/win/profile_icon.rs`)

### 4.1 Windows 非依存のメタデータ抽出 (`src/profile.rs`)

`Profile` 構造体に次のオプショナル情報を追加する (`parse_local_state` で `profile.info_cache` から読む):
- `picture_file: Option<String>`:
  - `gaia_picture_file_name` が空でなく、かつ `use_gaia_picture` が明示的に `false` でない場合にそのファイル名を採用する (Chrome では `use_gaia_picture` が未設定でも `gaia_picture_file_name` が有効なケースがあるため、`!= Some(false)` とする)
  - パストラバーサル防止のため、パス区切り (`/`・`\`) や `..` を含む値やファイル名単体でない値は無視する
- `avatar_color: Option<u32>`:
  - `profile_highlight_color`、無ければ `default_avatar_fill_color` を 32bit ARGB (`0xAARRGGBB`) として読み取る (`Local State` では符号付き整数 `i64` / `i32` として記録されるため、`i32` 経由で `u32` ビット列へ変換する)
  - RGB 成分を取り出してアバター背景色に使う (不透明アルファ `0xFF` とする)
- 既存の `Profile` を使う呼び出し・テスト (Linux 含む) は既存挙動を維持し、新規ユニットテストで `gaia_picture_file_name`・`use_gaia_picture: false`・符号付き `profile_highlight_color` のパース・不正パス除外を検証する

### 4.2 非同期アイコン読み込み (`src/win/profile_icon.rs`)

ポップアップ表示時にメインスレッドでブロックしないよう、以下の流れで読み込む:
1. ウィンドウ作成前に、各 `BrowserRow` について以下の **読み込みリクエスト一覧 (Send 可能な値のみ)** を組み立てる:
   - `row_index: usize`
   - `profile_picture_path: Option<PathBuf>` (`%LOCALAPPDATA%\<known.user_data>\<profile.dir>\<picture_file>`)
   - `browser_exe: String` (ブラウザ単位で重複排除してキャッシュ可能)
2. ウィンドウを表示 (`ShowWindow` + `force_foreground`) した直後、バックグラウンドスレッドを 1 本起動する (`std::thread::spawn`)。
   - スレッド内で `CoInitializeEx(COINIT_MULTITHREADED)` を行い、WIC (`CLSID_WICImagingFactory`) を使って:
     - 各プロファイル画像ファイルを読み込み、正方形にセンタークロップ (アスペクト比維持) + 高品質スケーリング (`WICBitmapInterpolationModeFant` / `HighQualityCubic`) して Premultiplied BGRA 32bpp バイト列 (`width`, `height`, `Vec<u8>`) にデコードする
     - 各ブラウザ exe (`browser.exe`) から `SHGetFileInfoW` / `ExtractIconExW` で `HICON` を取得し、`CreateBitmapFromHICON` → Premultiplied BGRA バイト列へ変換して即 `DestroyIcon` する
   - 読み込みが終わったバッチ (あるいは全件完了後、また 1 件ずつでも可。全件でも通常数〜十数 ms なので、結果を共有スロット `Arc<Mutex<...>>` に格納し、`PostMessageW(hwnd, WM_APP_ICONS_READY, ...)` を送る。キャンセルフラグ `Arc<AtomicBool>` によりウィンドウ破棄時は速やかに終了する)
3. UI スレッドは `WM_APP_ICONS_READY` を受け取ったら、デコード済みピクセル列から `ID2D1Bitmap` を生成 (D2D デバイスリソースは UI スレッド専有) し、`InvalidateRect(hwnd, None, false)` で滑らかに差し替え再描画する。
4. 失敗・欠損時: ファイルが無い・壊れている・デコード失敗時は静かにスキップし、フォールバック (テーマカラー丸型イニシャルアバター / ブラウザ頭文字バッジ) のまま継続する。

## 5. ビジュアルデザイン・配色・レイアウト (`src/win/picker.rs` + `src/win/picker_ui.rs` 等)

### 5.1 Windows 11 ウィンドウ統合 (DWM + テーマ自動追従)

- **システムテーマ判定**:
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` の DWORD `AppsUseLightTheme` を読む (`0` = ダーク、`1` または未設定 = ライト)。
  - `WM_SETTINGCHANGE` (`ImmersiveColorSet`) を受け取ったらテーマを再読み込みし、DWM 属性とブラシを更新して再描画する。
- **DWM 属性 (`DwmSetWindowAttribute`)**:
  - `DWMWA_WINDOW_CORNER_PREFERENCE` = `DWMWCP_ROUND` (Windows 11 角丸)
  - `DWMWA_USE_IMMERSIVE_DARK_MODE` = ダーク時 `1` / ライト時 `0`
  - `DWMWA_CAPTION_COLOR` = クライアント背景色と同じ色 (タイトルバーと本文をシームレスに一体化)
  - `DWMWA_TEXT_COLOR` = テーマの補助テキスト色
  - `DWMWA_BORDER_COLOR` = テーマの枠線色
  - いずれも Windows 11 未満や非対応環境でエラーが返っても無視して安全にフォールバックする。

### 5.2 カラーパレット

- **ダークテーマ**:
  - ウィンドウ背景: `#1E2128`
  - カード通常面: `#262A33` (ホバー: `#2E333E`)
  - 選択カード (フォーカス列): `#24354D` + 左端アクセントバー & 枠線 `#60A5FA`
  - 選択カード (非フォーカス列): `#2C313B` + 枠線 `#454D5D`
  - URL ピル背景: `#252932` + 枠線 `#373D4A`
  - 主テキスト: `#F3F4F6` / 副テキスト: `#A5B0C2` / 薄いテキスト: `#7D8799`
  - アクセント (開くボタン・フォーカス・バッジ): `#3B82F6` (ホバー `#2563EB`、文字 `#FFFFFF`)
  - キートップ背景: `#313744` + 枠線 `#474F60`
- **ライトテーマ**:
  - ウィンドウ背景: `#F6F7FA`
  - カード通常面: `#FFFFFF` (ホバー: `#F0F4FA`)
  - 選択カード (フォーカス列): `#E8F1FF` + 左端アクセントバー & 枠線 `#2563EB`
  - 選択カード (非フォーカス列): `#EDF0F5` + 枠線 `#CFD6E2`
  - URL ピル背景: `#EEF1F6` + 枠線 `#D8DEE9`
  - 主テキスト: `#111827` / 副テキスト: `#556070` / 薄いテキスト: `#7B8496`
  - アクセント: `#2563EB` (ホバー `#1D4ED8`、文字 `#FFFFFF`)
  - キートップ背景: `#FFFFFF` + 枠線 `#CBD2DF`

### 5.3 レイアウト構成 (96 DPI 基準の DIP、PerMonitorV2 スケーリング)

ウィンドウ幅は約 `780` DIP (画面作業領域に収まるようクランプ)、行数はブラウザ/デスクトップの多い方に合わせて `4〜8` 行分を表示し、それを超える場合は各列独立で縦スクロール可能 (薄いカスタムスクロールバーインジケータ付き) とする。

1. **URL ヘッダーバー**:
   - 角丸ピル (`rx=10`) の中に地球/リンクアイコン + URL を表示。
   - URL は `scheme://` (薄色)・`host` (太字・主テキスト色)・`/path?query` (副テキスト色・末尾省略 `…`) に色分けし、どのドメインを開こうとしているか一目で分かるようにする。
2. **メイン 2 列エリア** (左 63%「開くブラウザ」/ 右 37%「開く desktop」、列間 `14` DIP):
   - **列見出し**: フォーカスのある列はアクセント色 + 小さなアクセントドット、件数表示付き。
   - **ブラウザ行カード (高さ `52` DIP・角丸 `10`・行間 `5` DIP)**:
     - 左端 (フォーカス列の選択行のみ): 幅 `3` DIP の丸角アクセントバー
     - 数字キーバッジ (`20×20` DIP・角丸 `6`): `1〜9` (10 行目以降は非表示)。フォーカス列の選択行はアクセント色塗り＋白文字
     - **アバター (`34×34` DIP)**:
       - Chromium 系 (GAIA 画像あり): `ID2D1BitmapBrush` + 円形ジオメトリ/楕円塗りでアンチエイリアス付き丸型クリップ描画
       - Chromium 系 (GAIA 画像なし): `avatar_color` (無ければ既定の落ち着いたスレート/ブルー系色) で丸型塗り + プロファイル名の頭文字 1 文字を中央に白 (輝度に応じて黒) で描画
       - 右下オーバーレイ (`16×16` DIP): 背景色リング付きでブラウザ本体の exe アイコンをミニバッジ描画
       - 非 Chromium 系: ブラウザ本体の exe アイコンを `30×30` DIP 程度で中央配置
     - **テキスト 2 段**:
       - 1 段目 (太字 `13` DIP): プロファイル表示名 (非 Chromium はブラウザ名)
       - 2 段目 (`11.5` DIP・副テキスト色): メールがあるときは `<メール> · <ブラウザ名>`、無ければ `<ブラウザ名>` (非 Chromium は省略可)
   - **デスクトップ行カード (高さ `40` DIP・角丸 `10`・行間 `5` DIP)**:
     - 数字キーバッジ (`desktop.number`、不明時は非表示)
     - デスクトップ名 (1 行・太字 `13` DIP)
     - 現在のデスクトップ行 (`is_current`) にはアクセント淡色の小ピル (`いま` / `Now` または既存ラベルに馴染む表示) を添える
3. **フッターエリア**:
   - 左側: モダンなキートップ風ショートカット案内 (`↑↓`・`Tab / ←→`・`1-9`・`Enter`・`Esc`)
   - 右側: 「やめる」(セカンダリ角丸ボタン)・「開く」(プライマリ角丸アクセントボタン)

### 5.4 インタラクションと互換性

- **キーボード**:
  - 既存の全キー操作を完全維持: `↑` / `↓` (リスト選択 + 自動スクロール追従)、`Home` / `End`、`Tab` / `←` / `→` (列切替)、`1〜9` / テンキー `1〜9` (フォーカス列の該当行を選択)、`Enter` (開く)、`Esc` (やめる)。
  - ウィンドウ全体で IME を切る (`ImmAssociateContextEx`) ことで数字キーが IME に奪われない既存挙動を維持。
- **マウス**:
  - 行ホバーでハイライト、シングルクリックでその列へフォーカス移動＆選択、ダブルクリックで即開く。
  - 各列上でのマウスホイール (`WM_MOUSEWHEEL`) でスクロール (行が収まり切らない場合)。
  - 「開く」「やめる」ボタンのホバー・押下状態 (`WM_LBUTTONDOWN` / `WM_LBUTTONUP` + `SetCapture`) を処理。
- **ウィンドウの挙動**:
  - 既存のクラス名 `LinkPickerWindow`・カーソル中心配置 (`place_at_cursor`)・`WS_EX_TOPMOST` → `WA_INACTIVE` で `HWND_NOTOPMOST`・`force_foreground`・`open::open` (`set_alpha` 含む)・`WM_DPICHANGED` の挙動を維持。
  - `WM_PAINT` で Direct2D リソースが無効 (`D2DERR_RECREATE_TARGET`) になったら自動再作成し、アイコンビットマップも保持済みのデコード済みピクセルから再生成する。
  - もし何らかの環境要因で Direct2D / DirectWrite の初期化に失敗した場合でも安全にエラーメッセージを出して終了できる構成とする (パニックしない)。

## 6. 既存の文言・テスト・CI との整合

- `src/text/picker.rs` の既存定数 (`PICKER_EN` / `PICKER_JA`) および `this_desktop` / `desktop_n` とそのテストは壊さずに維持する (`go tool make-readme-svgs --check` がこれらを参照して検査しているため)。
- `internal/readmesvg/data.go` の `Sources()` が `src/win/picker.rs` に対して旧 Win32 ListBox 固有の文字列 (`format!("{FOCUS_MARK}{}", t.head_browser)` 等) を検査していた箇所は、`src/win/settings/window.rs` と同様にウィンドウクラス名 (`w!("LinkPickerWindow")`) の検査へ更新し、SVG 生成物自体は変更せず CI 互換を保つ。
- URL の色分け分割 (scheme / host / rest) や、アバター頭文字・コントラスト文字色計算・`profile.rs` の新フィールドパースは、Windows 非依存の純粋関数として `src/` 配下に置き、`cargo test` (Linux / Windows 両方) でユニットテストを書く。
- `Cargo.toml` に追加するのは既存依存 `windows` crate の feature のみ:
  - `Foundation_Numerics` (Direct2D の `Vector2` 用)
  - `Win32_Graphics_Dwm`
  - `Win32_Graphics_Direct2D`
  - `Win32_Graphics_Direct2D_Common`
  - `Win32_Graphics_DirectWrite`
  - `Win32_Graphics_Imaging`
  - `Win32_Graphics_Dxgi_Common` (ピクセル形式定数用)
- `Cargo.lock` に新しい crate を増やさない。

## 7. こちらの判断 (builder check)

承認後にこちらで決めた細部 (PR 本文にも並べる):
1. **タイトルバーは DWM 統合の標準タイトルバーを採用**: 完全ボーダーレス (`WS_POPUP`) にせず `WS_CAPTION | WS_SYSMENU` を残した上で `DWMWA_CAPTION_COLOR` と `DWMWA_WINDOW_CORNER_PREFERENCE` で統一する。これにより Windows 11 の標準ドラッグ移動・閉じるボタン・シャドウ・Snap/角丸・`open::set_alpha` の安定性をすべて保てる。
2. **フォントは DirectWrite で `Segoe UI Variable` / `Yu Gothic UI` を使用**: 日本語・英語混在でも美しく読みやすいシステム UI フォント (`NONCLIENTMETRICSW.lfMessageFont` のフェイス名、取得失敗時は `Yu Gothic UI`) を DirectWrite で描画する。
3. **非同期アイコン読み込みのスレッド設計**: 1 本の軽量バックグラウンドスレッドでプロファイル画像とブラウザ exe アイコンを順次デコードして BGRA ピクセル配列として UI スレッドへ渡し、UI スレッドでのみ `ID2D1Bitmap` を作る (`ID2D1HwndRenderTarget` はシングルスレッドアフィニティのため)。ウィンドウ破棄時は `AtomicBool` で中断し、リークやダングリング HWND への送信を防ぐ。
4. **プロファイル名の 2 段表示**: 現行の 1 行連結 (`Google Chrome · Profile  email`) から、新 UI では 1 段目にプロファイル名 (太字)、2 段目に `email · ブラウザ名` (メールが無ければ `ブラウザ名`) の 2 段表示にする。プロファイル名が一瞬で読め、横幅超過も減る。
5. **`src/text/picker.rs` と README SVG の維持**: `go tool make-readme-svgs --check` の互換を保つため `PICKER_EN` / `PICKER_JA` は変えずに再利用し、README のアニメーション図刷新は今回のスコープ外とする (`internal/readmesvg/data.go` の旧 ListBox 由来チェックのみウィンドウクラス名チェックに更新)。
6. **設定画面・履歴ウィンドウへの横展開を見据えたモジュール分割**: テーマ判定 (`AppsUseLightTheme`)・DWM 適用ヘルパー・パレット定義・アイコン読み込みは `src/win/picker.rs` にべた書きせず、再利用しやすいモジュール (`src/win/theme.rs`・`src/win/profile_icon.rs`・`src/win/picker_ui.rs`) に分ける。
