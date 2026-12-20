package readmesvg

import (
	"fmt"
	"strings"
	"unicode/utf8"
)

// Timeline (seconds) for readme-1-pick.
var (
	tMove       = [2]float64{0.3, 1.3} // the cursor moves to the link
	tClick      = 1.4
	tPickerIn   = [2]float64{1.8, 2.05}
	tDown       = [2]float64{3.3, 3.95} // the ↓ key
	tRow2       = 3.5                   // the selection moves to row 2
	tEnter      = [2]float64{5.0, 5.6}  // the Enter key
	tPickerOut  = [2]float64{5.5, 5.7}
	tBrowserIn  = [2]float64{5.9, 6.2}
	tBrowserOut = [2]float64{11.55, 11.85}
	tCaptions   = [5]float64{0.0, 1.8, 3.3, 5.9, 11.85}
)

// Places (px) for readme-1-pick.
var (
	chatBox     = Box{X: 150, Y: 36, W: 470, H: 330}
	browserBox  = Box{X: 196, Y: 22, W: 650, H: 424}
	cursorStart = [2]float64{720.0, 430.0}
)

// Picker window layout constants, mirroring layout() in src/win/picker.rs at ~0.8x 96 DPI.
const (
	pCaption = 30
	pMargin  = 10
	pGap     = 7
	pLine    = 15
	pItem    = 20
	pRows    = 4
	pClientW = 600
	pInnerW  = pClientW - 2*pMargin
	pRightW  = (pInnerW - pGap) * rightPercent / 100
	pLeftW   = pInnerW - pGap - pRightW
	pYURL    = pMargin
	pYHead   = pYURL + pLine + pGap
	pYList   = pYHead + pLine + 3
	pListH   = pRows*pItem + 3
	pYHint   = pYList + pListH + pGap
	pButtonH = 24
	pButtonW = 80
	pYButton = pYHint + pLine + pGap
	pClientH = pYButton + pButtonH + pMargin
	pW       = float64(pClientW)
	pH       = float64(pCaption + pClientH)
	pFont    = 11.5

	thumbW   = 66.0
	thumbGap = 26.0
	thumbH   = thumbW * ScreenH / W
	thumbX0  = 22.0
	thumbY   = ScreenH + 9.0
	captionX = 3*thumbW + 2*thumbGap + thumbX0 + 44
)

func wallpaper() string {
	return svgRect(0, 0, W, ScreenH, "url(#wall)", "", 0, "") +
		`<path d="M-40 380C160 250 330 300 470 210S760 80 930 120V495H-40Z" fill="#ffffff" opacity=".18"/>` +
		`<path d="M-40 455C190 360 400 420 600 330S830 250 930 270V495H-40Z" fill="#ffffff" opacity=".14"/>`
}

func taskbar() string {
	y := WorkBottom
	var parts strings.Builder
	parts.WriteString(svgRect(0, y, W, TaskbarH, "#f3f3f3", "", 0, ""))
	fmt.Fprintf(&parts, `<path d="M0 %sH%d" stroke="#dcdcdc"/>`, fmtNum(y+0.5), int(W))
	icons := []string{"start", "#c9d6e3", "#8b5cf6", "#e8eaed", "#f2b705"}
	x := W/2 - float64(len(icons)*34)/2
	for _, icon := range icons {
		cx, cy := x+17, y+TaskbarH/2
		if icon == "start" {
			for _, dx := range []float64{-5.5, 0.5} {
				for _, dy := range []float64{-5.5, 0.5} {
					parts.WriteString(svgRect(cx+dx, cy+dy, 5, 5, colorAccent, "", 1, ""))
				}
			}
		} else {
			parts.WriteString(svgRect(cx-9, cy-9, 18, 18, icon, "", 4, ""))
		}
		x += 34
	}
	return parts.String()
}

