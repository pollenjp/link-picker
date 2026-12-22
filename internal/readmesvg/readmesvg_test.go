package readmesvg_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/pollenjp/link-picker/internal/readmesvg"
)

func repoRoot(t *testing.T) string {
	t.Helper()
	cwd, err := os.Getwd()
	if err != nil {
		t.Fatalf("getwd: %v", err)
	}
	root, err := readmesvg.FindRepoRoot(cwd)
	if err != nil {
		t.Fatalf("find repo root: %v", err)
	}
	return root
}

func TestRenderedSVGsMatchCommittedBytes(t *testing.T) {
	root := repoRoot(t)
	for _, name := range readmesvg.Names {
		for _, lang := range readmesvg.Langs {
			t.Run(name+"."+lang, func(t *testing.T) {
				got, err := readmesvg.Render(name, lang)
				if err != nil {
					t.Fatalf("Render(%q, %q): %v", name, lang, err)
				}
				p := filepath.Join(root, "docs", "images", name+"."+lang+".svg")
				want, err := os.ReadFile(p)
				if err != nil {
					t.Fatalf("read %s: %v", p, err)
				}
				// Git on Windows (core.autocrlf=true) checks out text SVGs with CRLF.
				wantNormalized := bytes.ReplaceAll(want, []byte("\r\n"), []byte("\n"))
				if !bytes.Equal([]byte(got), wantNormalized) {
					gotLines := strings.Split(got, "\n")
					wantLines := strings.Split(string(wantNormalized), "\n")
					for i := 0; i < len(gotLines) || i < len(wantLines); i++ {
						var gl, wl string
						if i < len(gotLines) {
							gl = gotLines[i]
						}
						if i < len(wantLines) {
							wl = wantLines[i]
						}
						if gl != wl {
							t.Fatalf("first diff at line %d:\n got: %q\nwant: %q", i+1, gl, wl)
						}
					}
					t.Fatalf("byte mismatch (got %d bytes, want %d bytes)", len(got), len(wantNormalized))
				}
			})
		}
	}
}

func TestRunCheckPassesOnRepo(t *testing.T) {
	root := repoRoot(t)
	var stdout, stderr bytes.Buffer
	code := readmesvg.Run(root, true, &stdout, &stderr)
	if code != 0 {
		t.Fatalf("Run(check=true) = %d, stderr:\n%s", code, stderr.String())
	}
	if got, want := stdout.String(), "the README images match the generator\n"; got != want {
		t.Fatalf("stdout = %q, want %q", got, want)
	}
	if stderr.Len() != 0 {
		t.Fatalf("unexpected stderr: %q", stderr.String())
	}
}

func copyFile(t *testing.T, src, dst string) {
	t.Helper()
	data, err := os.ReadFile(src)
	if err != nil {
		t.Fatalf("read %s: %v", src, err)
	}
	if err := os.MkdirAll(filepath.Dir(dst), 0o755); err != nil {
		t.Fatalf("mkdir %s: %v", filepath.Dir(dst), err)
	}
	if err := os.WriteFile(dst, data, 0o644); err != nil {
		t.Fatalf("write %s: %v", dst, err)
	}
}

func setupTempRepo(t *testing.T) string {
	t.Helper()
	root := repoRoot(t)
	tmp := t.TempDir()

	// Copy checked Rust sources and READMEs.
	for _, sc := range readmesvg.Sources() {
		rel := filepath.FromSlash(sc.Rel)
		copyFile(t, filepath.Join(root, rel), filepath.Join(tmp, rel))
	}
	for _, readme := range []string{"README.md", "README.ja.md"} {
		copyFile(t, filepath.Join(root, readme), filepath.Join(tmp, readme))
	}
	return tmp
}

func TestRunGenerateAndCheckInTempRepo(t *testing.T) {
	tmp := setupTempRepo(t)

	// Generate writes all 4 SVGs.
	var stdout, stderr bytes.Buffer
	if code := readmesvg.Run(tmp, false, &stdout, &stderr); code != 0 {
		t.Fatalf("Run(check=false) = %d, stderr:\n%s", code, stderr.String())
	}
	if stderr.Len() != 0 {
		t.Fatalf("unexpected stderr: %q", stderr.String())
	}
	for _, wantLine := range []string{
		"wrote docs/images/readme-1-pick.en.svg",
		"wrote docs/images/readme-1-pick.ja.svg",
		"wrote docs/images/readme-2-settings.en.svg",
		"wrote docs/images/readme-2-settings.ja.svg",
	} {
		if !strings.Contains(stdout.String(), wantLine) {
			t.Fatalf("stdout missing %q:\n%s", wantLine, stdout.String())
		}
	}

	// Check passes against generated SVGs.
	stdout.Reset()
	stderr.Reset()
	if code := readmesvg.Run(tmp, true, &stdout, &stderr); code != 0 {
		t.Fatalf("Run(check=true) after generate = %d, stderr:\n%s", code, stderr.String())
	}
}

