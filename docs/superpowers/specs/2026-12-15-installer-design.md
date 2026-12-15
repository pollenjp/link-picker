# link-picker インストーラーと Release 設計

- **この文書**
  - 日付は 2026-12-15
  - ユーザーが承認した方針 (ユーザーごとの MSI と zip・tag から作る下書きの Release・設定を配る script から黙って入れられる形) の書き写しと、実装者が細部で決めたことをまとめる
  - 設定の設計 `2026-12-14-settings-design.md` の §15 (2 本目の PR に渡すこと) の上に足す
  - 倣うのは op-reason のインストーラーの設計 (`2026-12-07-windows-installer-design.md`) と、その Release の作り (`release.yml`・`release-notes.sh`)
- **PR の分け方**
  - この文書は 2 本目の PR (インストーラーと Release) の設計
  - 設定を配る script (dotfiles など) から版を固定して入れる形は、v0.1.0 の後に別の PR で足す
  - その PR が頼る所 (UpgradeCode・部品の ID・黙って入れる引数・終了コード・印のキー) は §10 に書く

## 1. 依頼と目的

- **依頼**
  - op-reason と同じように、link-picker にインストーラーを用意する
  - Release に MSI と zip を置き、tag から下書きの Release を作る
- **今のようす**
  - Release は無く、README は CI の artifact の exe を `gh run download` で落として `link-picker install` を打つ手を書いている
  - `install` は exe を `%LOCALAPPDATA%\Programs\link-picker` に写し、HKCU に登録し、スタートメニューにショートカットを置き、既定のアプリの設定を開く
  - `uninstall` は登録・ショートカット・設定と控え (`%APPDATA%\link-picker`)・写した exe を消す
  - release の exe は C runtime を動的につなぐ (Visual C++ の再頒布パッケージの `vcruntime140.dll` が要る)
- **承認済みの方針 (書き写し)**
  - ユーザーごとの MSI を WiX v3 で作り、管理者の権限を求めない
  - 既定の置き場所は `%LOCALAPPDATA%\Programs\link-picker`
  - UpgradeCode を固定し、版ごとに MajorUpgrade で上げる
  - 自前の custom action は置かない
  - 部品は 本体 (必須)・ブラウザとして登録 (既定で入れる)・スタートメニュー (既定で入れる)・デスクトップ (既定で入れない)・PATH (既定で入れない)
  - 登録は MSI の Registry の表で `install` と同じ HKCU のキーを書き、外すときに消す
  - スタートメニューのショートカットは 1 本目の PR と同じ形にする
  - 入れ終えたら既定のアプリの設定を開けるようにする (最後の画面で設定の窓を開くか、設定の窓の案内に任せるかは、この文書で決める)
  - 外すときは、登録・ショートカット・exe を消し、設定と控えは残す
  - `install` と `uninstall` は残し、MSI で入れたものと混ざったときのふるまいを決める
  - Release には zip (exe・README・LICENSE) と MSI を置き、どちらにも `.sha256` を添える
  - `release.yml` は tag `v*` で build し、CHANGELOG のその版の節から本文を作って下書きの Release を作る
  - tag と `Cargo.toml` の版と CHANGELOG の節がそろわなければ落とす (`v0.1.0-rc.1` の形の tag も通す)
  - PR ごとの CI でも MSI を作り、GitHub の Windows の runner で msiexec の「入れる・部品を変える・外す」を試す
  - README (英語と日本語) の入れ方を Release の MSI と zip にし、SHA-256 の確かめ方を書く
  - 最初の版は v0.1.0 で、CHANGELOG に 0.1.0 の節を書く
  - 黙って入れられ (`/qn`)、部品を `ADDLOCAL` で選べる

## 2. ゴール・ゴールでないもの・失敗とみなすもの

- **ゴール**
  - Release の MSI をダブルクリックで入れると、管理者の権限なしに、`install` と同じ登録とスタートメニューのショートカットができる
  - 同じ MSI を `msiexec /i … /qn` で黙って入れられ、`ADDLOCAL` で部品を選べる
  - 新しい版の MSI を入れると、選んだ部品と置き場所を保ったまま上がる
  - 外すと、MSI の入れたものが消え、設定と控えが残る
  - tag を push すると、試した MSI と zip と `.sha256` と本文の付いた下書きの Release ができる
