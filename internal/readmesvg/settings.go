package readmesvg

import (
	"fmt"
	"math"
	"strings"
)

const (
	settingsScreenH = 510.0
	settingsH       = settingsScreenH + StripH
	settingsK       = 0.78 // the settings window at about 0.8 of its size at 96 DPI (its layout is in DIPs)
	sFont           = 11.0
	sCaption        = 30.0
	sClientW        = 640.0 // DIPs, as in layout()
	sY              = 14.0
	rowID           = "edge/Default" // the row of Microsoft Edge · Testing
	sampleVersion   = "0.1.0"
	exeShown        = `C:\Users\you\AppData\…\link-picker.exe`

	sDuration = Duration
	sKeyTime  = 3.0 // the plain frame: a row unchecked, in the README's language
)

var (
	sX           = math.RoundToEven((W - sClientW*settingsK) / 2)
	tSMove1      = [2]float64{0.6, 1.6} // the cursor to the third row's check box
	tSClick1     = 1.7
	tSUncheck    = 1.75
	tSMove2      = [2]float64{3.4, 4.3} // the cursor to the language box
	tSClick2     = 4.4
	tSDrop       = 4.45                 // the list of languages opens
	tSMove3      = [2]float64{5.0, 5.6} // the cursor to the other language
	tSHover      = 5.6
	tSClick3     = 5.8
	tSSwitch     = [2]float64{5.85, 6.15} // the window switches language
	tSBack       = [2]float64{11.2, 11.6} // back to the first state for the next loop
	sCursorStart = [2]float64{760.0, 470.0}
)

func dip(v float64) float64 {
	return v * settingsK
}

func textWidth(s string) float64 {
	w := 0.0
	for _, r := range s {
		if r > 0x2E80 {
			w += 11.5
		} else {
			w += 6.1
		}
	}
	return w
}

func sButton(x, y, w, h float64, label string, disabled bool) string {
	stroke := "#c4c4c4"
	fill := colorInk
	if disabled {
		stroke = "#d0d0d0"
		fill = "#a3a3a3"
	}
	return svgRect(x+0.5, y+0.5, w-1, h-1, "#fdfdfd", stroke, 3, "") +
		svgText(x+w/2, y+h/2+4, label, sFont, fill, "", "middle", "")
}

func buttonWidth(label string) float64 {
	return max(dip(84), textWidth(label)+dip(28))
}

func sCheckbox(x, y float64, checked bool) string {
	size := dip(13) + 2
	if checked {
		return svgRect(x, y, size, size, colorAccent, "", 2, "") +
			fmt.Sprintf(`<path d="M%s %sl%s %sl%s -%s" stroke="#ffffff" stroke-width="1.6" fill="none"/>`,
				fmtNum(x+2.6), fmtNum(y+size/2), fmtNum(size*0.27), fmtNum(size*0.27), fmtNum(size*0.42), fmtNum(size*0.5))
	}
	return svgRect(x+0.5, y+0.5, size-1, size-1, "#ffffff", "#5f6368", 2, "")
}

func sGroup(x, y, w, h float64, caption string) string {
	top := y + 7
	return svgRect(x+0.5, top+0.5, w-1, h-7-1, "none", "#d6d6d6", 3, "") +
		svgRect(x+6, y, textWidth(caption)+8, 14, colorFace, "", 0, "") +
		svgText(x+10, y+11, caption, sFont, colorInk, "", "", "")
}

func sCombo(x, y, w, h float64, label string) string {
	return svgRect(x+0.5, y+0.5, w-1, h-1, "#ffffff", "#8a8a8a", 3, "") +
		svgText(x+7, y+h/2+4, label, sFont, colorInk, "", "", "") +
		fmt.Sprintf(`<path d="M%s %sl4 4 4-4" stroke="%s" stroke-width="1.2" fill="none"/>`,
			fmtNum(x+w-17), fmtNum(y+h/2-2), colorInk)
}

