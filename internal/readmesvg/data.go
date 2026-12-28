package readmesvg

import (
	"fmt"
	"strings"
)

// Scene and language identifiers, in deterministic order matching the READMEs.
var (
	Langs = [2]string{"en", "ja"}
	Names = [2]string{"readme-1-pick", "readme-2-settings"}
)

// MadeByComment is placed on line 2 of each generated SVG.
const MadeByComment = "<!-- Made by go tool make-readme-svgs: change the tool, not this file -->"

// Screen dimensions and shared animation timing.
const (
	W          = 880.0
	ScreenH    = 495.0 // the screen (16:9)
	StripH     = 70.0  // the strip of desktops and the caption under it
	H          = ScreenH + StripH
	TaskbarH   = 32.0
	WorkBottom = ScreenH - TaskbarH // link-picker keeps its window inside the work area

	Duration = 12.0 // seconds of one loop
	KeyTime  = 4.4  // the frame of the plain styles (reduced motion): the window open, a profile picked
)

// Fonts and colors.
const (
	uiFont = `"Segoe UI", "Yu Gothic UI", Meiryo, "Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans CJK JP", ` +
		`"Noto Sans JP", system-ui, sans-serif`

	colorInk        = "#1a1a1a"
	colorMuted      = "#5f6368"
	colorFrame      = "#a9adb3"
	colorTitleBG    = "#ffffff"
	colorFace       = "#f0f0f0" // COLOR_BTNFACE: the background of the classic settings window
	colorSelect     = "#0078d7" // COLOR_HIGHLIGHT: a selected row of a classic ListBox
	colorLink       = "#0f6cbd"
	colorAccent     = "#0f6cbd"
	colorStripBG    = "#f6f8fa"
	colorBrowserBar = "#b9c3cf" // the browser's tab strip, as the desktops' thumbnails show it
	colorStripLine  = "#d0d7de"

	// Modern picker light palette, matching Palette::for_mode(ThemeMode::Light) in src/win/theme.rs.
	colorPickerBG               = "#f6f7fa"
	colorPickerBorder           = "#d4dbe7"
	colorPickerDivider          = "#e2e6ee"
	colorPickerCard             = "#ffffff"
	colorPickerSelFocused       = "#e8f1ff"
	colorPickerSelFocusedBorder = "#2563eb"
	colorPickerSelUnfocused     = "#edf0f5"
	colorPickerSelUnfocusBorder = "#cfd6e2"
	colorPickerURLBG            = "#eef1f6"
	colorPickerURLBorder        = "#d8dee9"
	colorPickerTextPrimary      = "#111827"
	colorPickerTextSub          = "#556070"
	colorPickerTextMuted        = "#7b8496"
	colorPickerAccent           = "#2563eb"
	colorPickerAccentHover      = "#1d4ed8"
	colorPickerAccentSoftBG     = "#dbeafe"
	colorPickerKbdBorder        = "#cbd2df"
	colorPickerBtnSecBorder     = "#d1d5db"
)

// PickerText holds the picker window texts copied from src/text/picker.rs.
type PickerText struct {
	Title       string
	HeadBrowser string
	HeadDesktop string
	Hint        string
	OK          string
	Cancel      string
}

// PickerTexts maps language codes to PickerText values.
var PickerTexts = map[string]PickerText{
	"en": {
		Title:       "Open a link — link-picker",
		HeadBrowser: "Browser and profile",
		HeadDesktop: "Desktop",
		Hint:        "↑↓ select   Tab, ←→ other list   digit: that row   Enter open   Esc cancel",
		OK:          "Open",
		Cancel:      "Cancel",
	},
	"ja": {
		Title:       "リンクを開く — link-picker",
		HeadBrowser: "開くブラウザ",
		HeadDesktop: "開くデスクトップ",
		Hint:        "↑↓ 選ぶ　Tab・←→ 列を移る　数字 その番号の行を選ぶ　Enter 開く　Esc キャンセル",
		OK:          "開く",
		Cancel:      "キャンセル",
	},
}