- **ゴールでないもの**
  - exe と MSI の署名
  - マシン全体への install (`Program Files`・HKLM)
  - MSI の窓の日本語 (窓の字は英語だけ)
  - 設定を配る script (dotfiles など) からの install (v0.1.0 の後の別の PR)
  - exe のアイコンと版の resource・arm64・自動の更新・winget
- **失敗とみなすもの (動いても)**
  - MSI が入れたものを外した後に、消えた exe を指す登録・ショートカット・PATH の項目が残ること
  - MSI を外すと、設定と控え (`%APPDATA%\link-picker`) が消えること
  - 上げると、選んだ部品か置き場所が変わること
  - `install`・`uninstall` と MSI を混ぜて、インストールされているアプリに Link Picker が残ったまま中身が消えること
  - 管理者の権限 (UAC) を求めること
  - 利用者の PC で msiexec を打つ・WiX を入れる試験 (MSI を作るのと試すのは GitHub の runner だけ)

## 3. 案

| 問い | 考えた案 | 選んだ案 |
| --- | --- | --- |
| インストーラーの形 | (a) WiX v3 の MSI (b) Inno Setup の exe (c) MSIX (d) Rust の `msi` crate で表を書く | **(a)** (承認済み) |
| 入れ終えた後の案内 | (a) 最後の画面に案内の文を出し、既定のアプリの設定を開くのは設定の窓のボタンに任せる (b) 最後の画面のチェックで設定の窓を起こす (c) 何もしない | **(a)** |
| MSI で入れたときの `install`・`uninstall` | (a) 何も変えずに断る (b) 黙ってそのまま動く (c) `uninstall` が msiexec を起こして MSI を外す | **(a)** |
| 置き場所 | (a) 窓と `INSTALLFOLDER` で替えられ、替えた所を覚える (b) `%LOCALAPPDATA%\Programs\link-picker` に固定する | **(a)** |
| 上げ方 | (a) 前の版を外してから入れる (`afterInstallInitialize`) (b) 入れてから前の版を外す (`afterInstallExecute`) | **(a)** |
| 同じ版の別の build | (a) 上げる (`AllowSameVersionUpgrades`) (b) 既定のまま (2 つ並んで入る) | **(a)** |
| zip と MSI の中身 | (a) MSI は zip を開いて作る (b) 2 つの script がそれぞれファイルを並べる | **(a)** |
| C runtime | (a) exe に静的につなぐ (b) 今のまま動的につなぐ | **(a)** |

- **インストーラーの形**
  - (a) は `Environment`・`Shortcut`・`Registry` の表・MajorUpgrade・部品の窓・「変更」・ICE の確かめを Windows Installer に任せられ、GitHub の `windows-2025` の runner に WiX Toolset v3.14 が入っている
  - (b) は署名の無い exe になり、PATH や外すときの手を自分で書くことになる
  - (c) は署名が無いと入らない
  - (d) は窓 (WixUI) も ICE の確かめも無い
- **入れ終えた後の案内**
  - (b) には exe を起こす custom action が要り、Smart App Control が exe を止める PC では MSI が誤りの窓を出しうる
  - `/qn` では最後の画面が出ないので、どちらにしても案内は設定の窓と README が持つ
- **`install`・`uninstall`**
  - (b) は MSI のフォルダと登録を MSI の知らない形に変える (§8)
  - (c) は exe が自分の入ったフォルダを msiexec に消させることになり、手が増える
- **置き場所**
  - (a) は op-reason と同じ形で、替えた所を HKCU に覚えないと、外すときに PATH の項目とファイルを消せない
- **上げ方**
  - (a) は部品の中身を版ごとに変えても前の版の跡が残らない
  - (b) は上げる間も登録が途切れないが、部品の GUID を守らないと前の版の値やファイルが残る (§7)
- **同じ版の別の build**
  - rc の tag と本番の tag、PR の CI の MSI は、同じ版で ProductCode が違う
  - (b) だと、インストールされているアプリに Link Picker が 2 つ並ぶ
- **zip と MSI の中身**
  - (a) は 2 つの中身がずれない
  - MSI の build は、wxs の `File` が zip の中身と違えば落ちる
