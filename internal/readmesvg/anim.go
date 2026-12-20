package readmesvg

import (
	"fmt"
	"strings"
)

// Box represents a rectangle in SVG coordinates.
type Box struct {
	X float64
	Y float64
	W float64
	H float64
}

func (b Box) right() float64  { return b.X + b.W }
func (b Box) bottom() float64 { return b.Y + b.H }

var xmlTextReplacer = strings.NewReplacer(
	"&", "&amp;",
	"<", "&lt;",
	">", "&gt;",
)

// escapeText matches Python's html.escape(s, quote=False).
func escapeText(s string) string {
	return xmlTextReplacer.Replace(s)
}

// fmtNum formats a number as SVG writes it: at most 2 decimals, no trailing zeros.
func fmtNum(v float64) string {
	s := fmt.Sprintf("%.2f", v)
	s = strings.TrimRight(s, "0")
	s = strings.TrimRight(s, ".")
	if s == "-0" {
		return "0"
	}
	return s
}

type animStop struct {
	t      float64
	value  string
	timing string
}

// Anim collects CSS @keyframes rules. Each animated element gets its own class,
// whose plain style is its value at keyTime.
type Anim struct {
	rules   []string
	keyTime float64
}

func newAnim(keyTime float64) *Anim {
	return &Anim{keyTime: keyTime}
}

func (a *Anim) add(prop string, stops []animStop, plain *string) string {
	name := fmt.Sprintf("k%d", len(a.rules)+1)
	var frames strings.Builder
	for _, st := range stops {
		fmt.Fprintf(&frames, "%s%%{%s:%s;animation-timing-function:%s}",
			fmtNum(st.t/Duration*100), prop, st.value, st.timing)
	}
	plainRule := ""
	if plain != nil {
		plainRule = fmt.Sprintf("%s:%s;", prop, *plain)
	}
	rule := fmt.Sprintf("@keyframes %s{%s}\n.%s{%sanimation:%s %ss infinite}",
		name, frames.String(), name, plainRule, name, fmtNum(Duration))
	a.rules = append(a.rules, rule)
	return name
}

func (a *Anim) shown(spans [][2]float64, fadeIn, fadeOut float64) string {
	var stops []animStop
	put := func(t float64, value, timing string) {
		if t < 0 {
			t = 0
		}
		if t > Duration {
			t = Duration
		}
		if len(stops) > 0 && stops[len(stops)-1].t == t {
			stops[len(stops)-1] = animStop{t: t, value: value, timing: timing}
		} else {
			stops = append(stops, animStop{t: t, value: value, timing: timing})
		}
	}

	initial := "0"
	if spans[0][0] <= 0.0 {
		initial = "1"
	}
	put(0.0, initial, "step-end")
	for _, sp := range spans {
		start, end := sp[0], sp[1]
		if fadeIn != 0 && start > 0 {
			put(start-fadeIn, "0", "ease-out")
		}
		put(start, "1", "step-end")
		if end < Duration {
			if fadeOut != 0 {
				put(end, "1", "ease-in")
				put(end+fadeOut, "0", "step-end")
			} else {
				put(end, "0", "step-end")
			}
		}
	}
	put(Duration, stops[len(stops)-1].value, "step-end")

	plain := "0"
	for _, sp := range spans {
		s, e := sp[0], sp[1]
		adj := 0.0
		if s > 0 {
			adj = fadeIn
		}
		if s-adj <= a.keyTime && a.keyTime < e {
			plain = "1"
			break
		}
	}
	return a.add("opacity", stops, &plain)
}

func (a *Anim) moved(points [][3]float64) string {
	stops := make([]animStop, 0, len(points))
	for i, pt := range points {
		t, x, y := pt[0], pt[1], pt[2]
		timing := "step-end"
		if i+1 < len(points) {
			nxt := points[i+1]
			if nxt[1] != x || nxt[2] != y {
				timing = "ease-in-out"
			}
		}
		stops = append(stops, animStop{
			t:      t,
			value:  fmt.Sprintf("translate(%spx,%spx)", fmtNum(x), fmtNum(y)),
			timing: timing,
		})
	}
	return a.add("transform", stops, nil)
}