type settingsLayout struct {
	x, y, w, h  float64
	cy          float64
	ix, iw      float64
	gx, gw      float64
	groups      map[string][2]float64
	bh          float64
	regLineY    float64
	defaultY    float64
	regButtonsY float64
	langY       float64
	langLabelW  float64
	comboX      float64
	comboW      float64
	rememberY   float64
	savedY      float64
	noteY       float64
	listY       float64
	colW        float64
	listW       float64
	listH       float64
	itemH       float64
	startY      float64
	versionY    float64
	bottomY     float64
}

func newSettingsLayout(lang string) settingsLayout {
	wt := WindowTexts[lang]
	x := sX
	y := sY
	w := dip(sClientW)
	cx, cy := x, y+sCaption
	ix := cx + dip(22)
	iw := dip(596)
	langLabelW := textWidth(wt.LanguageLabel)
	comboX := ix + langLabelW + dip(10)
	comboW := min(dip(340), ix+iw-comboX)
	colW := max(buttonWidth(wt.Up), buttonWidth(wt.Down), buttonWidth(wt.ResetOrder))
	return settingsLayout{
		x:  x,
		y:  y,
		w:  w,
		h:  sCaption + dip(574),
		cy: cy,
		ix: ix,
		iw: iw,
		gx: cx + dip(12),
		gw: dip(616),
		groups: map[string][2]float64{
			"registration": {12, 114},
			"language":     {122, 180},
			"last":         {188, 272},
			"rows":         {280, 436},
			"start":        {444, 528},
		},
		bh:          dip(26),
		regLineY:    cy + dip(34),
		defaultY:    cy + dip(54),
		regButtonsY: cy + dip(78),
		langY:       cy + dip(144),
		langLabelW:  langLabelW,
		comboX:      comboX,
		comboW:      comboW,
		rememberY:   cy + dip(210),
		savedY:      cy + dip(236),
		noteY:       cy + dip(302),
		listY:       cy + dip(324),
		colW:        colW,
		listW:       iw - colW - dip(8),
		listH:       dip(102),
		itemH:       dip(24),
		startY:      cy + dip(466),
		versionY:    cy + dip(492),
		bottomY:     cy + dip(536),
	}
}

func (l settingsLayout) rowCheckbox(i int) [2]float64 {
	return [2]float64{
		l.ix + 4 + (dip(13)+2)/2,
		l.listY + 3 + float64(i)*l.itemH + l.itemH/2,
	}
}