- **C runtime**
  - (a) は Visual C++ の再頒布パッケージの無い Windows でも exe が起きる (op-reason と同じ)

## 4. 成果物

| ファイル | 中身 |
| --- | --- |
| `link-picker-windows-x64.msi` | ユーザーごとの MSI (§5) |
| `link-picker-windows-x64.zip` | フォルダ `link-picker-windows-x64/` の中に `link-picker.exe`・`README.md`・`README.ja.md`・`LICENSE` |
| `<上の名前>.sha256` | `sha256sum` の形の 1 行 (小文字の 16 進・空白 2 つ・ファイル名・LF) |

- **名前**
  - 名前に版を入れない (`releases/latest/download/<名前>` で引ける)
  - `x64` を入れる (CI の artifact の名前 `link-picker-windows-x64` とそろえ、ほかの CPU の build を足すときに重ならない)
- **作る script**
  - zip は `.github/scripts/windows-dist.ps1 -Exe <exe> -Out <フォルダ>` が作り、中身が上の 4 つだけかを確かめる
  - MSI は `.github/scripts/windows-msi.ps1 -Zip <zip> -Out <フォルダ>` が zip を開いて作る
  - どちらも、exe の `--version` が `Cargo.toml` の版 (MSI は ProductVersion) と同じかを確かめる
  - `.sha256` は値・空白 2 つ・ファイル名だけを ASCII で書く (落とした先で `sha256sum -c` が通る)

## 5. MSI

- **名乗り**
  - ProductName は `Link Picker` (既定のアプリの画面とショートカットの名前と同じ)
  - Manufacturer は `pollenjp`、Language は 1033 (英語)
  - UpgradeCode は `DFF64A84-6A35-4FC2-9346-A654E5EF2BAC` に固定し、版を変えても変えない
  - ProductCode は build ごとに作る (`*`)
  - ProductVersion は exe の `--version` の版 (= `Cargo.toml` の `version`)
  - `InstallScope="perUser"` で、`ALLUSERS` は置かない (管理者の権限を求めない)
  - x64 で、cab は MSI に埋める
- **置き場所**
  - 既定は `%LOCALAPPDATA%\Programs\link-picker` (`install` と同じ)
  - 窓の「Browse」か、コマンドの `INSTALLFOLDER=<フォルダ>` で替えられる
  - 置き場所は印の値 `InstallDir` に覚え、変える・直す・上げる・外すときに戻す (WiX の Remember Property の形)
  - コマンドで `INSTALLFOLDER` を渡せば、覚えた所より先に効く
- **入れるファイル**
  - zip と同じ 4 つ (`link-picker.exe`・`README.md`・`README.ja.md`・`LICENSE`)
  - exe は版の resource を持たないので、File の表に版 (`<ProductVersion>.0`) と言語 (1033。ICE60 のため) を書く (WiX の `DefaultVersion`・`DefaultLanguage`)
  - Windows Installer は、版の無いファイルで更新日時が作成日時より後のものを、利用者の直したファイルとみなして上書きしない (`install` を 2 度打った写しがこの形になる)
  - 版のあるファイルは、版の無いファイルにいつも勝つので、MSI は `install` の写しを必ず上書きする