func (a *Anim) pulse(at, length float64) string {
	pa := at / Duration * 100
	pb := (at + length) / Duration * 100
	name := fmt.Sprintf("k%d", len(a.rules)+1)
	rule := fmt.Sprintf(
		"@keyframes %s{0%%{opacity:0;transform:scale(.2);animation-timing-function:step-end}"+
			"%s%%{opacity:.9;transform:scale(.2);animation-timing-function:ease-out}"+
			"%s%%{opacity:0;transform:scale(1);animation-timing-function:step-end}"+
			"100%%{opacity:0;transform:scale(1)}}\n"+
			".%s{opacity:0;transform-box:fill-box;transform-origin:50%% 50%%;"+
			"animation:%s %ss infinite}",
		name, fmtNum(pa), fmtNum(pb), name, name, fmtNum(Duration),
	)
	a.rules = append(a.rules, rule)
	return name
}

// Drawing helpers.

const (
	dottedStroke = `stroke-dasharray="1 1"` // the focus rectangle of a ListBox row
	keyStroke    = `stroke-width="1.2"`
)

func svgText(x, y float64, s string, size float64, fill, weight, anchor, extra string) string {
	attrs := []string{
		fmt.Sprintf(`x="%s"`, fmtNum(x)),
		fmt.Sprintf(`y="%s"`, fmtNum(y)),
		fmt.Sprintf(`font-size="%s"`, fmtNum(size)),
		fmt.Sprintf(`fill="%s"`, fill),
	}
	if weight != "" {
		attrs = append(attrs, fmt.Sprintf(`font-weight="%s"`, weight))
	}
	if anchor != "" {
		attrs = append(attrs, fmt.Sprintf(`text-anchor="%s"`, anchor))
	}
	if extra != "" {
		attrs = append(attrs, extra)
	}
	return fmt.Sprintf("<text %s>%s</text>", strings.Join(attrs, " "), escapeText(s))
}

func svgRect(x, y, w, h float64, fill, stroke string, rx float64, extra string) string {
	attrs := []string{
		fmt.Sprintf(`x="%s"`, fmtNum(x)),
		fmt.Sprintf(`y="%s"`, fmtNum(y)),
		fmt.Sprintf(`width="%s"`, fmtNum(w)),
		fmt.Sprintf(`height="%s"`, fmtNum(h)),
		fmt.Sprintf(`fill="%s"`, fill),
	}
	if rx != 0 {
		attrs = append(attrs, fmt.Sprintf(`rx="%s"`, fmtNum(rx)))
	}
	if stroke != "" {
		attrs = append(attrs, fmt.Sprintf(`stroke="%s"`, stroke))
	}
	if extra != "" {
		attrs = append(attrs, extra)
	}
	return fmt.Sprintf("<rect %s/>", strings.Join(attrs, " "))
}

func captionButtons(right, top, height float64, closeOnly bool) string {
	cy := top + height/2
	var b strings.Builder
	x := right - 23
	fmt.Fprintf(&b, `<path d="M%s %sl10 10m0-10l-10 10" stroke="%s" stroke-width="1"/>`,
		fmtNum(x-5), fmtNum(cy-5), colorInk)
	if !closeOnly {
		x -= 46
		b.WriteString(svgRect(x-5, cy-5, 10, 10, "none", colorInk, 1, `stroke-width="1"`))
		x -= 46
		fmt.Fprintf(&b, `<path d="M%s %sh10" stroke="%s" stroke-width="1"/>`,
			fmtNum(x-5), fmtNum(cy), colorInk)
	}
	return b.String()
}

func windowFrame(b Box, titleH float64, titleFill, bodyFill string) string {
	return fmt.Sprintf(
		`<g filter="url(#shadow)">%s</g><path d="M%s %sV%sa7.5 7.5 0 0 1 7.5-7.5H%sa7.5 7.5 0 0 1 7.5 7.5V%sZ" fill="%s"/>`,
		svgRect(b.X, b.Y, b.W, b.H, bodyFill, colorFrame, 8, ""),
		fmtNum(b.X+0.5), fmtNum(b.Y+titleH), fmtNum(b.Y+8), fmtNum(b.right()-8), fmtNum(b.Y+titleH), titleFill,
	)
}

func cursorSVG() string {
	return `<path d="M0 0V17.5L4.4 13.4 7.5 20.6 10.4 19.3 7.4 12.3H13.2Z" fill="#ffffff" stroke="#000000" ` +
		`stroke-width="1.1" stroke-linejoin="round"/>`
}

func keycap(x, y float64, label string, w float64) string {
	return fmt.Sprintf(`<g filter="url(#shadow)">%s</g>%s%s`,
		svgRect(x, y, w, 34, "#ffffff", "#9aa0a6", 6, keyStroke),
		svgRect(x+0.6, y+29, w-1.2, 4.4, "#e3e5e8", "", 2, ""),
		svgText(x+w/2, y+22, label, 15, colorInk, "600", "middle", ""),
	)
}