const (
	focusMark  = "▶ " // kept in src/text/picker.rs
	numberGap  = "  " // between a row's number and its text in src/model.rs
	profileSep = " · "
	sampleURL  = "https://example.com/"
)

type pickerHintGroup struct {
	keys  []string
	label string
}

var (
	thisDesktop         = map[string]string{"en": "This desktop", "ja": "このデスクトップ"}
	currentDesktopBadge = map[string]string{"en": "Now", "ja": "現在"}
	desktopLabel        = map[string]string{"en": "Desktop %d", "ja": "デスクトップ %d"}
	desktopFmt          = map[string]string{"en": "Desktop {}", "ja": "デスクトップ {}"}
	countFmt            = map[string]string{"en": "%d", "ja": "%d 件"}
	langVariant         = map[string]string{"en": "En", "ja": "Ja"}
	langName            = map[string]string{"en": "English", "ja": "日本語"}
	readmeFiles         = map[string]string{"en": "README.md", "ja": "README.ja.md"}

	pickerFooterHints = map[string][]pickerHintGroup{
		"en": {
			{keys: []string{"↑↓"}, label: "Select"},
			{keys: []string{"Tab", "←→"}, label: "List"},
			{keys: []string{"1-9"}, label: "Row"},
			{keys: []string{"Enter"}, label: "Open"},
			{keys: []string{"Esc"}, label: "Cancel"},
		},
		"ja": {
			{keys: []string{"↑↓"}, label: "選ぶ"},
			{keys: []string{"Tab", "←→"}, label: "列"},
			{keys: []string{"1-9"}, label: "番号"},
			{keys: []string{"Enter"}, label: "開く"},
			{keys: []string{"Esc"}, label: "キャンセル"},
		},
	}
)

// WindowText holds the settings window texts copied from src/text/settings.rs.
type WindowText struct {
	Title             string
	GroupRegistration string
	OpenDefaultApps   string
	RegisterAgain     string
	Unregister        string
	GroupLanguage     string
	LanguageLabel     string
	GroupPicker       string
	RememberLast      string
	ForgetLast        string
	OpenButton        string
	GroupRows         string
	RowsNote          string
	Up                string
	Down              string
	ResetOrder        string
	GroupHistory      string
	Tray              string
	History           string
	HotkeyLabel       string
	Apply             string
	Disable           string
	LimitLabel        string
	OpenHistory       string
	ClearHistory      string
	GroupStart        string
	StartMenu         string
	OpenFolder        string
	Close             string
}

// WindowTexts maps language codes to WindowText values.
var WindowTexts = map[string]WindowText{
	"en": {
		Title:             "Link Picker settings",
		GroupRegistration: "Registration",
		OpenDefaultApps:   "Open default apps settings",
		RegisterAgain:     "Register again",
		Unregister:        "Unregister",
		GroupLanguage:     "Language",
		LanguageLabel:     "Language of the windows and commands",
		GroupPicker:       "Picker window",
		RememberLast:      "Select the browser and profile I opened last",
		ForgetLast:        "Forget",
		OpenButton:        "Show it with the mouse pointer on its Open button (click again to open)",
		GroupRows:         "Browsers and profiles",
		RowsNote:          "Unchecked rows do not show in the window that picks a browser.",
		Up:                "Up",
		Down:              "Down",
		ResetOrder:        "Reset order",
		GroupHistory:      "History and system tray",
		Tray:              "Keep in the system tray (start at sign-in)",
		History:           "Save a history of opened links",
		HotkeyLabel:       "Shortcut to open history",
		Apply:             "Apply",
		Disable:           "Disable",
		LimitLabel:        "Max entries",
		OpenHistory:       "Open history",
		ClearHistory:      "Clear history",
		GroupStart:        "Start menu and location",
		StartMenu:         "Link Picker (this settings window) in the Start menu",
		OpenFolder:        "Open folder",
		Close:             "Close",
	},
	"ja": {
		Title:             "Link Picker の設定",
		GroupRegistration: "登録",
		OpenDefaultApps:   "既定のアプリの設定を開く",
		RegisterAgain:     "登録し直す",
		Unregister:        "登録を解除する",
		GroupLanguage:     "言語",
		LanguageLabel:     "ウィンドウとコマンドの表示言語",
		GroupPicker:       "選択ウィンドウ",
		RememberLast:      "前回使ったブラウザとプロファイルを選んでおく",
		ForgetLast:        "前回の選択を消去",
		OpenButton:        "「開く」ボタンの上にマウスカーソルが来るように表示する (もう一度クリックで開けます)",
		GroupRows:         "ブラウザとプロファイル",
		RowsNote:          "チェックを外した行は、選択ウィンドウに表示されません。",
		Up:                "上へ",
		Down:              "下へ",
		ResetOrder:        "元の並びに戻す",
		GroupHistory:      "履歴とトレイ",
		Tray:              "システムトレイに常駐する (サインイン時に自動起動)",
		History:           "開いた URL の履歴を記録する",
		HotkeyLabel:       "履歴を開くショートカット",
		Apply:             "適用",
		Disable:           "無効にする",
		LimitLabel:        "保存件数上限",
		OpenHistory:       "履歴を開く",
		ClearHistory:      "履歴を消去",
		GroupStart:        "スタートメニューとファイルの場所",
		StartMenu:         "スタートメニューに Link Picker (この設定ウィンドウ) を追加する",
		OpenFolder:        "フォルダを開く",
		Close:             "閉じる",
	},
}