| 部品の ID (`ADDLOCAL`) | 窓の名前 | 既定 | 入れるもの |
| --- | --- | --- | --- |
| `Core` | Link Picker | 必須 | 4 つのファイル、印の値 `InstallDir` |
| `Registration` | Register as a browser | 入れる | 登録の値 (下)、印の値 `Registration` |
| `StartMenuShortcut` | Start menu shortcut | 入れる | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Link Picker.lnk`、印の値 `StartMenuShortcut` |
| `DesktopShortcut` | Desktop shortcut | 入れない | デスクトップの `Link Picker.lnk`、印の値 `DesktopShortcut` |
| `UserPath` | Add to PATH | 入れない | ユーザーの `PATH` の末尾に置き場所、印の値 `UserPath` |

- **部品の木**
  - `Core` の下に、ほかの 4 つを並べる
  - 既定で入れないものは Level 1000 にし、`INSTALLLEVEL` を 100 にする
  - `Core` は外せない (`Absent="disallow"`)
- **登録の値**
  - `src/register.rs` の `registration` に、exe として `[INSTALLFOLDER]link-picker.exe` を渡したときの 17 の値を書く
  - 値の型はどれも文字列で、`URL Protocol` は空の文字列
  - 部品を外す・MSI を外すときは、`HKCU\Software\Clients\StartMenuInternet\LinkPicker` と `HKCU\Software\Classes\LinkPickerURL` を木ごと消し、`HKCU\Software\RegisteredApplications` の値 `LinkPicker` を消す (`uninstall` と同じ)
- **ショートカット**
  - 設定の設計 §15 の形: 名前 `Link Picker.lnk`・対象 `[INSTALLFOLDER]link-picker.exe`・引数 `--settings`・作業フォルダは置き場所・説明 `Link Picker settings`・表示はふつう
  - advertise しない (ふつうのショートカット)
  - デスクトップのショートカットも同じ形
- **PATH**
  - ユーザーの `PATH` (`HKCU\Environment`) の末尾に `[INSTALLFOLDER]` を足し、外すときに消す
- **印 (MSI が書く HKCU の値)**
  - キーは `HKCU\Software\pollenjp\link-picker`
  - `InstallDir` は `Core` の KeyPath で、置き場所 (末尾に `\`) の文字列
  - `Registration`・`StartMenuShortcut`・`DesktopShortcut`・`UserPath` は、それぞれの部品の KeyPath で、DWORD の 1
  - MSI を外すと、キーごと消す
  - ユーザーのフォルダに入れる部品は、KeyPath を HKCU の値にする決まりがある (ICE38・ICE43・ICE57)
  - アプリは `InstallDir` で、MSI で入れたかを知る (§8)
- **custom action**
  - コードを動かす custom action (DLL・exe・script) は置かない
  - 置くのは、置き場所を覚えるために property を置く 3 つ (type 51) だけ
  - WixUI の窓が持つもの (「Browse」の path の確かめ・使用許諾の印刷) は WiX の部品で、ボタンを押したときだけ窓の中で動く
- **窓**
  - `WixUI_FeatureTree` (使用許諾・部品と置き場所・入れる・終わり) を使う
  - 使用許諾は `LICENSE` を build のときに RTF にしたもの
  - 窓の字は英語だけ
- **ICE**
  - `light -wx` で ICE の警告も誤りにする
  - 外すのは ICE61 (同じ版の別の build を上げるため。§7) と ICE91 (ユーザーごとのフォルダが `ALLUSERS` で変わらないという知らせ) だけ
  - ICE でない警告で外すのは 1103 (版の resource の無い exe に File の表の版を書いたので、MsiFileHash に載らないという知らせ) だけ
  - patch は作らず、直すときは exe を写し直すだけなので、MsiFileHash が無くても困らない
- **管理者の権限を求めないことの確かめ**
  - GitHub の runner は管理者で流れるので、msiexec の試験では、マシン全体への書き込みに気づけない
  - そこで形を見る: build の script が、できた MSI の Summary Information の Word Count に「管理者の権限は要らない」の bit (8) があること・`ALLUSERS` が無いこと・Registry の表の Root がどれも HKCU であることを確かめる
  - `tests/installer.rs` が、wxs のレジストリが HKCU だけで、フォルダがユーザーのもの (`LocalAppDataFolder` の下・`ProgramMenuFolder`・`DesktopFolder`) だけであることを確かめる

## 6. 入れ終えた後の案内

- **最後の画面**
  - 入れたとき (初めてと、上げたとき) だけ、最後の画面 (ExitDialog) に案内の文を出す (`WIXUI_EXITDIALOGOPTIONALTEXT`。WixUI は product がまだ入っていないときに出す)
  - 文: `Next, make Link Picker your default browser: in Settings > Apps > Default apps, choose Link Picker for HTTP and HTTPS. Link Picker's settings window (Link Picker in the Start menu) opens that page for you.`
  - MSI の字は code page 1252 なので、ASCII だけで書く (`→` は書けない)
- **設定の窓**
  - 既定のブラウザが Link Picker でなければ、既定のアプリの設定を開くボタンと案内を出す (1 本目の PR のまま)