func chat(t PickSceneText) (string, [2]float64) {
	b := chatBox
	side := 118.0
	var parts strings.Builder
	parts.WriteString(windowFrame(b, 32, "#f3f3f3", "#ffffff"))
	parts.WriteString(svgRect(b.X+1, b.Y+32, side, b.H-33, "#eef1f5", "", 0, ""))
	fmt.Fprintf(&parts, `<path d="M%s %sH%s" stroke="#e1e4e8"/>`, fmtNum(b.X+1), fmtNum(b.Y+32.5), fmtNum(b.right()-1))
	parts.WriteString(svgRect(b.X+12, b.Y+10, 12, 12, "#8b5cf6", "", 3, ""))
	parts.WriteString(svgText(b.X+32, b.Y+21, t.App, 12, colorInk, "", "", ""))
	parts.WriteString(captionButtons(b.right(), b.Y, 32, false))

	// channels
	cy := b.Y + 58
	for i, name := range t.Channels {
		if i == 0 {
			parts.WriteString(svgRect(b.X+8, cy-15, side-16, 22, "#dfe6ef", "", 4, ""))
		}
		fill := colorMuted
		weight := ""
		if i == 0 {
			fill = colorInk
			weight = "600"
		}
		parts.WriteString(svgText(b.X+16, cy, name, 12, fill, weight, "", ""))
		cy += 26
	}

	// messages
	mx := b.X + side + 18
	y := b.Y + 66
	var linkMid [2]float64
	msgs := []struct {
		msg   Message
		color string
	}{
		{t.Msg1, "#8b5cf6"},
		{t.Msg2, "#10b981"},
	}
	for _, entry := range msgs {
		m := entry.msg
		firstRune, _ := utf8.DecodeRuneInString(m.Who)
		fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="14" fill="%s"/>`, fmtNum(mx+14), fmtNum(y+2), entry.color)
		parts.WriteString(svgText(mx+14, y+6.5, string(firstRune), 12, "#ffffff", "700", "middle", ""))
		parts.WriteString(svgText(mx+38, y-2, m.Who, 12, colorInk, "700", "", ""))
		parts.WriteString(svgText(mx+38+8.5*float64(utf8.RuneCountInString(m.Who))+10, y-2, m.When, 11, colorMuted, "", "", ""))
		parts.WriteString(svgText(mx+38, y+17, m.Body, 12.5, colorInk, "", "", ""))
		if m.Who == t.Msg2.Who {
			ly := y + 38
			parts.WriteString(svgText(mx+38, ly, sampleURL, 12.5, colorLink, "", "", `text-decoration="underline"`))
			linkMid = [2]float64{mx + 38 + 62, ly - 4}
		}
		y += 74
	}

	// compose box
	parts.WriteString(svgRect(mx, b.bottom()-50, b.right()-mx-16, 34, "#ffffff", "#c8ccd1", 6, ""))
	parts.WriteString(svgText(mx+12, b.bottom()-28.5, t.Compose, 12, "#8a8f96", "", "", ""))
	return parts.String(), linkMid
}

func pickerBox(click [2]float64) Box {
	x := min(max(click[0]-pW/2, 0), W-pW)
	y := min(max(click[1]-pH/2, 0), WorkBottom-pH)
	return Box{X: x, Y: y, W: pW, H: pH}
}

func picker(lang string, b Box, anim *Anim) string {
	t := pickSceneTexts[lang]
	pt := PickerTexts[lang]
	var parts strings.Builder
	parts.WriteString(windowFrame(b, pCaption, colorTitleBG, colorFace))

	// caption: default icon, title, close button only
	parts.WriteString(svgRect(b.X+11, b.Y+9, 13, 11, "#ffffff", "#5f6368", 1.5, `stroke-width="1"`))
	parts.WriteString(svgRect(b.X+11, b.Y+9, 13, 3, "#5f6368", "", 0, ""))
	parts.WriteString(svgText(b.X+32, b.Y+19.5, pt.Title, 12, colorInk, "", "", ""))
	parts.WriteString(captionButtons(b.right(), b.Y, pCaption, true))

	cx, cy := b.X, b.Y+pCaption
	leftX := cx + pMargin
	rightX := leftX + pLeftW + pGap
	base := func(y float64) float64 { return y + pLine - 3.5 }

	parts.WriteString(svgText(leftX, base(cy+pYURL), sampleURL, pFont, colorInk, "", "", ""))
	parts.WriteString(svgText(leftX, base(cy+pYHead), focusMark+pt.HeadBrowser, pFont, colorInk, "", "", ""))
	parts.WriteString(svgText(rightX, base(cy+pYHead), pt.HeadDesktop, pFont, colorInk, "", "", ""))

	// lists
	ly := cy + pYList
	parts.WriteString(svgRect(leftX+0.5, ly+0.5, pLeftW-1, pListH-1, "#ffffff", "#828790", 0, ""))
	parts.WriteString(svgRect(rightX+0.5, ly+0.5, pRightW-1, pListH-1, "#ffffff", "#828790", 0, ""))

	browsers := [3]string{"Google Chrome", "Google Chrome", "Microsoft Edge"}
	rows := [3]string{}
	for i := range browsers {
		rows[i] = fmt.Sprintf("%d%s%s%s%s", i+1, numberGap, browsers[i], profileSep, t.Profiles[i])
	}
	dLabel := desktopLabel[lang]
	desktopRows := [3]string{
		fmt.Sprintf("2%s%s (%s)", numberGap, thisDesktop[lang], fmt.Sprintf(dLabel, 2)),
		fmt.Sprintf("1%s%s", numberGap, fmt.Sprintf(dLabel, 1)),
		fmt.Sprintf("3%s%s", numberGap, fmt.Sprintf(dLabel, 3)),
	}
	rowY := [3]float64{ly + 2, ly + 2 + pItem, ly + 2 + 2*pItem}

	on1 := anim.shown([][2]float64{{0.0, tRow2}, {tPickerOut[1], Duration}}, 0, 0)
	on2 := anim.shown([][2]float64{{tRow2, tPickerOut[1]}}, 0, 0)
	for i, label := range rows {
		y := rowY[i]
		if i == 0 || i == 1 {
			sel, unsel := on1, on2
			if i == 1 {
				sel, unsel = on2, on1
			}
			fmt.Fprintf(&parts, `<g class="%s">%s%s%s</g>`,
				sel,
				svgRect(leftX+2, y, pLeftW-4, pItem, colorSelect, "", 0, ""),
				svgRect(leftX+2.5, y+0.5, pLeftW-5, pItem-1, "none", "#ffffff", 0, dottedStroke),
				svgText(leftX+5, y+14, label, pFont, "#ffffff", "", "", ""),
			)
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`,
				unsel,
				svgText(leftX+5, y+14, label, pFont, colorInk, "", "", ""),
			)
		} else {
			parts.WriteString(svgText(leftX+5, y+14, label, pFont, colorInk, "", "", ""))
		}
	}
	for i, label := range desktopRows {
		y := rowY[i]
		fill := colorInk
		if i == 0 {
			parts.WriteString(svgRect(rightX+2, y, pRightW-4, pItem, colorSelect, "", 0, ""))
			fill = "#ffffff"
		}
		parts.WriteString(svgText(rightX+5, y+14, label, pFont, fill, "", "", ""))
	}

	parts.WriteString(svgText(leftX, base(cy+pYHint), pt.Hint, pFont, colorInk, "", "", ""))

	// buttons
	by := cy + pYButton
	okX := b.right() - pMargin - 2*pButtonW - pGap
	cancelX := b.right() - pMargin - pButtonW
	parts.WriteString(svgRect(okX+0.5, by+0.5, pButtonW-1, pButtonH-1, "#fdfdfd", "#0067c0", 4, `stroke-width="1.5"`))
	parts.WriteString(svgText(okX+pButtonW/2, by+16.5, pt.OK, pFont, colorInk, "", "middle", ""))
	parts.WriteString(svgRect(cancelX+0.5, by+0.5, pButtonW-1, pButtonH-1, "#fdfdfd", "#c4c4c4", 4, ""))
	parts.WriteString(svgText(cancelX+pButtonW/2, by+16.5, pt.Cancel, pFont, colorInk, "", "middle", ""))
	return parts.String()
}