// SettingsLines holds dynamic line templates from src/text/settings.rs.
type SettingsLines struct {
	RegisteredFmt  string
	RegisteredBody string
	Default        string
	Saved          string
	HistoryCount   string
	Version        string
	SameAsWindows  string
	SetTo          string
}

var settingsLines = map[string]SettingsLines{
	"en": {
		RegisteredFmt:  "As a browser: {}",
		RegisteredBody: "registered with this exe",
		Default:        "Default browser: Link Picker (http, https)",
		Saved:          "Saved: {}",
		HistoryCount:   "Saved: {}",
		Version:        "Version {} · {}",
		SameAsWindows:  "Same as Windows ({})",
		SetTo:          "{}: set to {}",
	},
	"ja": {
		RegisteredFmt:  "ブラウザとしての登録: {}",
		RegisteredBody: "この exe で登録済み",
		Default:        "既定のブラウザ: Link Picker (http・https)",
		Saved:          "前回: {}",
		HistoryCount:   "現在の件数: {} 件",
		Version:        "バージョン {} · {}",
		SameAsWindows:  "Windows の表示言語に合わせる ({})",
		SetTo:          "{}: {} にしました",
	},
}

// Message represents a chat message shown in readme-1-pick.
type Message struct {
	Who  string
	When string
	Body string
}

// PickSceneText holds localized copy for readme-1-pick.
type PickSceneText struct {
	Title    string
	Desc     string
	App      string
	Channels [2]string
	Msg1     Message
	Msg2     Message
	Compose  string
	Profiles [3]string
	Emails   [3]string
	Chip     [2]string
	Steps    [4]string
	Tab      string
}