- **最後の画面から設定の窓を起こさないわけ**
  - 起こすには custom action が要る
  - Smart App Control が exe を止める PC では、MSI が誤りの窓を出しうる
  - `/qn` では最後の画面が出ない

## 7. 上げる・変える・外す

- **上げる**
  - `MajorUpgrade` (`Schedule="afterInstallInitialize"`) で、前の版を外してから新しい版を入れる
  - 選んだ部品 (MigrateFeatures) と置き場所 (覚えた `InstallDir`) を引き継ぐ
  - 古い版を入れようとすると `A newer version of Link Picker is already installed.` で止まる (`/qn` では 1603)
  - 同じ版の別の build (rc の tag と本番の tag、PR の CI の MSI) も上げる (`AllowSameVersionUpgrades="yes"`)
  - 同じ MSI をもう一度開くと、変える・直す・外すの窓になる
  - 上げている数秒は、前の版の登録を消してから書き直すので、登録の値が無い
- **変える**
  - 設定 → アプリ → インストールされているアプリ → Link Picker → 変更
  - コマンドなら、入れた MSI で `msiexec /i <MSI> /qn /norestart ADDLOCAL=<足す部品> REMOVE=<外す部品>`
  - 新しい版の MSI では上げることになり、`ADDLOCAL` は書いた部品だけを入れる (`ADDLOCAL` があると MigrateFeatures は効かない) ので、残したい部品を全部書く
- **外したときに消すもの**
  - 入れたファイルと置き場所のフォルダ (空なら `%LOCALAPPDATA%\Programs` も)
  - 登録 (§5 の木と値)
  - MSI が置いたショートカット
  - `PATH` の項目
  - 印のキー
- **外しても残すもの**
  - `%APPDATA%\link-picker` (settings.json・state.json)
  - 入れ直すと、設定と前の選択が戻る
- **動いている exe**
  - custom action で閉じない
  - 窓で入れるときは、Windows Installer の Restart Manager が「使用中のファイル」の窓を出す
  - 黙って入れるとき (`/qn`) は、Restart Manager が link-picker の窓を閉じようとし、閉じなければ再起動で終える
  - `/norestart` を付けないと、再起動の要る黙ったインストールは PC を再起動するので、黙って入れる例と試験には `/norestart` を付ける (そのときの終了コードは 3010)
  - README には、上げる・外す前に設定の窓を閉じるよう書く

## 8. install・uninstall と MSI

- **MSI で入れたとき**
  - 印の値 `InstallDir` があれば、`install` と `uninstall` は何も変えずに断り、終了コード 1 で終わる
  - 断る文に、MSI の置き場所と、代わりの手 (上げる・変える・外す) を書く
  - 試験の口 (`LINK_PICKER_TEST_REGISTRY`) があれば、印もその下で読む
- **断るわけ**
  - `uninstall` が MSI のファイルと登録を消すと、インストールされているアプリに Link Picker が残ったまま中身が消える
  - `install` が別の exe を MSI のフォルダに写すと、MSI の覚えた中身とずれる
  - 置き場所を替えた MSI の PC で `install` を打つと、登録が MSI の外の exe を指し、MSI を外すときにその登録も消える
- **`install` で入れた PC に MSI を入れたとき**
  - MSI が引き継ぐ: 同じフォルダの exe を上書きし (§5 の File の表の版で、必ず上書きする)、同じ登録の値とショートカットを書き、MSI を外すときにどれも消す
  - 設定と控えは残る
  - 置き場所を替えた MSI なら、`install` の写し (`%LOCALAPPDATA%\Programs\link-picker\link-picker.exe`) が残る (登録は MSI の exe を指すので、手で消してよい)
- **MSI で入れていないときの `uninstall`**
  - 今のまま、設定と控え (`%APPDATA%\link-picker`) も消す
  - zip で使う人が、跡を全部消す手として残す

## 9. 設定と MSI

- **設定のコマンドと窓**
  - `registered`・`start-menu` の `set` (と設定の窓のボタン) は、MSI で入れたときも今のまま働く
  - MSI が直す・上げるときに戻し、外すときに消すのは、選んだ部品のものだけ
- **部品を入れた後に、設定で off にしたとき**
  - 直す・上げると戻る
  - ずっと off にするなら、「変更」で部品を外す