func settingsWindow(lang string, lay settingsLayout, checks [3]string, status, combo string) string {
	wt := WindowTexts[lang]
	line := settingsLines[lang]
	t := settingsSceneTexts[lang]
	b := Box{X: lay.x, Y: lay.y, W: lay.w, H: lay.h}
	var parts strings.Builder
	parts.WriteString(windowFrame(b, sCaption, colorTitleBG, colorFace))
	parts.WriteString(svgRect(b.X+11, b.Y+9, 13, 11, "#ffffff", "#5f6368", 1.5, `stroke-width="1"`))
	parts.WriteString(svgRect(b.X+11, b.Y+9, 13, 3, "#5f6368", "", 0, ""))
	parts.WriteString(svgText(b.X+32, b.Y+19.5, wt.Title, 12, colorInk, "", "", ""))
	parts.WriteString(captionButtons(b.right(), b.Y, sCaption, false))

	groupOrder := []struct {
		key     string
		caption string
	}{
		{"registration", wt.GroupRegistration},
		{"language", wt.GroupLanguage},
		{"last", wt.GroupLast},
		{"rows", wt.GroupRows},
		{"start", wt.GroupStart},
	}
	for _, g := range groupOrder {
		span := lay.groups[g.key]
		parts.WriteString(sGroup(lay.gx, lay.cy+dip(span[0]), lay.gw, dip(span[1]-span[0]), g.caption))
	}

	const base = 11.5
	ix := lay.ix

	// Registration
	parts.WriteString(svgText(ix, lay.regLineY+base, formatBraces(line.RegisteredFmt, line.RegisteredBody), sFont, colorInk, "", "", ""))
	parts.WriteString(svgText(ix, lay.defaultY+base, line.Default, sFont, colorInk, "", "", ""))
	x := ix
	for _, label := range []string{wt.OpenDefaultApps, wt.RegisterAgain, wt.Unregister} {
		w := buttonWidth(label)
		parts.WriteString(sButton(x, lay.regButtonsY, w, lay.bh, label, false))
		x += w + dip(8)
	}

	// Language
	parts.WriteString(svgText(ix, lay.langY+(lay.bh-dip(16))/2+base, wt.LanguageLabel, sFont, colorInk, "", "", ""))
	parts.WriteString(sCombo(lay.comboX, lay.langY, lay.comboW, lay.bh, combo))

	// Last choice
	parts.WriteString(sCheckbox(ix, lay.rememberY+2, true))
	parts.WriteString(svgText(ix+dip(13)+8, lay.rememberY+base+1, wt.RememberLast, sFont, colorInk, "", "", ""))
	fw := buttonWidth(wt.ForgetLast)
	parts.WriteString(svgText(ix, lay.savedY+(lay.bh-dip(16))/2+base, formatBraces(line.Saved, t.Saved), sFont, colorInk, "", "", ""))
	parts.WriteString(sButton(ix+lay.iw-fw, lay.savedY, fw, lay.bh, wt.ForgetLast, false))

	// Browsers and profiles
	parts.WriteString(svgText(ix, lay.noteY+base, wt.RowsNote, sFont, colorInk, "", "", ""))
	parts.WriteString(svgRect(ix+0.5, lay.listY+0.5, lay.listW-1, lay.listH-1, "#ffffff", "#828790", 0, ""))
	browsers := [3]string{"Google Chrome", "Google Chrome", "Microsoft Edge"}
	parts.WriteString(svgRect(ix+1.5, lay.listY+3, lay.listW-3, lay.itemH, "#e5e5e5", "", 0, ""))
	for i, br := range browsers {
		y := lay.listY + 3 + float64(i)*lay.itemH
		bx := ix + 4
		by := y + (lay.itemH-(dip(13)+2))/2
		state := checks[i]
		if state == "on" || state == "off" {
			parts.WriteString(sCheckbox(bx, by, state == "on"))
		} else {
			parts.WriteString(sCheckbox(bx, by, false))
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`, state, sCheckbox(bx, by, true))
		}
		parts.WriteString(svgText(bx+dip(13)+8, y+lay.itemH/2+4, br+profileSep+t.Profiles[i], sFont, colorInk, "", "", ""))
	}
	bx := ix + lay.listW + dip(8)
	rowBtns := []struct {
		label    string
		disabled bool
	}{
		{wt.Up, true},
		{wt.Down, false},
		{wt.ResetOrder, false},
	}
	for i, btn := range rowBtns {
		parts.WriteString(sButton(bx, lay.listY+float64(i)*(lay.bh+dip(6)), lay.colW, lay.bh, btn.label, btn.disabled))
	}

	// Start menu and location
	parts.WriteString(sCheckbox(ix, lay.startY+2, true))
	parts.WriteString(svgText(ix+dip(13)+8, lay.startY+base+1, wt.StartMenu, sFont, colorInk, "", "", ""))
	ow := buttonWidth(wt.OpenFolder)
	parts.WriteString(svgText(ix, lay.versionY+(lay.bh-dip(16))/2+base,
		formatBraces(line.Version, sampleVersion, exeShown), sFont, colorInk, "", "", ""))
	parts.WriteString(sButton(ix+lay.iw-ow, lay.versionY, ow, lay.bh, wt.OpenFolder, false))

	// status line and Close
	cw := buttonWidth(wt.Close)
	if status != "" {
		parts.WriteString(svgText(lay.x+dip(12), lay.bottomY+(lay.bh-dip(16))/2+base, status, sFont, colorInk, "", "", ""))
	}
	parts.WriteString(sButton(lay.x+lay.w-dip(12)-cw, lay.bottomY, cw, lay.bh, wt.Close, false))
	return parts.String()
}

func languageList(lang string, lay settingsLayout, hoverCurrent, hoverOther string) (string, [2]float64) {
	items := [3]string{
		"English",
		"日本語",
		formatBraces(settingsLines[lang].SameAsWindows, langName[lang]),
	}
	other := 0
	if lang == "en" {
		other = 1
	}
	const itemH = 19.0
	x, y, w := lay.comboX, lay.langY+lay.bh, lay.comboW
	var parts strings.Builder
	fmt.Fprintf(&parts, `<g filter="url(#shadow)">%s</g>`, svgRect(x, y, w, itemH*3+2, "#ffffff", "#8a8a8a", 0, ""))
	for i, item := range items {
		iy := y + 1 + float64(i)*itemH
		switch i {
		case 2:
			fmt.Fprintf(&parts, `<g class="%s">%s%s</g>`,
				hoverCurrent,
				svgRect(x+1, iy, w-2, itemH, colorSelect, "", 0, ""),
				svgText(x+7, iy+13.5, item, sFont, "#ffffff", "", "", ""),
			)
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`,
				hoverOther,
				svgText(x+7, iy+13.5, item, sFont, colorInk, "", "", ""),
			)
		case other:
			fmt.Fprintf(&parts, `<g class="%s">%s%s</g>`,
				hoverOther,
				svgRect(x+1, iy, w-2, itemH, colorSelect, "", 0, ""),
				svgText(x+7, iy+13.5, item, sFont, "#ffffff", "", "", ""),
			)
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`,
				hoverCurrent,
				svgText(x+7, iy+13.5, item, sFont, colorInk, "", "", ""),
			)
		default:
			parts.WriteString(svgText(x+7, iy+13.5, item, sFont, colorInk, "", "", ""))
		}
	}
	otherMid := [2]float64{x + 60, y + 1 + float64(other)*itemH + itemH/2}
	return parts.String(), otherMid
}

func settingsStrip(t SettingsSceneText, captions [2]string) string {
	var parts strings.Builder
	parts.WriteString(svgRect(0, settingsScreenH, W, StripH, colorStripBG, "", 0, ""))
	fmt.Fprintf(&parts, `<path d="M0 %sH%d" stroke="%s"/>`, fmtNum(settingsScreenH+0.5), int(W), colorStripLine)
	cy := settingsScreenH + StripH/2
	const x = 40.0
	for i, step := range t.Steps {
		fmt.Fprintf(&parts, `<g class="%s"><circle cx="%s" cy="%s" r="11" fill="%s"/>%s%s</g>`,
			captions[i],
			fmtNum(x+11), fmtNum(cy), colorAccent,
			svgText(x+11, cy+4.5, fmt.Sprintf("%d", i+1), 12.5, "#ffffff", "700", "middle", ""),
			svgText(x+30, cy+5, step, 14.5, colorInk, "", "", ""),
		)
	}
	return parts.String()
}

// SettingsScene renders docs/images/readme-2-settings.<lang>.svg.
func SettingsScene(lang string) string {
	otherLang := "en"
	if lang == "en" {
		otherLang = "ja"
	}
	t := settingsSceneTexts[lang]
	anim := newAnim(sKeyTime)
	lay := newSettingsLayout(lang)
	otherLay := newSettingsLayout(otherLang)
	back := tSBack[1]

	checked := anim.shown([][2]float64{{0.0, tSUncheck}, {back, sDuration}}, 0, 0)
	status1 := anim.shown([][2]float64{{tSUncheck, back}}, 0, 0)
	otherOn := anim.shown([][2]float64{{tSSwitch[1], tSBack[0]}}, tSSwitch[1]-tSSwitch[0], tSBack[1]-tSBack[0])
	drop := anim.shown([][2]float64{{tSDrop, tSClick3}}, 0, 0)
	hoverCurrent := anim.shown([][2]float64{{0.0, tSHover}}, 0, 0)
	hoverOther := anim.shown([][2]float64{{tSHover, sDuration}}, 0, 0)
	captions := [2]string{
		anim.shown([][2]float64{{0.0, tSMove2[0]}, {back, sDuration}}, 0, 0),
		anim.shown([][2]float64{{tSMove2[0], back}}, 0, 0),
	}

	row3 := lay.rowCheckbox(2)
	comboAt := [2]float64{lay.comboX + lay.comboW - 13, lay.langY + lay.bh/2}
	listSVG, otherItem := languageList(lang, lay, hoverCurrent, hoverOther)
	cursorAt := anim.moved([][3]float64{
		{0.0, sCursorStart[0], sCursorStart[1]},
		{tSMove1[0], sCursorStart[0], sCursorStart[1]},
		{tSMove1[1], row3[0], row3[1]},
		{tSMove2[0], row3[0], row3[1]},
		{tSMove2[1], comboAt[0], comboAt[1]},
		{tSMove3[0], comboAt[0], comboAt[1]},
		{tSMove3[1], otherItem[0], otherItem[1]},
		{tSBack[0], otherItem[0], otherItem[1]},
		{tSBack[1] + 0.3, sCursorStart[0], sCursorStart[1]},
		{sDuration, sCursorStart[0], sCursorStart[1]},
	})
	pulseTimes := [3]float64{tSClick1, tSClick2, tSClick3}
	var pulses [3]string
	for i, at := range pulseTimes {
		pulses[i] = anim.pulse(at, 0.45)
	}

	statusText := formatBraces(settingsLines[lang].SetTo, "browser."+rowID, "off")
	otherStatus := formatBraces(settingsLines[otherLang].SetTo, "lang", otherLang)
	first := settingsWindow(lang, lay, [3]string{"on", "on", checked}, "",
		formatBraces(settingsLines[lang].SameAsWindows, langName[lang]))
	statusLayer := svgText(lay.x+dip(12), lay.bottomY+(lay.bh-dip(16))/2+11.5, statusText, sFont, colorInk, "", "", "")
	second := settingsWindow(otherLang, otherLay, [3]string{"on", "on", "off"}, otherStatus, langName[otherLang])

	ringPoints := [3][2]float64{row3, comboAt, otherItem}
	var rings strings.Builder
	for i, pt := range ringPoints {
		fmt.Fprintf(&rings, `<circle class="%s" cx="%s" cy="%s" r="16" fill="none" stroke="%s" stroke-width="3"/>`,
			pulses[i], fmtNum(pt[0]), fmtNum(pt[1]), colorAccent)
	}

	body := []string{
		`<g clip-path="url(#screen)">`,
		svgRect(0, 0, W, settingsScreenH, "url(#wall)", "", 0, ""),
		first,
		fmt.Sprintf(`<g class="%s">%s</g>`, status1, statusLayer),
		fmt.Sprintf(`<g class="%s">%s</g>`, otherOn, second),
		fmt.Sprintf(`<g class="%s">%s</g>`, drop, listSVG),
		rings.String(),
		fmt.Sprintf(`<g class="%s" transform="translate(%s %s)">%s</g>`,
			cursorAt, fmtNum(row3[0]), fmtNum(row3[1]), cursorSVG()),
		"</g>",
		settingsStrip(t, captions),
	}

	styleLines := make([]string, 0, len(anim.rules)+2)
	styleLines = append(styleLines, fmt.Sprintf("text{font-family:%s}", uiFont))
	styleLines = append(styleLines, anim.rules...)
	styleLines = append(styleLines, "@media (prefers-reduced-motion:reduce){*{animation:none!important}}")

	return fmt.Sprintf(
		`<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d" `+
			"role=\"img\" aria-labelledby=\"title desc\" xml:space=\"preserve\">\n"+
			"%s\n"+
			"<title id=\"title\">%s</title>\n"+
			"<desc id=\"desc\">%s</desc>\n"+
			"<style>\n%s\n</style>\n"+
			`<defs><linearGradient id="wall" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d6e6f7"/>`+
			`<stop offset="1" stop-color="#7ea7d8"/></linearGradient>`+
			`<filter id="shadow" x="-10%%" y="-10%%" width="120%%" height="130%%"><feDropShadow dx="0" dy="3" `+
			`stdDeviation="5" flood-color="#000" flood-opacity=".28"/></filter>`+
			"<clipPath id=\"screen\">%s</clipPath></defs>\n"+
			"%s\n"+
			"%s\n"+
			"</svg>\n",
		int(W), int(settingsH), int(W), int(settingsH),
		MadeByComment,
		escapeText(t.Title),
		escapeText(t.Desc),
		strings.Join(styleLines, "\n"),
		svgRect(0, 0, W, settingsScreenH, "#000", "", 0, ""),
		svgRect(0, 0, W, settingsH, colorStripBG, "", 0, ""),
		strings.Join(body, "\n"),
	)
}