var pickSceneTexts = map[string]PickSceneText{
	"en": {
		Title: "link-picker: open a link in the profile and on the desktop you pick",
		Desc: "Animation: on Desktop 2, a click on the link https://example.com/ in a chat app brings up link-picker's " +
			"window on the same desktop, with its Open button under the cursor and the URL at the top. The left list, " +
			"Browser and profile, holds profile cards with rounded avatars and browser badges (1 Work in Google Chrome, " +
			"2 Personal in Google Chrome, 3 Testing in Microsoft Edge); the right list, Desktop, holds desktop cards " +
			"with Desktop 2 marked Now first and selected. The down arrow key moves to Personal (Google Chrome), and " +
			"Enter, or another click on the spot, opens the link: a Chrome window of the Personal profile opens in " +
			"front, on Desktop 2. The strip under the screen shows Desktops 1 to 3, with Desktop 2 current all along, " +
			"though Desktop 1 has a Chrome window of its own.",
		App:      "Chat",
		Channels: [2]string{"# general", "# random"},
		Msg1:     Message{Who: "Alex", When: "9:41", Body: "Did you see the update?"},
		Msg2:     Message{Who: "Sam", When: "9:42", Body: "Here's the page:"},
		Compose:  "Message #general",
		Profiles: [3]string{"Work", "Personal", "Testing"},
		Emails:   [3]string{"alex@example.com", "", ""},
		Chip:     [2]string{"P", "Personal"},
		Steps: [4]string{
			"Click a link in an app on Desktop 2",
			"link-picker comes up on the same desktop, with Open under the cursor",
			"Pick a profile (↑↓) and a desktop (Tab), then press Enter or click",
			"Chrome opens with that profile on Desktop 2, where you are",
		},
		Tab: "Example Domain",
	},
	"ja": {
		Title: "link-picker: 選んだプロファイルとデスクトップでリンクを開く",
		Desc: "アニメーション: デスクトップ 2 のチャットアプリで https://example.com/ のリンクをクリックすると、link-picker の選択ウィンドウが" +
			"同じデスクトップに表示され、「開く」ボタンがカーソルの下に来る。上部には URL が強調表示される。左の列「開くブラウザ」には、丸いアバターと" +
			"ブラウザのバッジが付いたプロファイルのカード (1 仕事・Google Chrome、2 個人・Google Chrome、3 テスト・Microsoft Edge)、" +
			"右の列「開くデスクトップ」にはデスクトップのカードが並び、「現在」のバッジが付いたデスクトップ 2 が先頭で選ばれている。" +
			"↓ キーで 2 の個人 (Google Chrome) に移り、Enter か、その場のクリックで開くと、個人のプロファイルの Chrome のウィンドウが" +
			"デスクトップ 2 の前面に開く。画面の下の帯にはデスクトップ 1〜3 が並び、デスクトップ 1 にも Chrome のウィンドウがあるが、" +
			"現在のデスクトップは最初から最後まで 2 のまま。",
		App:      "チャット",
		Channels: [2]string{"# 全体", "# 雑談"},
		Msg1:     Message{Who: "Alex", When: "9:41", Body: "更新、見ました？"},
		Msg2:     Message{Who: "Sam", When: "9:42", Body: "このページです:"},
		Compose:  "# 全体 へのメッセージ",
		Profiles: [3]string{"仕事", "個人", "テスト"},
		Emails:   [3]string{"alex@example.com", "", ""},
		Chip:     [2]string{"個", "個人"},
		Steps: [4]string{
			"デスクトップ 2 のアプリでリンクをクリックする",
			"同じデスクトップに選択ウィンドウが開き、「開く」がカーソルの下に来る",
			"↑↓ でプロファイル、Tab でデスクトップを選び、Enter かクリックで開く",
			"選んだプロファイルの Chrome が、現在のデスクトップ 2 に開く",
		},
		Tab: "Example Domain",
	},
}

// SettingsSceneText holds localized copy for readme-2-settings.
type SettingsSceneText struct {
	Title    string
	Desc     string
	Profiles [3]string
	Saved    string
	Steps    [2]string
}

