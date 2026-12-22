package releasenotes_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/pollenjp/link-picker/internal/releasenotes"
	"github.com/pollenjp/link-picker/internal/repo"
)

const sampleChangelog = `# Changelog

## Unreleased

- not yet released

## 0.1.0 — 2026-12-15

The first
release.

- **Bold.** A long item
  that wraps.
  - a nested item
- 日本語の項目 (記号 ` + "`<x>`" + ` と \ も)

` + "```text" + `
a
  b
` + "```" + `

## 0.0.9 — 2026-12-01

- an item of 0.0.9
`

const wantSampleChanges = `## Changes

The first release.

- **Bold.** A long item that wraps.
  - a nested item
- 日本語の項目 (記号 ` + "`<x>`" + ` と \ も)

` + "```text" + `
a
  b
` + "```" + `
`

func makeTestRepo(t *testing.T, version, changelog string) string {
	t.Helper()
	dir := t.TempDir()
	toml := "[package]\nname = \"x\"\nversion = \"" + version + "\"\n\n[dependencies.foo]\nversion = \"9.9.9\"\n"
	if err := os.WriteFile(filepath.Join(dir, "Cargo.toml"), []byte(toml), 0o644); err != nil {
		t.Fatalf("write Cargo.toml: %v", err)
	}
	if err := os.WriteFile(filepath.Join(dir, "CHANGELOG.md"), []byte(changelog), 0o644); err != nil {
		t.Fatalf("write CHANGELOG.md: %v", err)
	}
	return dir
}

func TestTags(t *testing.T) {
	dir := makeTestRepo(t, "0.1.0", sampleChangelog)

	for _, tc := range []struct {
		name string
		args []string
	}{
		{name: "v<version>", args: []string{"v0.1.0"}},
		{name: "v<version>-<pre-release>", args: []string{"v0.1.0-rc.1"}},
		{name: "no tag", args: nil},
	} {
		t.Run("pass/"+tc.name, func(t *testing.T) {
			var stdout, stderr bytes.Buffer
			rc := releasenotes.Run(dir, tc.args, &stdout, &stderr)
			if rc != 0 {
				t.Fatalf("rc = %d, want 0; stderr = %q", rc, stderr.String())
			}
			if stderr.Len() != 0 {
				t.Fatalf("unexpected stderr: %q", stderr.String())
			}
			if stdout.Len() == 0 {
				t.Fatal("expected non-empty stdout")
			}
		})
	}

	for _, tag := range []string{"v0.2.0", "0.1.0", "v0.1.0-", "v0.1.00", "v0.1", ""} {
		t.Run("fail/"+tag, func(t *testing.T) {
			var stdout, stderr bytes.Buffer
			rc := releasenotes.Run(dir, []string{tag}, &stdout, &stderr)
			if rc != 1 {
				t.Fatalf("rc = %d, want 1", rc)
			}
			if stdout.Len() != 0 {
				t.Fatalf("stdout = %q, want empty", stdout.String())
			}
			wantSub := "the tag " + tag + " "
			if !strings.Contains(stderr.String(), wantSub) {
				t.Fatalf("stderr = %q, want substring %q", stderr.String(), wantSub)
			}
		})
	}
}

func TestSectionFormattingAndContent(t *testing.T) {
	dir := makeTestRepo(t, "0.1.0", sampleChangelog)
	var stdout, stderr bytes.Buffer
	rc := releasenotes.Run(dir, []string{"v0.1.0"}, &stdout, &stderr)
	if rc != 0 {
		t.Fatalf("rc = %d, stderr = %q", rc, stderr.String())
	}
	out := stdout.String()

	changes, rest, ok := strings.Cut(out, "## Assets")
	if !ok {
		t.Fatalf("missing ## Assets heading:\n%s", out)
	}
	if changes != wantSampleChanges+"\n" {
		t.Fatalf("changes mismatch:\ngot:\n%q\nwant:\n%q", changes, wantSampleChanges+"\n")
	}
	if strings.Contains(out, "not yet released") || strings.Contains(out, "item of 0.0.9") {
		t.Fatalf("notes leaked another section:\n%s", out)
	}
	if !strings.Contains(out, "日本語の項目 (記号 `<x>` と \\ も)") {
		t.Fatalf("notes did not preserve non-ASCII / symbols:\n%s", out)
	}

	assets := strings.TrimPrefix(rest, "\n\n")
	assets = strings.TrimSuffix(assets, "\n")
	if !strings.HasPrefix(assets, "See the [README]") || strings.Contains(assets, "\n") || !strings.HasSuffix(assets, "`.sha256` file.") {
		t.Fatalf("assets paragraph is not a single unwrapped line:\n%q", assets)
	}
	if !strings.Contains(assets, `%LOCALAPPDATA%\Programs\link-picker`) {
		t.Fatalf("assets paragraph lost backslashes:\n%q", assets)
	}
}

