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
	colorFace       = "#f0f0f0" // COLOR_BTNFACE: the background of link-picker's window
	colorSelect     = "#0078d7" // COLOR_HIGHLIGHT: a selected row of a ListBox
	colorLink       = "#0f6cbd"
	colorAccent     = "#0f6cbd"
	colorStripBG    = "#f6f8fa"
	colorBrowserBar = "#b9c3cf" // the browser's tab strip, as the desktops' thumbnails show it
	colorStripLine  = "#d0d7de"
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
		HeadDesktop: "開く desktop",
		Hint:        "↑↓ 選ぶ　Tab・←→ 列を移る　数字 その番号の行を選ぶ　Enter 開く　Esc やめる",
		OK:          "開く",
		Cancel:      "やめる",
	},
}

const (
	focusMark    = "▶ " // before the heading of the list with the focus
	numberGap    = "  " // between a row's number and its text
	profileSep   = " · "
	rightPercent = 34 // the right list's share of the width
	sampleURL    = "https://example.com/"
)

var (
	thisDesktop  = map[string]string{"en": "This desktop", "ja": "この desktop"}
	desktopLabel = map[string]string{"en": "Desktop %d", "ja": "デスクトップ %d"}
	desktopFmt   = map[string]string{"en": "Desktop {}", "ja": "デスクトップ {}"}
	langVariant  = map[string]string{"en": "En", "ja": "Ja"}
	langName     = map[string]string{"en": "English", "ja": "日本語"}
	readmeFiles  = map[string]string{"en": "README.md", "ja": "README.ja.md"}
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
	GroupLast         string
	RememberLast      string
	ForgetLast        string
	GroupRows         string
	RowsNote          string
	Up                string
	Down              string
	ResetOrder        string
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
		GroupLast:         "Last choice",
		RememberLast:      "Select the browser and profile I opened last",
		ForgetLast:        "Forget",
		GroupRows:         "Browsers and profiles",
		RowsNote:          "Unchecked rows do not show in the window that picks a browser.",
		Up:                "Up",
		Down:              "Down",
		ResetOrder:        "Reset order",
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
		Unregister:        "登録を外す",
		GroupLanguage:     "言語",
		LanguageLabel:     "窓とコマンドの言葉",
		GroupLast:         "前の選択",
		RememberLast:      "前に開いたブラウザと profile を選んでおく",
		ForgetLast:        "控えを消す",
		GroupRows:         "ブラウザと profile",
		RowsNote:          "チェックを外した行は、選ぶ窓に出しません。",
		Up:                "上へ",
		Down:              "下へ",
		ResetOrder:        "元の並びに戻す",
		GroupStart:        "スタートメニューと置き場所",
		StartMenu:         "スタートメニューに Link Picker (この設定の窓) を置く",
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
		Version:        "Version {} · {}",
		SameAsWindows:  "Same as Windows ({})",
		SetTo:          "{}: set to {}",
	},
	"ja": {
		RegisteredFmt:  "ブラウザとして: {}",
		RegisteredBody: "この exe で登録してあります",
		Default:        "既定のブラウザ: Link Picker (http・https)",
		Saved:          "控え: {}",
		Version:        "版 {} · {}",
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
	Chip     [2]string
	Steps    [4]string
	Tab      string
}