func isASCII(s string) bool {
	for _, r := range s {
		if r >= 128 {
			return false
		}
	}
	return true
}

func browser(t PickSceneText) string {
	b := browserBox
	stripH, barH := 36.0, 40.0
	var parts strings.Builder
	parts.WriteString(windowFrame(b, stripH, "#dfe3e8", "#ffffff"))

	// tab
	tx := b.X + 10
	fmt.Fprintf(&parts, `<path d="M%s %sq6 0 6-6V%sq0-6 6-6H%sq6 0 6 6V%sq0 6 6 6Z" fill="#ffffff"/>`,
		fmtNum(tx), fmtNum(b.Y+stripH), fmtNum(b.Y+14), fmtNum(tx+206), fmtNum(b.Y+stripH-6))
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="6" fill="#9aa0a6"/>`, fmtNum(tx+22), fmtNum(b.Y+22))
	parts.WriteString(svgText(tx+34, b.Y+26, t.Tab, 12, colorInk, "", "", ""))
	fmt.Fprintf(&parts, `<path d="M%s %sl8 8m0-8l-8 8" stroke="%s"/>`, fmtNum(tx+198), fmtNum(b.Y+18), colorMuted)
	fmt.Fprintf(&parts, `<path d="M%s %sh12m-6-6v12" stroke="%s" stroke-width="1.5"/>`, fmtNum(tx+236), fmtNum(b.Y+22), colorMuted)
	parts.WriteString(captionButtons(b.right(), b.Y, stripH, false))

	// toolbar
	ty := b.Y + stripH
	parts.WriteString(svgRect(b.X+1, ty, b.W-2, barH, "#ffffff", "", 0, ""))
	fmt.Fprintf(&parts, `<path d="M%s %sH%s" stroke="#e1e4e8"/>`, fmtNum(b.X+1), fmtNum(ty+barH-0.5), fmtNum(b.right()-1))
	gy := ty + barH/2
	fmt.Fprintf(&parts, `<path d="M%s %sh12m-12 0l5-5m-5 5l5 5" stroke="%s" stroke-width="1.5" fill="none"/>`, fmtNum(b.X+22), fmtNum(gy), colorMuted)
	fmt.Fprintf(&parts, `<path d="M%s %sh-12m12 0l-5-5m5 5l-5 5" stroke="#bdc1c6" stroke-width="1.5" fill="none"/>`, fmtNum(b.X+60), fmtNum(gy))
	fmt.Fprintf(&parts, `<path d="M%s %sa6 6 0 1 0 2 4" stroke="%s" stroke-width="1.5" fill="none"/>`, fmtNum(b.X+88), fmtNum(gy-5), colorMuted)

	chipRuneLen := float64(utf8.RuneCountInString(t.Chip[1]))
	chipW := 26 + 13*chipRuneLen
	if isASCII(t.Chip[1]) {
		chipW = 26 + 8.5*chipRuneLen
	}
	chipX := b.right() - 16 - chipW
	parts.WriteString(svgRect(b.X+108, gy-14, chipX-b.X-120, 28, "#f1f3f4", "", 14, ""))
	parts.WriteString(svgText(b.X+124, gy+4.5, "example.com", 12.5, colorInk, "", "", ""))
	parts.WriteString(svgRect(chipX, gy-13, chipW, 26, "#e8f0fe", "", 13, ""))
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="10" fill="#1a73e8"/>`, fmtNum(chipX+13), fmtNum(gy))
	parts.WriteString(svgText(chipX+13, gy+4, t.Chip[0], 11, "#ffffff", "700", "middle", ""))
	parts.WriteString(svgText(chipX+28, gy+4.5, t.Chip[1], 12, "#174ea6", "600", "", ""))

	// page
	px := b.X + 64
	py := ty + barH + 74
	parts.WriteString(svgText(px, py, "Example Domain", 24, colorInk, "700", "", ""))
	for i, w := range []float64{470, 500, 210} {
		parts.WriteString(svgRect(px, py+30+float64(i*22), w, 10, "#e3e5e8", "", 5, ""))
	}
	parts.WriteString(svgRect(px, py+112, 150, 10, "#c5d7f2", "", 5, ""))
	return parts.String()
}