func TestRunCheckDetectsSVGDiff(t *testing.T) {
	tmp := setupTempRepo(t)
	var stdout, stderr bytes.Buffer
	if code := readmesvg.Run(tmp, false, &stdout, &stderr); code != 0 {
		t.Fatalf("generate failed: %d", code)
	}

	target := filepath.Join(tmp, "docs", "images", "readme-1-pick.en.svg")
	if err := os.WriteFile(target, []byte("<svg/>"), 0o644); err != nil {
		t.Fatalf("corrupt svg: %v", err)
	}

	stdout.Reset()
	stderr.Reset()
	if code := readmesvg.Run(tmp, true, &stdout, &stderr); code != 1 {
		t.Fatalf("Run(check=true) = %d, want 1", code)
	}
	if !strings.Contains(stderr.String(), "docs/images/readme-1-pick.en.svg: differs") {
		t.Fatalf("unexpected stderr:\n%s", stderr.String())
	}
}

func TestRunCheckDetectsMissingSVG(t *testing.T) {
	tmp := setupTempRepo(t)
	var stdout, stderr bytes.Buffer
	if code := readmesvg.Run(tmp, true, &stdout, &stderr); code != 1 {
		t.Fatalf("Run(check=true) = %d, want 1", code)
	}
	if !strings.Contains(stderr.String(), "docs/images/readme-1-pick.en.svg: differs") {
		t.Fatalf("unexpected stderr:\n%s", stderr.String())
	}
}

func TestRunCheckDetectsReadmeAltMismatch(t *testing.T) {
	tmp := setupTempRepo(t)
	var stdout, stderr bytes.Buffer
	if code := readmesvg.Run(tmp, false, &stdout, &stderr); code != 0 {
		t.Fatalf("generate failed: %d", code)
	}

	if err := os.WriteFile(filepath.Join(tmp, "README.md"), []byte("# empty\n"), 0o644); err != nil {
		t.Fatalf("overwrite README.md: %v", err)
	}

	stdout.Reset()
	stderr.Reset()
	if code := readmesvg.Run(tmp, true, &stdout, &stderr); code != 1 {
		t.Fatalf("Run(check=true) = %d, want 1", code)
	}
	if !strings.Contains(stderr.String(), "README.md: no image line") {
		t.Fatalf("unexpected stderr:\n%s", stderr.String())
	}
}

func TestRunCheckDetectsRustSourceDrift(t *testing.T) {
	tmp := setupTempRepo(t)
	var stdout, stderr bytes.Buffer
	if code := readmesvg.Run(tmp, false, &stdout, &stderr); code != 0 {
		t.Fatalf("generate failed: %d", code)
	}

	if err := os.WriteFile(filepath.Join(tmp, "src", "desktop.rs"), []byte("// empty\n"), 0o644); err != nil {
		t.Fatalf("overwrite src/desktop.rs: %v", err)
	}

	stdout.Reset()
	stderr.Reset()
	if code := readmesvg.Run(tmp, true, &stdout, &stderr); code != 1 {
		t.Fatalf("Run(check=true) = %d, want 1", code)
	}
	if !strings.Contains(stderr.String(), "src/desktop.rs: not found:") {
		t.Fatalf("unexpected stderr:\n%s", stderr.String())
	}
}

func TestRenderAndDescErrors(t *testing.T) {
	if _, err := readmesvg.Render("unknown", "en"); err == nil {
		t.Fatal("expected error for unknown scene")
	}
	if _, err := readmesvg.Render("readme-1-pick", "fr"); err == nil {
		t.Fatal("expected error for unknown lang")
	}
	if _, err := readmesvg.Desc("unknown", "en"); err == nil {
		t.Fatal("expected error for unknown scene in Desc")
	}
	if _, err := readmesvg.Desc("readme-1-pick", "fr"); err == nil {
		t.Fatal("expected error for unknown lang in Desc")
	}
	if _, err := readmesvg.Desc("readme-2-settings", "fr"); err == nil {
		t.Fatal("expected error for unknown lang in settings Desc")
	}
}

func TestFindRepoRoot(t *testing.T) {
	root := repoRoot(t)
	sub := filepath.Join(root, "docs", "images")
	got, err := readmesvg.FindRepoRoot(sub)
	if err != nil {
		t.Fatalf("FindRepoRoot(%q): %v", sub, err)
	}
	if got != root {
		t.Fatalf("FindRepoRoot(%q) = %q, want %q", sub, got, root)
	}
	if _, err := readmesvg.FindRepoRoot(t.TempDir()); err == nil {
		t.Fatal("expected error when go.mod is absent")
	}
}