var pickSceneTexts = map[string]PickSceneText{
	"en": {
		Title: "link-picker: open a link in the profile and on the desktop you pick",
		Desc: "Animation: on Desktop 2, a click on the link https://example.com/ in a chat app brings up link-picker's " +
			"window at the cursor, on the same desktop. The left list, Browser and profile, holds the browser " +
			"profiles (1 Google Chrome · Work, 2 Google Chrome · Personal, 3 Microsoft Edge · Testing); the right " +
			"list, Desktop, the desktops, with This desktop (Desktop 2) first and selected. The down arrow key moves " +
			"to Google Chrome · Personal and Enter opens the link: a Chrome window of the Personal profile opens in " +
			"front, on Desktop 2. The strip under the screen shows Desktops 1 to 3, with Desktop 2 current all along, " +
			"though Desktop 1 has a Chrome window of its own.",
		App:      "Chat",
		Channels: [2]string{"# general", "# random"},
		Msg1:     Message{Who: "Alex", When: "9:41", Body: "Did you see the update?"},
		Msg2:     Message{Who: "Sam", When: "9:42", Body: "Here's the page:"},
		Compose:  "Message #general",
		Profiles: [3]string{"Work", "Personal", "Testing"},
		Chip:     [2]string{"P", "Personal"},
		Steps: [4]string{
			"Click a link in an app on Desktop 2",
			"link-picker comes up at the cursor, on the same desktop",
			"Pick a profile (↑↓) and a desktop (Tab), then press Enter",
			"Chrome opens with that profile on Desktop 2, where you are",
		},
		Tab: "Example Domain",
	},
	"ja": {
		Title: "link-picker: 選んだ profile と desktop でリンクを開く",
		Desc: "アニメーション: desktop 2 のチャットの app で https://example.com/ のリンクを押すと、link-picker の選ぶ窓が" +
			"カーソルの所に、同じ desktop で出る。左の列にブラウザの profile (1 Google Chrome · 仕事、2 Google Chrome · " +
			"個人、3 Microsoft Edge · 試験)、右の列に desktop が並び、この desktop (デスクトップ 2) が先頭で選ばれている。" +
			"↓ キーで Google Chrome · 個人 に移り、Enter で開くと、個人の profile の Chrome の窓が desktop 2 の手前に開く。" +
			"画面の下の帯には desktop 1〜3 が並び、desktop 1 にも Chrome の窓があるが、今の desktop は初めから終わりまで " +
			"2 のまま。",
		App:      "チャット",
		Channels: [2]string{"# 全体", "# 雑談"},
		Msg1:     Message{Who: "Alex", When: "9:41", Body: "更新、見ました？"},
		Msg2:     Message{Who: "Sam", When: "9:42", Body: "このページです:"},
		Compose:  "# 全体 へのメッセージ",
		Profiles: [3]string{"仕事", "個人", "試験"},
		Chip:     [2]string{"個", "個人"},
		Steps: [4]string{
			"desktop 2 の app でリンクを押す",
			"選ぶ窓が、カーソルの所に同じ desktop で出る",
			"↑↓ で profile、Tab で desktop を選び、Enter で開く",
			"選んだ profile の Chrome が、今の desktop 2 に開く",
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
			"this exe; Link Picker is the default browser), Language, Last choice, Browsers and profiles (Google " +
			"Chrome · Work, Google Chrome · Personal and Microsoft Edge · Testing, each with a check box) and Start " +
			"menu and location. A click unchecks Microsoft Edge · Testing: the window that picks a browser no longer " +
			"shows that row. Then the language box is set to 日本語, and every text of the window switches to " +
			"Japanese at once.",
		Profiles: [3]string{"Work", "Personal", "Testing"},
		Saved:    "Google Chrome · Personal",
		Steps: [2]string{
			"Uncheck a row: the window that picks a browser no longer shows it",
			"Pick a language: the windows switch to it at once",
		},
	},
	"ja": {
		Title: "link-picker の設定の窓",
		Desc: "アニメーション: link-picker の設定の窓 (日本語)。節は 登録 (この exe で登録してあり、既定のブラウザは " +
			"Link Picker)・言語・前の選択・ブラウザと profile (Google Chrome · 仕事、Google Chrome · 個人、Microsoft " +
			"Edge · 試験。それぞれにチェックボックス)・スタートメニューと置き場所。Microsoft Edge · 試験 のチェックを" +
			"外すと、選ぶ窓にその行が出なくなる。続けて言語で English を選ぶと、窓の字がすぐ英語に替わる。",
		Profiles: [3]string{"仕事", "個人", "試験"},
		Saved:    "Google Chrome · 個人",
		Steps: [2]string{
			"行のチェックを外すと、選ぶ窓にその行が出なくなる",
			"言語を選ぶと、窓の字がすぐ替わる",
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
			fmt.Sprintf(`group_last: "%s"`, wt.GroupLast),
			fmt.Sprintf(`remember_last: "%s"`, wt.RememberLast),
			fmt.Sprintf(`forget_last: "%s"`, wt.ForgetLast),
			fmt.Sprintf(`group_rows: "%s"`, wt.GroupRows),
			fmt.Sprintf(`rows_note: "%s"`, wt.RowsNote),
			fmt.Sprintf(`up: "%s"`, wt.Up),
			fmt.Sprintf(`down: "%s"`, wt.Down),
			fmt.Sprintf(`reset_order: "%s"`, wt.ResetOrder),
			fmt.Sprintf(`group_start: "%s"`, wt.GroupStart),
			fmt.Sprintf(`start_menu: "%s"`, wt.StartMenu),
			fmt.Sprintf(`open_folder: "%s"`, wt.OpenFolder),
			fmt.Sprintf(`close: "%s"`, wt.Close),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.RegisteredFmt, "body")),
			fmt.Sprintf(`"%s"`, line.RegisteredBody),
			fmt.Sprintf(`"%s"`, line.Default),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.Saved, "l")),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.Version, "version", "exe")),
			fmt.Sprintf(`format!("%s")`, rustFmt(line.SameAsWindows, "ui_name")),
			fmt.Sprintf(`format!("%s", c.to)`, rustFmt(line.SetTo, "what")),
		)
	}
	picker = append(picker, fmt.Sprintf(`pub const FOCUS_MARK: &str = "%s";`, focusMark))
	return []SourceCheck{
		{Rel: "src/text/picker.rs", Needles: picker},
		{Rel: "src/text/settings.rs", Needles: settings},
		{
			Rel: "src/win/picker.rs",
			Needles: []string{
				`format!("{FOCUS_MARK}{}", t.head_browser)`,
				fmt.Sprintf("let right_w = (inner_w - gap) * %d / 100;", rightPercent),
			},
		},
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
			Rel:     "src/win/settings/window.rs",
			Needles: []string{`const CLASS_NAME: PCWSTR = w!("LinkPickerSettings");`},
		},
	}
}