var settingsSceneTexts = map[string]SettingsSceneText{
	"en": {
		Title: "link-picker's settings window",
		Desc: "Animation: link-picker's settings window, in English, with its sections Registration (registered with " +
			"this exe; Link Picker is the default browser), Language, Picker window (select the browser and profile " +
			"opened last; show the window with the mouse pointer on its Open button), Browsers and profiles (Google " +
			"Chrome · Work, Google Chrome · Personal and Microsoft Edge · Testing, each with a check box), History and " +
			"system tray, and Start menu and location. A click unchecks Microsoft Edge · Testing: the window that picks " +
			"a browser no longer shows that row. Then the language box is set to 日本語, and every text of the window " +
			"switches to Japanese at once.",
		Profiles: [3]string{"Work", "Personal", "Testing"},
		Saved:    "Google Chrome · Personal",
		Steps: [2]string{
			"Uncheck a row: the window that picks a browser no longer shows it",
			"Pick a language: the windows switch to it at once",
		},
	},
	"ja": {
		Title: "link-picker の設定ウィンドウ",
		Desc: "アニメーション: link-picker の設定ウィンドウ (日本語)。項目は、登録 (この exe で登録済みで、既定のブラウザは " +
			"Link Picker)・言語・選択ウィンドウ (前回使ったブラウザとプロファイルを選んでおく・「開く」ボタンの上にマウスカーソルが" +
			"来るように表示する)・ブラウザとプロファイル (Google Chrome · 仕事、Google Chrome · 個人、Microsoft Edge · テスト。" +
			"それぞれにチェックボックス)・履歴とトレイ・スタートメニューとファイルの場所。Microsoft Edge · テスト のチェックを" +
			"外すと、選択ウィンドウにその行が表示されなくなる。続けて言語で English を選ぶと、ウィンドウの表示がすぐに英語に切り替わる。",
		Profiles: [3]string{"仕事", "個人", "テスト"},
		Saved:    "Google Chrome · 個人",
		Steps: [2]string{
			"行のチェックを外すと、選択ウィンドウにその行が表示されなくなる",
			"言語を選ぶと、ウィンドウの表示がすぐに切り替わる",
		},
	},
}

// SourceCheck lists expected substrings in a Rust source file.
type SourceCheck struct {
	Rel     string
	Needles []string
}

func rustFmt(tmpl string, names ...string) string {
	out := tmpl
	for _, name := range names {
		out = strings.Replace(out, "{}", "{"+name+"}", 1)
	}
	return out
}

func formatBraces(tmpl string, vals ...string) string {
	out := tmpl
	for _, v := range vals {
		out = strings.Replace(out, "{}", v, 1)
	}
	return out
}

