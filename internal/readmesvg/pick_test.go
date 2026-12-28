package readmesvg

import "testing"

// The picture shows what open-button-at-cursor does: the window comes up inside the work area with its Open button under
// the cursor, which stays where it clicked the link.
func TestPickerComesUpWithOpenUnderTheCursor(t *testing.T) {
	for _, lang := range Langs {
		_, link := chat(pickSceneTexts[lang])
		at := pickerBox(link)
		if at.X < 0 || at.Y < 0 || at.right() > W || at.bottom() > WorkBottom {
			t.Errorf("%s: the window %+v is not inside the work area", lang, at)
		}
		if aim := openButtonAim(at); aim != link {
			t.Errorf("%s: the cursor is at %v, the aim of Open at %v", lang, link, aim)
		}
	}
}

// Near an edge the window stays inside the work area.
func TestPickerBoxStaysInTheWorkArea(t *testing.T) {
	for _, click := range [][2]float64{{0, 0}, {W, 0}, {0, WorkBottom}, {W, WorkBottom}} {
		at := pickerBox(click)
		if at.X < 0 || at.Y < 0 || at.right() > W || at.bottom() > WorkBottom {
			t.Errorf("a click at %v: the window %+v is not inside the work area", click, at)
		}
	}
}
