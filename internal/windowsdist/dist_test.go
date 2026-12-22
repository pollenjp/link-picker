package windowsdist_test

import (
	"archive/zip"
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"

	"github.com/pollenjp/link-picker/internal/windowsdist"
)

func setupFakeRepo(t *testing.T, version string) (string, string) {
	t.Helper()
	root := t.TempDir()

	toml := fmt.Sprintf("[package]\nname = \"link-picker\"\nversion = %q\n\n[dependencies.foo]\nversion = \"9.9.9\"\n", version)
	if err := os.WriteFile(filepath.Join(root, "Cargo.toml"), []byte(toml), 0o644); err != nil {
		t.Fatalf("write Cargo.toml: %v", err)
	}
	for _, f := range windowsdist.DistFiles {
		if err := os.WriteFile(filepath.Join(root, f), []byte("content of "+f+"\n"), 0o644); err != nil {
			t.Fatalf("write %s: %v", f, err)
		}
	}

	exePath := filepath.Join(root, "target", "release", "link-picker.exe")
	if err := os.MkdirAll(filepath.Dir(exePath), 0o755); err != nil {
		t.Fatalf("mkdir exe dir: %v", err)
	}
	if err := os.WriteFile(exePath, []byte("fake-pe-bytes"), 0o755); err != nil {
		t.Fatalf("write fake exe: %v", err)
	}
	return root, exePath
}

func buildFakeExe(t *testing.T, dir, name, goSrc string) string {
	t.Helper()
	srcPath := filepath.Join(dir, name+"_fake.go")
	if err := os.WriteFile(srcPath, []byte(goSrc), 0o600); err != nil {
		t.Fatalf("write fake source: %v", err)
	}
	binName := name
	if runtime.GOOS == "windows" {
		binName += ".exe"
	}
	binPath := filepath.Join(dir, binName)
	cmd := exec.CommandContext(context.Background(), "go", "build", "-o", binPath, srcPath)
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("build fake %s: %v\n%s", name, err, out)
	}
	return binPath
}

