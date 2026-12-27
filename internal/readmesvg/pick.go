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
	// The link in the chat has room up and to the left for the picker window, so that its Open button comes to the
	// cursor and the cursor stays where it clicked.
	chatBox     = Box{X: 396, Y: 116, W: 470, H: 330}
	browserBox  = Box{X: 196, Y: 22, W: 650, H: 424}
	cursorStart = [2]float64{720.0, 430.0}
)

// Modern picker window layout constants, mirroring src/win/picker_ui.rs at ~0.8x 96 DPI.
const (
	pCaption      = 28.0
	pRadius       = 11.0
	pClientW      = 624.0
	pPadX         = 14.0
	pPadTop       = 8.0
	pURLPillH     = 28.0
	pHeaderGap    = 9.0
	pBodyTopGap   = 9.0
	pColGap       = 12.0
	pColHeadH     = 17.0
	pColHeadGap   = 5.0
	pBrowserRowH  = 42.0
	pDesktopRowH  = 32.0
	pRowGap       = 5.0
	pRows         = 3
	pBodyBotGap   = 10.0
	pFooterH      = 42.0
	pCardRadius   = 8.0
	pPillRadius   = 8.0
	pBadgeSize    = 18.0
	pAvatarSize   = 28.0
	pMiniBadgeR   = 6.6
	pMiniIconR    = 5.2
	pButtonW      = 68.0
	pButtonH      = 26.0
	pButtonGap    = 7.0
	pButtonRadius = 6.5

	pInnerW     = pClientW - 2*pPadX
	pLeftW      = 368.0 // ~63% of (pInnerW - pColGap), matching Layout::compute
	pRightW     = pInnerW - pColGap - pLeftW
	pHeaderDivY = pPadTop + pURLPillH + pHeaderGap
	pHeadY      = pHeaderDivY + pBodyTopGap
	pListY      = pHeadY + pColHeadH + pColHeadGap
	pListH      = pRows*pBrowserRowH + (pRows-1)*pRowGap
	pFooterDivY = pListY + pListH + pBodyBotGap
	pClientH    = pFooterDivY + pFooterH
	pW          = pClientW
	pH          = pCaption + pClientH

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

// openButton returns the Open button of the picker window b.
func openButton(b Box) Box {
	return Box{
		X: b.right() - pPadX - pButtonW,
		Y: b.Y + pCaption + pFooterDivY + (pFooterH-pButtonH)/2,
		W: pButtonW,
		H: pButtonH,
	}
}

// openButtonAim returns the spot of the Open button that comes to the cursor, as Rect::aim in src/placement.rs: half its
// height from its right end, where the cursor leaves the label readable.
func openButtonAim(b Box) [2]float64 {
	ok := openButton(b)
	return [2]float64{ok.right() - ok.H/2, ok.Y + ok.H/2}
}

// pickerBox places the picker window for a click on a link, as button_at_cursor in src/placement.rs: its Open button at
// the cursor, inside the work area.
func pickerBox(click [2]float64) Box {
	aim := openButtonAim(Box{W: pW, H: pH})
	x := min(max(click[0]-aim[0], 0), W-pW)
	y := min(max(click[1]-aim[1], 0), WorkBottom-pH)
	return Box{X: x, Y: y, W: pW, H: pH}
}

func pickerAppIcon(x, y float64) string {
	var parts strings.Builder
	parts.WriteString(svgRect(x, y, 14, 14, "#0d9488", "", 3.5, ""))
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="1.6" fill="none" stroke="#ffffff" stroke-width="1.2"/>`,
		fmtNum(x+4), fmtNum(y+7))
	fmt.Fprintf(&parts,
		`<path d="M%s %sC%s %s %s %s %s %sM%s %sC%s %s %s %s %s %s" fill="none" stroke="#ffffff" stroke-width="1.2" stroke-linecap="round"/>`,
		fmtNum(x+5.6), fmtNum(y+7), fmtNum(x+7.4), fmtNum(y+7), fmtNum(x+7.4), fmtNum(y+4.4), fmtNum(x+9.6), fmtNum(y+4.4),
		fmtNum(x+5.6), fmtNum(y+7), fmtNum(x+7.4), fmtNum(y+7), fmtNum(x+7.4), fmtNum(y+9.6), fmtNum(x+9.6), fmtNum(y+9.6))
	fmt.Fprintf(&parts,
		`<path d="M%s %sL%s %sL%s %sZM%s %sL%s %sL%s %sZ" fill="#ffffff"/>`,
		fmtNum(x+9.2), fmtNum(y+3.0), fmtNum(x+11.4), fmtNum(y+4.4), fmtNum(x+9.2), fmtNum(y+5.8),
		fmtNum(x+9.2), fmtNum(y+8.2), fmtNum(x+11.4), fmtNum(y+9.6), fmtNum(x+9.2), fmtNum(y+11.0))
	return parts.String()
}

func pickerKeyBadge(x, y float64, digit string, active bool) string {
	if active {
		return svgRect(x, y, pBadgeSize, pBadgeSize, colorPickerAccent, "", 5, "") +
			svgText(x+pBadgeSize/2, y+12.3, digit, 9.5, "#ffffff", "700", "middle", "")
	}
	return svgRect(x+0.5, y+0.5, pBadgeSize-1, pBadgeSize-1, colorPickerCard, colorPickerKbdBorder, 5, "") +
		svgText(x+pBadgeSize/2, y+12.3, digit, 9.5, colorPickerTextSub, "700", "middle", "")
}

func pickerMiniBrowserBadge(cx, cy float64, browser, ringBG string) string {
	var parts strings.Builder
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="%s"/>`,
		fmtNum(cx), fmtNum(cy), fmtNum(pMiniBadgeR), ringBG)
	if browser == "Microsoft Edge" {
		fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="#0078d4"/>`,
			fmtNum(cx), fmtNum(cy), fmtNum(pMiniIconR))
		fmt.Fprintf(&parts, `<path d="M%s %sA%s %s 0 0 1 %s %sQ%s %s %s %sZ" fill="#34d399"/>`,
			fmtNum(cx-4.8), fmtNum(cy-1.8), fmtNum(pMiniIconR), fmtNum(pMiniIconR),
			fmtNum(cx+4.9), fmtNum(cy+1.7), fmtNum(cx+1.2), fmtNum(cy-1.5), fmtNum(cx-4.8), fmtNum(cy-1.8))
		fmt.Fprintf(&parts, `<path d="M%s %sA%s %s 0 0 0 %s %sQ%s %s %s %sZ" fill="#38bdf8"/>`,
			fmtNum(cx-4.5), fmtNum(cy+2.6), fmtNum(pMiniIconR), fmtNum(pMiniIconR),
			fmtNum(cx+2.8), fmtNum(cy+4.4), fmtNum(cx-1.6), fmtNum(cy+2.2), fmtNum(cx-4.5), fmtNum(cy+2.6))
		fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="1.7" fill="#ffffff"/>`, fmtNum(cx+0.3), fmtNum(cy+0.4))
		return parts.String()
	}
	// Chrome-style 3-sector wheel + center blue dot.
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="#34a853"/>`,
		fmtNum(cx), fmtNum(cy), fmtNum(pMiniIconR))
	fmt.Fprintf(&parts, `<path d="M%s %sL%s %sA%s %s 0 0 1 %s %sZ" fill="#ea4335"/>`,
		fmtNum(cx), fmtNum(cy), fmtNum(cx-4.5), fmtNum(cy-2.6),
		fmtNum(pMiniIconR), fmtNum(pMiniIconR), fmtNum(cx+4.89), fmtNum(cy-1.78))
	fmt.Fprintf(&parts, `<path d="M%s %sL%s %sA%s %s 0 0 1 %s %sZ" fill="#fbbc05"/>`,
		fmtNum(cx), fmtNum(cy), fmtNum(cx+4.89), fmtNum(cy-1.78),
		fmtNum(pMiniIconR), fmtNum(pMiniIconR), fmtNum(cx-1.35), fmtNum(cy+5.02))
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="2.7" fill="#ffffff"/>`, fmtNum(cx), fmtNum(cy))
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="2" fill="#1a73e8"/>`, fmtNum(cx), fmtNum(cy))
	return parts.String()
}

func pickerAvatar(x, y float64, profileName, browser, avatarColor string, portrait bool, cardBG string) string {
	cx := x + pAvatarSize/2
	cy := y + pAvatarSize/2
	r := pAvatarSize / 2
	var parts strings.Builder
	if portrait {
		// Stylized GAIA-like portrait avatar clipped to a circle.
		parts.WriteString(`<g clip-path="url(#avatar1)">`)
		fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="url(#avatarGrad)"/>`,
			fmtNum(cx), fmtNum(cy), fmtNum(r))
		fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="5" fill="#e0f2fe"/>`, fmtNum(cx), fmtNum(cy-2.5))
		fmt.Fprintf(&parts, `<path d="M%s %sC%s %s %s %s %s %sZ" fill="#bae6fd"/>`,
			fmtNum(cx-9.5), fmtNum(cy+13.5), fmtNum(cx-8), fmtNum(cy+4.5),
			fmtNum(cx+8), fmtNum(cy+4.5), fmtNum(cx+9.5), fmtNum(cy+13.5))
		parts.WriteString(`</g>`)
	} else {
		firstRune, _ := utf8.DecodeRuneInString(profileName)
		fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="%s"/>`,
			fmtNum(cx), fmtNum(cy), fmtNum(r), avatarColor)
		parts.WriteString(svgText(cx, cy+4.2, string(firstRune), 11.5, "#ffffff", "700", "middle", ""))
	}
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="none" stroke="#0f172a" stroke-opacity=".1"/>`,
		fmtNum(cx), fmtNum(cy), fmtNum(r-0.5))
	parts.WriteString(pickerMiniBrowserBadge(x+pAvatarSize-4.5, y+pAvatarSize-4.5, browser, cardBG))
	return parts.String()
}

func pickerBrowserCard(x, y float64, index int, profileName, email, browser, avatarColor string, portrait, selected bool) string {
	cardBG := colorPickerCard
	cardBorder := colorPickerDivider
	strokeExtra := ""
	if selected {
		cardBG = colorPickerSelFocused
		cardBorder = colorPickerSelFocusedBorder
		strokeExtra = `stroke-width="1.2"`
	}
	var parts strings.Builder
	parts.WriteString(svgRect(x+0.5, y+0.5, pLeftW-1, pBrowserRowH-1, cardBG, cardBorder, pCardRadius, strokeExtra))
	if selected {
		parts.WriteString(svgRect(x+3, y+6.5, 2.5, pBrowserRowH-13, colorPickerAccent, "", 1.25, ""))
	}
	badgeX := x + 10
	badgeY := y + (pBrowserRowH-pBadgeSize)/2
	parts.WriteString(pickerKeyBadge(badgeX, badgeY, fmt.Sprintf("%d", index+1), selected))

	avatarX := badgeX + pBadgeSize + 8
	avatarY := y + (pBrowserRowH-pAvatarSize)/2
	parts.WriteString(pickerAvatar(avatarX, avatarY, profileName, browser, avatarColor, portrait, cardBG))

	textX := avatarX + pAvatarSize + 10
	sub := browser
	if email != "" {
		sub = email + profileSep + browser
	}
	parts.WriteString(svgText(textX, y+18, profileName, 11, colorPickerTextPrimary, "600", "", ""))
	parts.WriteString(svgText(textX, y+32.5, sub, 9.5, colorPickerTextSub, "", "", ""))
	return parts.String()
}

func pickerDesktopCard(x, y float64, number int, label, nowBadge string, selected bool) string {
	cardBG := colorPickerCard
	cardBorder := colorPickerDivider
	if selected {
		cardBG = colorPickerSelUnfocused
		cardBorder = colorPickerSelUnfocusBorder
	}
	var parts strings.Builder
	parts.WriteString(svgRect(x+0.5, y+0.5, pRightW-1, pDesktopRowH-1, cardBG, cardBorder, pCardRadius, ""))

	badgeX := x + 10
	badgeY := y + (pDesktopRowH-pBadgeSize)/2
	parts.WriteString(pickerKeyBadge(badgeX, badgeY, fmt.Sprintf("%d", number), false))

	textX := badgeX + pBadgeSize + 7
	parts.WriteString(svgText(textX, y+19.8, label, 10.5, colorPickerTextPrimary, "600", "", ""))

	if nowBadge != "" {
		const (
			pillW = 32.0
			pillH = 16.0
		)
		pillX := x + pRightW - 9 - pillW
		pillY := y + (pDesktopRowH-pillH)/2
		parts.WriteString(svgRect(pillX, pillY, pillW, pillH, colorPickerAccentSoftBG, "", pillH/2, ""))
		parts.WriteString(svgText(pillX+pillW/2, pillY+11.2, nowBadge, 8.8, colorPickerAccent, "700", "middle", ""))
	}
	return parts.String()
}

func hintKeyWidth(k string) float64 {
	switch k {
	case "↑↓":
		return 22
	case "Tab":
		return 25
	case "←→":
		return 25
	case "1-9":
		return 22
	case "Enter":
		return 32
	case "Esc":
		return 24
	default:
		return max(20, float64(utf8.RuneCountInString(k))*6+8)
	}
}

func hintLabelWidth(s string) float64 {
	w := 0.0
	for _, r := range s {
		if r > 0x2E80 {
			w += 10.0
		} else {
			w += 5.8
		}
	}
	return w
}

func picker(lang string, b Box, anim *Anim) string {
	t := pickSceneTexts[lang]
	pt := PickerTexts[lang]
	var parts strings.Builder

	// Seamless rounded Windows 11 DWM frame (caption and body share window_bg).
	fmt.Fprintf(&parts, `<g filter="url(#shadow)">%s</g>`,
		svgRect(b.X, b.Y, b.W, b.H, colorPickerBG, colorPickerBorder, pRadius, ""))

	// Title bar: app icon, subtle title text, close button only.
	parts.WriteString(pickerAppIcon(b.X+12, b.Y+7))
	parts.WriteString(svgText(b.X+32, b.Y+18, pt.Title, 11, colorPickerTextSub, "", "", ""))
	closeX := b.right() - 20
	closeY := b.Y + pCaption/2
	fmt.Fprintf(&parts, `<path d="M%s %sl9 9m0-9l-9 9" stroke="%s" stroke-width="1.1"/>`,
		fmtNum(closeX-4.5), fmtNum(closeY-4.5), colorPickerTextSub)

	cx, cy := b.X, b.Y+pCaption
	leftX := cx + pPadX
	rightX := leftX + pLeftW + pColGap

	// URL header pill with globe icon and scheme/host/rest highlighting.
	pillY := cy + pPadTop
	parts.WriteString(svgRect(leftX+0.5, pillY+0.5, pInnerW-1, pURLPillH-1, colorPickerURLBG, colorPickerURLBorder, pPillRadius, ""))
	gx, gy, gr := leftX+17, pillY+pURLPillH/2, 5.5
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="%s" fill="none" stroke="%s" stroke-width="1.15"/>`,
		fmtNum(gx), fmtNum(gy), fmtNum(gr), colorPickerAccent)
	fmt.Fprintf(&parts, `<ellipse cx="%s" cy="%s" rx="2.6" ry="%s" fill="none" stroke="%s" stroke-width="1.05"/>`,
		fmtNum(gx), fmtNum(gy), fmtNum(gr), colorPickerAccent)
	fmt.Fprintf(&parts, `<path d="M%s %sH%s" stroke="%s" stroke-width="1.05"/>`,
		fmtNum(gx-gr), fmtNum(gy), fmtNum(gx+gr), colorPickerAccent)
	fmt.Fprintf(&parts,
		`<text x="%s" y="%s" font-size="11.5"><tspan font-size="10.5" fill="%s">https://</tspan>`+
			`<tspan font-weight="700" fill="%s">example.com</tspan><tspan fill="%s">/</tspan></text>`,
		fmtNum(leftX+30), fmtNum(pillY+18), colorPickerTextMuted, colorPickerTextPrimary, colorPickerTextSub)

	// Header divider.
	fmt.Fprintf(&parts, `<path d="M%s %sH%s" stroke="%s"/>`,
		fmtNum(b.X+1), fmtNum(cy+pHeaderDivY+0.5), fmtNum(b.right()-1), colorPickerDivider)

	// Column headers (left focused with accent dot; both show counts).
	headY := cy + pHeadY
	countText := fmt.Sprintf(countFmt[lang], pRows)
	fmt.Fprintf(&parts, `<circle cx="%s" cy="%s" r="2.5" fill="%s"/>`,
		fmtNum(leftX+6), fmtNum(headY+pColHeadH/2), colorPickerAccent)
	parts.WriteString(svgText(leftX+13, headY+12.3, pt.HeadBrowser, 10.5, colorPickerAccent, "700", "", ""))
	parts.WriteString(svgText(leftX+pLeftW-4, headY+12.3, countText, 9.8, colorPickerTextMuted, "", "end", ""))
	parts.WriteString(svgText(rightX+4, headY+12.3, pt.HeadDesktop, 10.5, colorPickerTextSub, "700", "", ""))
	parts.WriteString(svgText(rightX+pRightW-4, headY+12.3, countText, 9.8, colorPickerTextMuted, "", "end", ""))

	// Left column: browser & profile cards (rows 0 and 1 switch selection at tRow2).
	listY := cy + pListY
	browsers := [3]string{"Google Chrome", "Google Chrome", "Microsoft Edge"}
	avatarColors := [3]string{"#0d9488", "#2563eb", "#7c3aed"}
	portraits := [3]bool{false, true, false}

	on1 := anim.shown([][2]float64{{0.0, tRow2}, {tPickerOut[1], Duration}}, 0, 0)
	on2 := anim.shown([][2]float64{{tRow2, tPickerOut[1]}}, 0, 0)
	for i := range pRows {
		ry := listY + float64(i)*(pBrowserRowH+pRowGap)
		switch i {
		case 0:
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`, on1,
				pickerBrowserCard(leftX, ry, i, t.Profiles[i], t.Emails[i], browsers[i], avatarColors[i], portraits[i], true))
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`, on2,
				pickerBrowserCard(leftX, ry, i, t.Profiles[i], t.Emails[i], browsers[i], avatarColors[i], portraits[i], false))
		case 1:
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`, on2,
				pickerBrowserCard(leftX, ry, i, t.Profiles[i], t.Emails[i], browsers[i], avatarColors[i], portraits[i], true))
			fmt.Fprintf(&parts, `<g class="%s">%s</g>`, on1,
				pickerBrowserCard(leftX, ry, i, t.Profiles[i], t.Emails[i], browsers[i], avatarColors[i], portraits[i], false))
		default:
			parts.WriteString(pickerBrowserCard(leftX, ry, i, t.Profiles[i], t.Emails[i], browsers[i], avatarColors[i], portraits[i], false))
		}
	}

	// Right column: desktop cards (current Desktop 2 first and selected, unfocused).
	dLabel := desktopLabel[lang]
	desktopNums := [3]int{2, 1, 3}
	for i, n := range desktopNums {
		ry := listY + float64(i)*(pDesktopRowH+pRowGap)
		nowBadge := ""
		if i == 0 {
			nowBadge = currentDesktopBadge[lang]
		}
		parts.WriteString(pickerDesktopCard(rightX, ry, n, fmt.Sprintf(dLabel, n), nowBadge, i == 0))
	}

	// Footer divider, keycap shortcut hints, and rounded buttons (Cancel secondary, Open primary).
	fy := cy + pFooterDivY
	fmt.Fprintf(&parts, `<path d="M%s %sH%s" stroke="%s"/>`,
		fmtNum(b.X+1), fmtNum(fy+0.5), fmtNum(b.right()-1), colorPickerDivider)

	const kbdH = 16.0
	kbdY := fy + (pFooterH-kbdH)/2
	hx := leftX
	for _, grp := range pickerFooterHints[lang] {
		for _, k := range grp.keys {
			kw := hintKeyWidth(k)
			parts.WriteString(svgRect(hx+0.5, kbdY+0.5, kw-1, kbdH-1, colorPickerCard, colorPickerKbdBorder, 4, ""))
			parts.WriteString(svgText(hx+kw/2, kbdY+11.2, k, 8.5, colorPickerTextPrimary, "600", "middle", ""))
			hx += kw + 3
		}
		parts.WriteString(svgText(hx+1, kbdY+11.5, grp.label, 9.2, colorPickerTextSub, "", "", ""))
		hx += hintLabelWidth(grp.label) + 11
	}

	ok := openButton(b)
	cancelX := ok.X - pButtonGap - pButtonW
	parts.WriteString(svgRect(cancelX+0.5, ok.Y+0.5, pButtonW-1, pButtonH-1, colorPickerCard, colorPickerBtnSecBorder, pButtonRadius, ""))
	parts.WriteString(svgText(cancelX+pButtonW/2, ok.Y+16.5, pt.Cancel, 10.5, colorPickerTextPrimary, "600", "middle", ""))
	// The cursor is on Open from the moment the window comes up.
	parts.WriteString(svgRect(ok.X, ok.Y, ok.W, ok.H, colorPickerAccentHover, "", pButtonRadius, ""))
	parts.WriteString(svgText(ok.X+ok.W/2, ok.Y+16.5, pt.OK, 10.5, "#ffffff", "600", "middle", ""))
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
				{box: pickerAt, fill: colorPickerBG, bar: colorPickerBG, cls: pickerOn},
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
	avatar1CX := at.X + pPadX + 10 + pBadgeSize + 8 + pAvatarSize/2
	avatar1CY := at.Y + pCaption + pListY + (pBrowserRowH + pRowGap) + pBrowserRowH/2
	avatarDef := fmt.Sprintf(
		`<linearGradient id="avatarGrad" x1="0" y1="0" x2="1" y2="1">`+
			`<stop offset="0" stop-color="#3b82f6"/><stop offset="1" stop-color="#1d4ed8"/></linearGradient>`+
			`<clipPath id="avatar1"><circle cx="%s" cy="%s" r="%s"/></clipPath>`,
		fmtNum(avatar1CX), fmtNum(avatar1CY), fmtNum(pAvatarSize/2),
	)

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
			"<clipPath id=\"screen\">%s</clipPath>%s%s</defs>\n"+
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
		avatarDef,
		svgRect(0, 0, W, H, colorStripBG, "", 0, ""),
		strings.Join(body, "\n"),
	)
}