type thumbWindow struct {
	box  Box
	fill string
	bar  string
	cls  string
}

func thumbWindows(wins []thumbWindow, x0, y0 float64) string {
	k := thumbW / W
	var parts strings.Builder
	for _, tw := range wins {
		x, y, w, h := x0+tw.box.X*k, y0+tw.box.Y*k, tw.box.W*k, tw.box.H*k
		r := svgRect(x, y, w, h, tw.fill, "#6b7280", 1.2, `stroke-width=".6"`) +
			svgRect(x+0.3, y+0.3, w-0.6, 3.2, tw.bar, "", 1, "")
		if tw.cls != "" {
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`, tw.cls, r)
		} else {
			parts.WriteString(r)
		}
	}
	return parts.String()
}

func strip(lang string, t PickSceneText, pickerAt Box, pickerOn, browserOn string, captions [4]string) string {
	var parts strings.Builder
	parts.WriteString(svgRect(0, ScreenH, W, StripH, colorStripBG, "", 0, ""))
	fmt.Fprintf(&parts, `<path d="M0 %sH%d" stroke="%s"/>`, fmtNum(ScreenH+0.5), int(W), colorStripLine)

	dLabel := desktopLabel[lang]
	for n := 1; n <= 3; n++ {
		x := thumbX0 + float64(n-1)*(thumbW+thumbGap)
		y := thumbY
		fmt.Fprintf(&parts, `<g clip-path="url(#thumb%d)">%s`, n, svgRect(x, y, thumbW, thumbH, "url(#wall)", "", 0, ""))
		switch n {
		case 1:
			parts.WriteString(thumbWindows([]thumbWindow{
				{box: Box{X: 60, Y: 30, W: 600, H: 400}, fill: "#ffffff", bar: colorBrowserBar},
			}, x, y))
		case 2:
			parts.WriteString(thumbWindows([]thumbWindow{
				{box: chatBox, fill: "#ffffff", bar: "#c9b8f5"},
				{box: pickerAt, fill: colorFace, bar: colorTitleBG, cls: pickerOn},
				{box: browserBox, fill: "#ffffff", bar: colorBrowserBar, cls: browserOn},
			}, x, y))
		case 3:
			parts.WriteString(thumbWindows([]thumbWindow{
				{box: Box{X: 260, Y: 70, W: 520, H: 330}, fill: "#ffffff", bar: "#f3f3f3"},
			}, x, y))
		}
		parts.WriteString("</g>")
		current := n == 2
		strokeColor := "#9aa0a6"
		strokeWidth := `stroke-width="1"`
		labelColor := colorMuted
		labelWeight := ""
		if current {
			strokeColor = colorAccent
			strokeWidth = `stroke-width="2.4"`
			labelColor = colorAccent
			labelWeight = "700"
		}
		parts.WriteString(svgRect(x-1, y-1, thumbW+2, thumbH+2, "none", strokeColor, 4, strokeWidth))
		parts.WriteString(svgText(x+thumbW/2, y+thumbH+15, fmt.Sprintf(dLabel, n), 11, labelColor, labelWeight, "middle", ""))
	}

	// step captions
	cy := ScreenH + StripH/2
	fmt.Fprintf(&parts, `<path d="M%s %sV%s" stroke="%s"/>`,
		fmtNum(captionX-22), fmtNum(ScreenH+12), fmtNum(ScreenH+StripH-12), colorStripLine)
	for i, step := range t.Steps {
		fmt.Fprintf(&parts, `<g class="%s"><circle cx="%s" cy="%s" r="11" fill="%s"/>%s%s</g>`,
			captions[i],
			fmtNum(captionX+11), fmtNum(cy), colorAccent,
			svgText(captionX+11, cy+4.5, fmt.Sprintf("%d", i+1), 12.5, "#ffffff", "700", "middle", ""),
			svgText(captionX+30, cy+5, step, 14.5, colorInk, "", "", ""),
		)
	}
	return parts.String()
}

// PickScene renders docs/images/readme-1-pick.<lang>.svg.
func PickScene(lang string) string {
	t := pickSceneTexts[lang]
	anim := newAnim(KeyTime)
	chatSVG, link := chat(t)
	at := pickerBox(link)

	pickerOn := anim.shown([][2]float64{{tPickerIn[1], tPickerOut[0]}}, tPickerIn[1]-tPickerIn[0], tPickerOut[1]-tPickerOut[0])
	browserOn := anim.shown([][2]float64{{tBrowserIn[1], tBrowserOut[0]}}, tBrowserIn[1]-tBrowserIn[0], tBrowserOut[1]-tBrowserOut[0])
	thumbPicker := anim.shown([][2]float64{{tPickerIn[0], tPickerOut[1]}}, 0, 0)
	thumbBrowser := anim.shown([][2]float64{{tBrowserIn[0], tBrowserOut[1]}}, 0, 0)
	spans := [4][][2]float64{
		{{tCaptions[0], tCaptions[1]}, {tCaptions[4], Duration}},
		{{tCaptions[1], tCaptions[2]}},
		{{tCaptions[2], tCaptions[3]}},
		{{tCaptions[3], tCaptions[4]}},
	}
	var captions [4]string
	for i, sp := range spans {
		captions[i] = anim.shown(sp, 0, 0)
	}
	cursorAt := anim.moved([][3]float64{
		{0.0, cursorStart[0], cursorStart[1]},
		{tMove[0], cursorStart[0], cursorStart[1]},
		{tMove[1], link[0], link[1]},
		{Duration, link[0], link[1]},
	})
	ripple := anim.pulse(tClick, 0.45)
	down := anim.shown([][2]float64{{tDown[0] + 0.08, tDown[1]}}, 0.08, 0.12)
	enter := anim.shown([][2]float64{{tEnter[0] + 0.08, tEnter[1]}}, 0.08, 0.12)

	pickerSVG := picker(lang, at, anim)
	keyY := at.bottom() + 18
	body := []string{
		`<g clip-path="url(#screen)">`,
		wallpaper(),
		chatSVG,
		fmt.Sprintf(`<g class="%s">%s</g>`, pickerOn, pickerSVG),
		fmt.Sprintf(`<g class="%s">%s</g>`, browserOn, browser(t)),
		taskbar(),
		fmt.Sprintf(`<g class="%s">%s</g>`, down, keycap(W/2-20, keyY, "↓", 40)),
		fmt.Sprintf(`<g class="%s">%s</g>`, enter, keycap(W/2-36, keyY, "Enter", 72)),
		fmt.Sprintf(`<circle class="%s" cx="%s" cy="%s" r="18" fill="none" stroke="%s" stroke-width="3"/>`,
			ripple, fmtNum(link[0]), fmtNum(link[1]), colorAccent),
		fmt.Sprintf(`<g class="%s" transform="translate(%s %s)">%s</g>`,
			cursorAt, fmtNum(link[0]), fmtNum(link[1]), cursorSVG()),
		"</g>",
		strip(lang, t, at, thumbPicker, thumbBrowser, captions),
	}

	var thumbs strings.Builder
	for n := 1; n <= 3; n++ {
		fmt.Fprintf(&thumbs, `<clipPath id="thumb%d">%s</clipPath>`,
			n, svgRect(thumbX0+float64(n-1)*(thumbW+thumbGap), thumbY, thumbW, thumbH, "#000", "", 3, ""))
	}

	styleLines := make([]string, 0, len(anim.rules)+2)
	styleLines = append(styleLines, fmt.Sprintf("text{font-family:%s}", uiFont))
	styleLines = append(styleLines, anim.rules...)
	styleLines = append(styleLines, "@media (prefers-reduced-motion:reduce){*{animation:none!important}}")

	return fmt.Sprintf(
		`<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d" role="img" `+
			"aria-labelledby=\"title desc\" xml:space=\"preserve\">\n"+
			"%s\n"+
			"<title id=\"title\">%s</title>\n"+
			"<desc id=\"desc\">%s</desc>\n"+
			"<style>\n%s\n</style>\n"+
			`<defs><linearGradient id="wall" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d6e6f7"/>`+
			`<stop offset="1" stop-color="#7ea7d8"/></linearGradient>`+
			`<filter id="shadow" x="-10%%" y="-10%%" width="120%%" height="130%%"><feDropShadow dx="0" dy="3" `+
			`stdDeviation="5" flood-color="#000" flood-opacity=".28"/></filter>`+
			"<clipPath id=\"screen\">%s</clipPath>%s</defs>\n"+
			"%s\n"+
			"%s\n"+
			"</svg>\n",
		int(W), int(H), int(W), int(H),
		MadeByComment,
		escapeText(t.Title),
		escapeText(t.Desc),
		strings.Join(styleLines, "\n"),
		svgRect(0, 0, W, ScreenH, "#000", "", 0, ""),
		thumbs.String(),
		svgRect(0, 0, W, H, colorStripBG, "", 0, ""),
		strings.Join(body, "\n"),
	)
}