- **部品を外して入れた後に、設定で on にしたとき**
  - MSI はそれを知らないので、MSI を外しても残る (消えた exe を指す登録やショートカットになる)
  - MSI を外す前に設定で off にするか、「変更」で部品を足す
- **`start-menu` の既定**
  - 設定の一覧の既定 (`off`) は、ショートカットが無いときの値で、MSI の部品の既定 (入れる) とは別

## 10. 黙って入れる (設定を配る script のため)

- **入れる**
  - `msiexec /i link-picker-windows-x64.msi /qn /norestart` で既定の部品 (`Core`・`Registration`・`StartMenuShortcut`) を入れる
  - `/norestart` は必ず付ける (付けないと、link-picker の窓が exe を使っているとき PC を再起動する。§7)
  - `ADDLOCAL=Core,Registration,StartMenuShortcut,DesktopShortcut,UserPath` で部品を選ぶ (書かなかった部品は入れない)
  - `INSTALLFOLDER=<フォルダ>` で置き場所を替える
- **入れた後に変える・外す**
  - 変える: 入れた MSI で `msiexec /i <MSI> /qn /norestart ADDLOCAL=<足す部品> REMOVE=<外す部品>`
  - 新しい版の MSI に `ADDLOCAL` を渡すと、書いた部品だけの形に上がる (残したい部品を全部書く)
  - 外す: `msiexec /x <入れた MSI> /qn /norestart`
- **終了コード**
  - 0 は済み、3010 は済み (再起動で終わる。`/norestart` を付けたとき)
  - 1603 は失敗 (新しい版が入っているときも)、1618 はほかのインストールが動いている
- **入れた版と置き場所**
  - 入れた版は、UpgradeCode で `MsiEnumRelatedProductsW` を引き、`MsiGetProductInfoW(<ProductCode>, "VersionString")` で読める
  - 置き場所は、印の値 `InstallDir` で読める
- **変えないもの**
  - UpgradeCode と部品の ID は変えない (変えると、前の版を上げられない・script の `ADDLOCAL` が効かない)

## 11. Release

- **tag**
  - `v<版>` か `v<版>-<pre-release>` (`v0.1.0-rc.1` など) を push すると `.github/workflows/release.yml` が流れる
  - rc でも `Cargo.toml` の版は `<版>` のままで、本文はその版の節から作る
- **job の流れ**
  1. `notes` (Linux) が `.github/scripts/release-notes.sh <tag>` で本文を作り、tag・`Cargo.toml` の版・CHANGELOG の節がそろわなければ落ちて、下書きを作らない
  2. `windows` (`windows-2025`) が build・C runtime の確かめ・zip・MSI・`sha256sum -c`・MSI の試験をして、4 つのファイルを artifact に上げる
  3. `release` (Linux) が `gh release create <tag> --draft --verify-tag` で、4 つのファイルと本文の付いた下書きを作る
- **pre-release の tag**
  - tag に `-` があれば、`--prerelease` も付ける (誤って公開しても、最新の Release にならない)
- **本文**
  - CHANGELOG.md の `## <版> — <日付>` の節の後ろに、成果物の説明 (`## Assets`) を足す
  - 段落と項目の折り返した行はつなぐ (GitHub は本文の改行をそのまま出す)
- **CHANGELOG.md**
  - 新しく置き、最初の節を `## 0.1.0 — 2026-12-15` にする
  - 利用者に効く変わり方の項目は、太字の 1 文で始める
- **PR ごとの確かめ**
  - `.github/workflows/release-notes.yml` が、CHANGELOG.md・`Cargo.toml`・script を変えた PR で、`release-notes.sh` (tag なし) と、その試験 `tests/release-notes.test.sh` を流す
- **tag を打つ人**
  - tag は merge の後に人が打つ
  - 最初の tag の前に rc の tag で一度流し、下書き・成果物・本文を見てから、rc の下書きと tag を消す

## 12. CI と試験

- **`ci.yml` の Windows の job**
  - runner を `windows-2025` にする (WiX Toolset v3.14 がある image を名指しする)
  - 今の fmt・clippy・試験・release build の後に、C runtime の確かめ・zip・MSI・`sha256sum -c`・MSI の試験を足す
  - artifact `link-picker-windows-x64` に、zip と MSI と 2 つの `.sha256` を上げる