func TestBuildSuccessAndZipContents(t *testing.T) {
	root, exePath := setupFakeRepo(t, "1.2.3")
	outDir := filepath.Join(t.TempDir(), "dist")
	summaryFile := filepath.Join(t.TempDir(), "step-summary.md")

	var stdout, stderr bytes.Buffer
	rc := windowsdist.Run(context.Background(), windowsdist.Options{
		Root:            root,
		ExePath:         exePath,
		OutDir:          outDir,
		StepSummaryPath: summaryFile,
		RunVersion: func(_ context.Context, gotExe string) (string, int, error) {
			if gotExe != exePath {
				t.Errorf("RunVersion exePath = %q, want %q", gotExe, exePath)
			}
			return "link-picker 1.2.3\r\n", 0, nil
		},
	}, &stdout, &stderr)
	if rc != 0 {
		t.Fatalf("Run rc = %d, stderr = %q", rc, stderr.String())
	}
	if stderr.Len() != 0 {
		t.Fatalf("unexpected stderr: %q", stderr.String())
	}

	zipPath := filepath.Join(outDir, "link-picker-windows-x64.zip")
	shaPath := zipPath + ".sha256"

	// Verify zip entries and file contents.
	zr, err := zip.OpenReader(zipPath)
	if err != nil {
		t.Fatalf("open zip: %v", err)
	}
	defer zr.Close()

	gotNames := make([]string, 0, len(zr.File))
	gotContents := make(map[string]string, len(zr.File))
	for _, f := range zr.File {
		gotNames = append(gotNames, f.Name)
		rc, err := f.Open()
		if err != nil {
			t.Fatalf("open entry %s: %v", f.Name, err)
		}
		b, err := io.ReadAll(rc)
		rc.Close()
		if err != nil {
			t.Fatalf("read entry %s: %v", f.Name, err)
		}
		gotContents[f.Name] = string(b)
	}
	slices.Sort(gotNames)

	wantNames := []string{
		"link-picker-windows-x64/LICENSE",
		"link-picker-windows-x64/README.ja.md",
		"link-picker-windows-x64/README.md",
		"link-picker-windows-x64/link-picker.exe",
	}
	if !slices.Equal(gotNames, wantNames) {
		t.Fatalf("zip entries = %v, want %v", gotNames, wantNames)
	}
	if gotContents["link-picker-windows-x64/link-picker.exe"] != "fake-pe-bytes" {
		t.Fatalf("unexpected exe bytes: %q", gotContents["link-picker-windows-x64/link-picker.exe"])
	}
	for _, f := range windowsdist.DistFiles {
		key := "link-picker-windows-x64/" + f
		if gotContents[key] != "content of "+f+"\n" {
			t.Fatalf("unexpected %s bytes: %q", key, gotContents[key])
		}
	}

	// Verify .sha256 file format (lowercase hex, two spaces, filename, LF-terminated, no CR).
	zipBytes, err := os.ReadFile(zipPath)
	if err != nil {
		t.Fatalf("read zip: %v", err)
	}
	sum := sha256.Sum256(zipBytes)
	wantHash := hex.EncodeToString(sum[:])

	shaBytes, err := os.ReadFile(shaPath)
	if err != nil {
		t.Fatalf("read sha256: %v", err)
	}
	wantShaLine := fmt.Sprintf("%s  link-picker-windows-x64.zip\n", wantHash)
	if string(shaBytes) != wantShaLine {
		t.Fatalf("sha256 file = %q, want %q", string(shaBytes), wantShaLine)
	}
	if bytes.Contains(shaBytes, []byte("\r")) {
		t.Fatalf("sha256 file must use LF line endings: %q", string(shaBytes))
	}

	// Verify stdout and GITHUB_STEP_SUMMARY.
	wantSummary := fmt.Sprintf(
		"link-picker-windows-x64.zip (1.2.3) SHA-256: %s\n\nEntries:\n\n"+
			"- `link-picker-windows-x64/LICENSE`\n"+
			"- `link-picker-windows-x64/README.ja.md`\n"+
			"- `link-picker-windows-x64/README.md`\n"+
			"- `link-picker-windows-x64/link-picker.exe`\n",
		wantHash,
	)
	if stdout.String() != wantSummary {
		t.Fatalf("stdout mismatch:\ngot:\n%q\nwant:\n%q", stdout.String(), wantSummary)
	}
	stepBytes, err := os.ReadFile(summaryFile)
	if err != nil {
		t.Fatalf("read step summary: %v", err)
	}
	if string(stepBytes) != wantSummary+"\n" {
		t.Fatalf("step summary mismatch:\ngot:\n%q\nwant:\n%q", string(stepBytes), wantSummary+"\n")
	}
}