// Sources returns the Rust source file checks in deterministic order.
func Sources() []SourceCheck {
	var picker []string
	var settings []string
	for _, lang := range Langs {
		v := langVariant[lang]
		pt := PickerTexts[lang]
		picker = append(picker,
			fmt.Sprintf(`title: "%s"`, pt.Title),
			fmt.Sprintf(`head_browser: "%s"`, pt.HeadBrowser),
			fmt.Sprintf(`head_desktop: "%s"`, pt.HeadDesktop),
			fmt.Sprintf(`hint: "%s"`, pt.Hint),
			fmt.Sprintf(`ok: "%s"`, pt.OK),
			fmt.Sprintf(`cancel: "%s"`, pt.Cancel),
			fmt.Sprintf(`(Lang::%s, Some(name)) => format!("%s ({name})")`, v, thisDesktop[lang]),
			fmt.Sprintf(`Lang::%s => format!("%s")`, v, rustFmt(desktopFmt[lang], "n")),
		)

		wt := WindowTexts[lang]
		line := settingsLines[lang]
		settings = append(settings,
			fmt.Sprintf(`title: "%s"`, wt.Title),
			fmt.Sprintf(`group_registration: "%s"`, wt.GroupRegistration),
			fmt.Sprintf(`open_default_apps: "%s"`, wt.OpenDefaultApps),
			fmt.Sprintf(`register_again: "%s"`, wt.RegisterAgain),
			fmt.Sprintf(`unregister: "%s"`, wt.Unregister),
			fmt.Sprintf(`group_language: "%s"`, wt.GroupLanguage),
			fmt.Sprintf(`language_label: "%s"`, wt.LanguageLabel),
			fmt.Sprintf(`group_picker: "%s"`, wt.GroupPicker),
			fmt.Sprintf(`remember_last: "%s"`, wt.RememberLast),
			fmt.Sprintf(`forget_last: "%s"`, wt.ForgetLast),
			fmt.Sprintf(`open_button_at_cursor: "%s"`, wt.OpenButton),
			fmt.Sprintf(`group_rows: "%s"`, wt.GroupRows),
			fmt.Sprintf(`rows_note: "%s"`, wt.RowsNote),
			fmt.Sprintf(`up: "%s"`, wt.Up),
			fmt.Sprintf(`down: "%s"`, wt.Down),
			fmt.Sprintf(`reset_order: "%s"`, wt.ResetOrder),
			fmt.Sprintf(`group_history: "%s"`, wt.GroupHistory),
			fmt.Sprintf(`tray: "%s"`, wt.Tray),
			fmt.Sprintf(`history: "%s"`, wt.History),
			fmt.Sprintf(`hotkey_label: "%s"`, wt.HotkeyLabel),
			fmt.Sprintf(`apply: "%s"`, wt.Apply),
			fmt.Sprintf(`disable: "%s"`, wt.Disable),
			fmt.Sprintf(`limit_label: "%s"`, wt.LimitLabel),
			fmt.Sprintf(`open_history: "%s"`, wt.OpenHistory),
			fmt.Sprintf(`clear_history: "%s"`, wt.ClearHistory),
			fmt.Sprintf(`group_start: "%s"`, wt.GroupStart),
			fmt.Sprintf(`start_menu: "%s"`, wt.StartMenu),
			fmt.Sprintf(`open_folder: "%s"`, wt.OpenFolder),
			fmt.Sprintf(`close: "%s"`, wt.Close),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.RegisteredFmt, "body")),
			fmt.Sprintf(`"%s"`, line.RegisteredBody),
			fmt.Sprintf(`"%s"`, line.Default),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.Saved, "l")),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.HistoryCount, "count")),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.Version, "version", "exe")),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.SameAsWindows, "ui_name")),
			fmt.Sprintf(`format!("%s", c.to)`, rustFmt(line.SetTo, "what")),
		)
	}
	picker = append(picker, fmt.Sprintf(`pub const FOCUS_MARK: &str = "%s";`, focusMark))
	var pickerFmt []string
	var pickerUI []string
	for _, lang := range Langs {
		v := langVariant[lang]
		pickerFmt = append(pickerFmt, fmt.Sprintf(`Lang::%s => "%s",`, v, currentDesktopBadge[lang]))
		for _, h := range pickerFooterHints[lang] {
			quoted := make([]string, len(h.keys))
			for i, k := range h.keys {
				quoted[i] = fmt.Sprintf(`"%s"`, k)
			}
			pickerUI = append(pickerUI, fmt.Sprintf(`(&[%s], "%s"),`, strings.Join(quoted, ", "), h.label))
		}
	}
	pickerFmt = append(pickerFmt, fmt.Sprintf(`format!("{email}`+"%s"+`{}", browser.name)`, profileSep))
	pickerUI = append(pickerUI,
		`Lang::Ja => format!("{count} 件"),`,
		`Lang::En => format!("{count}"),`,
	)
	return []SourceCheck{
		{Rel: "src/text/picker.rs", Needles: picker},
		{Rel: "src/text/settings.rs", Needles: settings},
		{Rel: "src/picker_fmt.rs", Needles: pickerFmt},
		{
			Rel: "src/win/picker.rs",
			Needles: []string{
				`w!("LinkPickerWindow")`,
			},
		},
		{Rel: "src/win/picker_ui.rs", Needles: pickerUI},
		{
			Rel: "src/model.rs",
			Needles: []string{
				fmt.Sprintf(`format!("{}`+"%s"+`{}", browser.name, profile.name)`, profileSep),
				fmt.Sprintf(`format!("{}`+"%s"+`{text}", i + 1)`, numberGap),
				fmt.Sprintf("\"{}%s{}\",\n                desktops[i].number,\n                this_desktop(lang, Some(", numberGap),
			},
		},
		{
			Rel:     "src/desktop.rs",
			Needles: []string{"_ => desktop_n(lang, self.number)"},
		},
		{
			Rel: "src/win/settings/window.rs",
			Needles: []string{
				`const CLASS_NAME: PCWSTR = w!("LinkPickerSettings");`,
				fmt.Sprintf(`hotkey.value.as_deref().unwrap_or("%s")`, sampleHotkey),
				fmt.Sprintf(`limit.value.as_deref().unwrap_or("%s")`, sampleLimit),
			},
		},
		{
			// openButtonAim places the picker window by this rule.
			Rel:     "src/placement.rs",
			Needles: []string{"x: self.right - half,\n            y: self.top + half,"},
		},
	}
}