- **`tests/installer.rs` (どの OS でも)**
  - wxs を文字として読み、決めた形かを確かめる: 名乗りと固定の UpgradeCode・ユーザーごと (レジストリは HKCU だけ・フォルダはユーザーのものだけ)・MajorUpgrade・部品と Level・KeyPath・exe の File の版・custom action は property を置くものだけ・PATH・ファイルが zip の script と同じ・wxs が ASCII だけ
  - 登録の値が `register::registration("[INSTALLFOLDER]link-picker.exe")` と同じかを確かめる
  - ショートカットが、アプリの名前・引数・説明と同じかを確かめる (この 3 つを芯の `src/shortcut.rs` に移す)
- **`tests/settings.rs` (Windows) に足す**
  - 試験の口の下に印 `InstallDir` を置くと、`install` と `uninstall` が終了コード 1 で断り、何も変えない
- **`tests/windows/msi-install.test.ps1` (CI だけ)**
  - 既定で入れる: `install` を 2 度打った形の古い写し (版の無い exe・更新日時が作成日時より後) を上書きする・4 つのファイル・1 つだけ入った product と版と名前・印・登録の値が `install` の書く値と同じ・`--settings check registered=on start-menu=on`・ショートカットの中身が `install` の置くものと同じ・デスクトップと PATH は無い
  - 混ぜる: 入れた exe と別の場所の exe の `install`・`uninstall` が断り、何も変えない
  - 変える: `ADDLOCAL=DesktopShortcut,UserPath REMOVE=StartMenuShortcut,Registration` で、デスクトップと PATH ができ、スタートメニューと登録が消える
  - 上げる: 次の版 (patch に 1 を足す) の MSI で、product が 1 つのまま版が上がり、部品の選びが残り、PATH の項目が重ならない
  - 下げる: 前の MSI は 0 でない終了コードで断られ、次の版が残る
  - 外す: ファイル・フォルダ・登録・ショートカット・PATH の項目・印のキーが消え、設定と控えと、前からあった PATH の項目が残る
  - 置き場所を替える: 空白を含むフォルダに `INSTALLFOLDER` と `ADDLOCAL=Core,Registration,UserPath` で入れ、`ADDLOCAL=DesktopShortcut` で部品を足し (ショートカットがその置き場所の exe を指す)、同じ版の別の build で上げても置き場所と部品が残り、外すと消える
  - どの msiexec にも `/norestart` を付ける
  - 試験は本物のユーザーの登録・スタートメニュー・PATH を変えるので、`CI` が無ければ断る
- **`tests/release-notes.test.sh`**
  - tag の形 (版・rc・違う版)・節が無い・節が空・折り返しをつなぐ・code block を保つ、を一時の repo の写しで確かめる
- **C runtime**
  - `.cargo/config.toml` で MSVC の target に `+crt-static` を付ける
  - CI で release の exe の import に `vcruntime`・`msvcp`・`api-ms-win-crt` が無いことを `dumpbin /dependents` で確かめる
- **利用者の PC では打たないもの**
  - msiexec を打たず、WiX を入れない (MSI を作るのと入れる・外す試験は GitHub の runner だけ)
  - 手元で確かめるのは、Linux の `cargo test`・clippy (host と `x86_64-pc-windows-gnu`)・fmt・README の図の `--check`・`release-notes.sh` とその試験

## 13. 文書

- **README (英語と日本語)**
  - 入れ方を Release の MSI (と zip) にし、`gh release download` での落とし方と SHA-256 の確かめ方 (PowerShell と `sha256sum -c`) を書く
  - MSI の部品の表・黙って入れる例・上げ方・変え方・入れ終えた後に既定のブラウザにする手を書く
  - zip は、展開する前に `Unblock-File` を打ち、`link-picker.exe install` で入れる
  - 外し方を MSI と zip に分け、MSI は設定と控えを残し、`uninstall` は消すことを書く
  - MSI で入れたときは `install`・`uninstall` が断ることと、`install` の後に MSI を入れると引き継ぐことを書く
  - コマンドの表・作り方・試験・CI を直し、Release の出し方の節を足す
  - 署名が無いので、SmartScreen が止めることと、Smart App Control の PC では入らないことがあると書く