func TestBuildVersionErrors(t *testing.T) {
	t.Run("version mismatch", func(t *testing.T) {
		root, exePath := setupFakeRepo(t, "1.2.3")
		outDir := filepath.Join(t.TempDir(), "dist")

		var stdout, stderr bytes.Buffer
		rc := windowsdist.Run(context.Background(), windowsdist.Options{
			Root:    root,
			ExePath: exePath,
			OutDir:  outDir,
			RunVersion: func(_ context.Context, _ string) (string, int, error) {
				return "link-picker 0.0.1\n", 0, nil
			},
		}, &stdout, &stderr)
		if rc != 1 {
			t.Fatalf("rc = %d, want 1", rc)
		}
		if stdout.Len() != 0 {
			t.Fatalf("unexpected stdout: %q", stdout.String())
		}
		if !strings.Contains(stderr.String(), "want \"link-picker 1.2.3\"") {
			t.Fatalf("unexpected stderr: %q", stderr.String())
		}
		if _, err := os.Stat(filepath.Join(outDir, "link-picker-windows-x64.zip")); !os.IsNotExist(err) {
			t.Fatalf("zip should not be created on version mismatch")
		}
	})

	t.Run("non-zero exit code", func(t *testing.T) {
		root, exePath := setupFakeRepo(t, "1.2.3")
		outDir := filepath.Join(t.TempDir(), "dist")

		var stdout, stderr bytes.Buffer
		rc := windowsdist.Run(context.Background(), windowsdist.Options{
			Root:    root,
			ExePath: exePath,
			OutDir:  outDir,
			RunVersion: func(_ context.Context, _ string) (string, int, error) {
				return "link-picker 1.2.3\n", 2, nil
			},
		}, &stdout, &stderr)
		if rc != 1 {
			t.Fatalf("rc = %d, want 1", rc)
		}
		if !strings.Contains(stderr.String(), "exit 2") {
			t.Fatalf("unexpected stderr: %q", stderr.String())
		}
	})

	t.Run("missing Cargo.toml version", func(t *testing.T) {
		root, exePath := setupFakeRepo(t, "")
		outDir := filepath.Join(t.TempDir(), "dist")

		var stdout, stderr bytes.Buffer
		rc := windowsdist.Run(context.Background(), windowsdist.Options{
			Root:    root,
			ExePath: exePath,
			OutDir:  outDir,
			RunVersion: func(_ context.Context, _ string) (string, int, error) {
				return "link-picker 1.2.3\n", 0, nil
			},
		}, &stdout, &stderr)
		if rc != 1 || !strings.Contains(stderr.String(), "no version in the [package] table") {
			t.Fatalf("rc=%d stderr=%q", rc, stderr.String())
		}
	})

	t.Run("missing dist file", func(t *testing.T) {
		root, exePath := setupFakeRepo(t, "1.2.3")
		if err := os.Remove(filepath.Join(root, "LICENSE")); err != nil {
			t.Fatalf("remove LICENSE: %v", err)
		}
		outDir := filepath.Join(t.TempDir(), "dist")

		var stdout, stderr bytes.Buffer
		rc := windowsdist.Run(context.Background(), windowsdist.Options{
			Root:    root,
			ExePath: exePath,
			OutDir:  outDir,
			RunVersion: func(_ context.Context, _ string) (string, int, error) {
				return "link-picker 1.2.3\n", 0, nil
			},
		}, &stdout, &stderr)
		if rc != 1 || !strings.Contains(stderr.String(), "LICENSE") {
			t.Fatalf("rc=%d stderr=%q", rc, stderr.String())
		}
	})
}

func TestBuildWithCompiledFakeExe(t *testing.T) {
	root, _ := setupFakeRepo(t, "2.3.4")
	binDir := t.TempDir()

	okExe := buildFakeExe(t, binDir, "link-picker-ok", `package main
import (
	"fmt"
	"os"
)
func main() {
	if len(os.Args) == 2 && os.Args[1] == "--version" {
		fmt.Println("link-picker 2.3.4")
		return
	}
	os.Exit(3)
}
`)

	outDir := filepath.Join(t.TempDir(), "dist")
	res, err := windowsdist.Build(context.Background(), windowsdist.Options{
		Root:    root,
		ExePath: okExe,
		OutDir:  outDir,
	})
	if err != nil {
		t.Fatalf("Build with compiled fake exe failed: %v", err)
	}
	if res.Version != "2.3.4" || len(res.Entries) != 4 {
		t.Fatalf("unexpected result: %+v", res)
	}

	badExe := buildFakeExe(t, binDir, "link-picker-bad", `package main
import (
	"fmt"
	"os"
)
func main() {
	fmt.Println("link-picker 0.0.0")
	os.Exit(0)
}
`)
	if _, err := windowsdist.Build(context.Background(), windowsdist.Options{
		Root:    root,
		ExePath: badExe,
		OutDir:  filepath.Join(t.TempDir(), "dist-bad"),
	}); err == nil {
		t.Fatal("expected error for mismatched version from compiled fake exe")
	}

	failExe := buildFakeExe(t, binDir, "link-picker-fail", `package main
import "os"
func main() {
	os.Exit(7)
}
`)
	if _, err := windowsdist.Build(context.Background(), windowsdist.Options{
		Root:    root,
		ExePath: failExe,
		OutDir:  filepath.Join(t.TempDir(), "dist-fail"),
	}); err == nil || !strings.Contains(err.Error(), "exit 7") {
		t.Fatalf("expected exit 7 error, got: %v", err)
	}
}