func TestSectionAndCargoErrors(t *testing.T) {
	t.Run("missing version section", func(t *testing.T) {
		dir := makeTestRepo(t, "0.2.0", sampleChangelog)
		var stdout, stderr bytes.Buffer
		rc := releasenotes.Run(dir, []string{"v0.2.0"}, &stdout, &stderr)
		if rc != 1 || stdout.Len() != 0 || !strings.Contains(stderr.String(), `no section "## 0.2.0`) {
			t.Fatalf("rc=%d stdout=%q stderr=%q", rc, stdout.String(), stderr.String())
		}
	})

	t.Run("empty version section", func(t *testing.T) {
		dir := makeTestRepo(t, "0.1.0", "# Changelog\n\n## 0.1.0 — 2026-12-15\n\n\n## 0.0.9 — 2026-12-01\n\n- old\n")
		var stdout, stderr bytes.Buffer
		rc := releasenotes.Run(dir, nil, &stdout, &stderr)
		if rc != 1 || stdout.Len() != 0 {
			t.Fatalf("rc=%d stdout=%q stderr=%q", rc, stdout.String(), stderr.String())
		}
	})

	t.Run("Cargo.toml without version", func(t *testing.T) {
		dir := makeTestRepo(t, "", sampleChangelog)
		var stdout, stderr bytes.Buffer
		rc := releasenotes.Run(dir, nil, &stdout, &stderr)
		if rc != 1 || stdout.Len() != 0 || !strings.Contains(stderr.String(), "no version") {
			t.Fatalf("rc=%d stdout=%q stderr=%q", rc, stdout.String(), stderr.String())
		}
	})

	t.Run("unexpected extra arguments", func(t *testing.T) {
		dir := makeTestRepo(t, "0.1.0", sampleChangelog)
		var stdout, stderr bytes.Buffer
		rc := releasenotes.Run(dir, []string{"v0.1.0", "extra"}, &stdout, &stderr)
		if rc != 2 || stdout.Len() != 0 {
			t.Fatalf("rc=%d stdout=%q stderr=%q", rc, stdout.String(), stderr.String())
		}
	})
}

func TestUnwrapBlockStartersAndCRLF(t *testing.T) {
	input := strings.Join([]string{
		"### Heading",
		"Paragraph line 1",
		"  paragraph line 2",
		"",
		"1. First item",
		"   wrapped line",
		"2) Second item",
		"   wrapped line 2",
		"> Quote line 1",
		"  quote cont",
		"| col1 | col2 |",
		"| a | b |",
		"<details>",
		"body",
		"</details>",
		"```sh",
		"echo 1",
		"  echo 2",
		"```",
	}, "\r\n") + "\r\n"

	want := strings.Join([]string{
		"### Heading",
		"Paragraph line 1 paragraph line 2",
		"",
		"1. First item wrapped line",
		"2) Second item wrapped line 2",
		"> Quote line 1 quote cont",
		"| col1 | col2 |",
		"| a | b |",
		"<details> body",
		"</details>",
		"```sh",
		"echo 1",
		"  echo 2",
		"```",
	}, "\n") + "\n"

	if got := releasenotes.Unwrap(input); got != want {
		t.Fatalf("Unwrap mismatch:\ngot:\n%q\nwant:\n%q", got, want)
	}
}

func TestRunOnCurrentRepo(t *testing.T) {
	cwd, err := os.Getwd()
	if err != nil {
		t.Fatalf("getwd: %v", err)
	}
	root, err := repo.FindRoot(cwd)
	if err != nil {
		t.Fatalf("FindRoot: %v", err)
	}
	var stdout, stderr bytes.Buffer
	rc := releasenotes.Run(root, nil, &stdout, &stderr)
	if rc != 0 {
		t.Fatalf("Run on repo failed: rc=%d stderr=%q", rc, stderr.String())
	}
	out := stdout.String()
	if !strings.HasPrefix(out, "## Changes\n\n") || !strings.Contains(out, "\n## Assets\n\n") {
		t.Fatalf("unexpected repo release notes:\n%s", out)
	}
}