- **図**
  - 足さない (README の 2 枚の図は変えない)

## 14. 実装者に任せること

- script と試験の細かい作り・断る文の言い回し・CI の step の名前と並び
- 決めたことは下の表に足す

## 15. 実装者が決めたこと

この表の「(builder check)」は、spec を読んだ subagent が挙げた点を、こちらで決めたもの。

| 決めたこと | わけ |
| --- | --- |
| 入れ終えた後の案内は、最後の画面の文と設定の窓のボタンにする (§6) | custom action を置かずに、窓で入れた人に次の手を見せる |
| MSI で入れたときは `install`・`uninstall` を断り、MSI で入れていないときの `uninstall` は今のまま設定と控えも消す (§8) | 1 本目の PR で決めた `uninstall` の形を変えずに、MSI と混ざる道だけをふさぐ |
| 部品の ID は `Core`・`Registration`・`StartMenuShortcut`・`DesktopShortcut`・`UserPath` | op-reason の名前の付け方にそろえ、`ADDLOCAL` で読める |
| 置き場所は替えられ、印の `InstallDir` に覚える (type 51 の custom action を 3 つ置く) | op-reason と同じ形で、替えた所の PATH の項目とファイルを外すときに消せる |
| 上げ方は `afterInstallInitialize` にし、上げる数秒は登録の値が無い (§7) | 部品の中身を版ごとに変えても、前の版の値とファイルが残らない |
| 同じ版の別の build も上げ (`AllowSameVersionUpgrades`)、ICE61 を外す | rc と本番、PR の CI の MSI が 2 つ並んで入らない |
| 印のキーは `HKCU\Software\pollenjp\link-picker` | op-reason と同じ置き方 (Manufacturer の下) |
| MSI は zip を開いて作り、ファイルの並びは zip の script だけが持つ | 2 つの中身がずれない |
| 成果物の名前は `link-picker-windows-x64.{zip,msi}` | CI の artifact の名前とそろえ、版を入れずに latest で引ける |
| C runtime を静的につなぐ (`.cargo/config.toml`) | 再頒布パッケージの無い Windows でも exe が起きる |
| CI の Windows の job と release の job は `windows-2025` で流す | WiX Toolset v3.14 がある image を名指しする |
| Release の本文を作る job を先に流し、そろわなければ build もしない | tag の誤りを早く知らせる |
| release の job でも MSI の試験を流す | 下書きに付く MSI そのものを、入れて外してから出す |
| CHANGELOG を変えた PR は `release-notes.yml` で確かめる | `ci.yml` は md だけの変更では流れない |
| ショートカットの名前・引数・説明を芯の `src/shortcut.rs` に移した | Linux の `cargo test` で wxs と突き合わせる |
| 黙って入れる例・試験・§10 の引数に `/norestart` を付ける (builder check) | `/qn` は、link-picker の窓が exe を使っていると PC を再起動しうる (窓は `WM_ENDSESSION` で閉じない) |
| exe の File の表に版 (`<ProductVersion>.0`) と言語を書く (builder check) | `install` を 2 度打った版の無い写しを、Windows Installer は利用者のファイルとみなして上書きしない。RemoveFile で先に消す案は、上書きするかを決める costing の後に消すので、exe が無くなるおそれがある |
| 管理者の権限を求めないことは、できた MSI の Word Count の bit・`ALLUSERS`・Registry の表の Root と、wxs のレジストリとフォルダで確かめる (builder check) | runner は管理者で流れるので、入れる試験ではマシン全体への書き込みに気づけない |
| light の警告 1103 (DefaultVersion を書いた版の無い exe) を外す (review) | 版は install の写しを上書きするために書いた。`-wx` のままだと build が落ちる |
| 部品を変えるコマンドは「入れた MSI で」と書き、新しい版の MSI では残したい部品を全部 `ADDLOCAL` に書くと README と §7・§10 に書く (review) | Release の file 名に版が無く、手元の MSI が新しい版だと、変えるつもりの `ADDLOCAL` が上げる形になり、書かなかった部品が消える |
