package readmesvg

import (
	"errors"
	"fmt"
	"io"
	"os"
	"path"
	"path/filepath"
	"strings"
)

// Render renders the SVG for the given scene name and language.
func Render(name, lang string) (string, error) {
	if _, ok := PickerTexts[lang]; !ok {
		return "", fmt.Errorf("unknown language: %q", lang)
	}
	switch name {
	case "readme-1-pick":
		return PickScene(lang), nil
	case "readme-2-settings":
		return SettingsScene(lang), nil
	default:
		return "", fmt.Errorf("unknown scene: %q", name)
	}
}

// Desc returns the SVG <desc> (used as the README alt text) for the scene and language.
func Desc(name, lang string) (string, error) {
	switch name {
	case "readme-1-pick":
		t, ok := pickSceneTexts[lang]
		if !ok {
			return "", fmt.Errorf("unknown language: %q", lang)
		}
		return t.Desc, nil
	case "readme-2-settings":
		t, ok := settingsSceneTexts[lang]
		if !ok {
			return "", fmt.Errorf("unknown language: %q", lang)
		}
		return t.Desc, nil
	default:
		return "", fmt.Errorf("unknown scene: %q", name)
	}
}

// ReadmeImage returns the Markdown image line expected in the README.
func ReadmeImage(name, lang string) (string, error) {
	desc, err := Desc(name, lang)
	if err != nil {
		return "", err
	}
	return fmt.Sprintf("![%s](docs/images/%s.%s.svg)", desc, name, lang), nil
}

// FindRepoRoot walks up from start until it finds go.mod.
func FindRepoRoot(start string) (string, error) {
	dir, err := filepath.Abs(start)
	if err != nil {
		return "", err
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return dir, nil
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return "", errors.New("could not find repository root (go.mod not found)")
		}
		dir = parent
	}
}

func normalizeNewlines(s string) string {
	return strings.ReplaceAll(s, "\r\n", "\n")
}

// CheckSources verifies that every copied Rust UI text still exists in the Rust sources under root.
func CheckSources(root string) ([]string, error) {
	var problems []string
	for _, sc := range Sources() {
		raw, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(sc.Rel)))
		if err != nil {
			return nil, fmt.Errorf("read %s: %w", sc.Rel, err)
		}
		body := normalizeNewlines(string(raw))
		for _, needle := range sc.Needles {
			if !strings.Contains(body, needle) {
				problems = append(problems, fmt.Sprintf("%s: not found: %s", sc.Rel, needle))
			}
		}
	}
	return problems, nil
}

// Run writes or checks all README SVGs under root and returns a process exit code.
func Run(root string, check bool, stdout, stderr io.Writer) int {
	for _, name := range Names {
		for _, lang := range Langs {
			desc, err := Desc(name, lang)
			if err != nil {
				_, _ = fmt.Fprintln(stderr, err)
				return 1
			}
			if strings.ContainsAny(desc, "[]\n") {
				_, _ = fmt.Fprintf(stderr, "%s.%s: the alt text must not contain [, ] or a line break\n", name, lang)
				return 1
			}
		}
	}

	if !check {
		imgDir := filepath.Join(root, "docs", "images")
		if err := os.MkdirAll(imgDir, 0o750); err != nil {
			_, _ = fmt.Fprintf(stderr, "mkdir %s: %v\n", imgDir, err)
			return 1
		}
		for _, name := range Names {
			for _, lang := range Langs {
				svg, err := Render(name, lang)
				if err != nil {
					_, _ = fmt.Fprintln(stderr, err)
					return 1
				}
				rel := path.Join("docs", "images", fmt.Sprintf("%s.%s.svg", name, lang))
				dst := filepath.Join(root, filepath.FromSlash(rel))
				if err := os.WriteFile(dst, []byte(svg), 0o644); err != nil {
					_, _ = fmt.Fprintf(stderr, "write %s: %v\n", rel, err)
					return 1
				}
				_, _ = fmt.Fprintf(stdout, "wrote %s\n", rel)
			}
		}
		return 0
	}

	problems, err := CheckSources(root)
	if err != nil {
		_, _ = fmt.Fprintln(stderr, err)
		return 1
	}

	for _, name := range Names {
		for _, lang := range Langs {
			svg, err := Render(name, lang)
			if err != nil {
				_, _ = fmt.Fprintln(stderr, err)
				return 1
			}
			rel := path.Join("docs", "images", fmt.Sprintf("%s.%s.svg", name, lang))
			svgFile := filepath.Join(root, filepath.FromSlash(rel))
			existing, err := os.ReadFile(svgFile)
			if err != nil || normalizeNewlines(string(existing)) != svg {
				problems = append(problems, fmt.Sprintf("%s: differs from the generator's output (run: go tool make-readme-svgs)", rel))
			}

			readmeRel := readmeFiles[lang]
			readmeRaw, err := os.ReadFile(filepath.Join(root, readmeRel))
			if err != nil {
				_, _ = fmt.Fprintf(stderr, "read %s: %v\n", readmeRel, err)
				return 1
			}
			imgLine, err := ReadmeImage(name, lang)
			if err != nil {
				_, _ = fmt.Fprintln(stderr, err)
				return 1
			}
			if !strings.Contains(normalizeNewlines(string(readmeRaw)), imgLine) {
				problems = append(problems, fmt.Sprintf(
					"%s: no image line whose alt is the SVG's <desc>:\n  %s", readmeRel, imgLine))
			}
		}
	}

	for _, p := range problems {
		_, _ = fmt.Fprintln(stderr, p)
	}
	if len(problems) > 0 {
		return 1
	}
	_, _ = fmt.Fprintln(stdout, "the README images match the generator")
	return 0
}
