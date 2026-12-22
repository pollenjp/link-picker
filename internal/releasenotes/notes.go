// Package releasenotes generates GitHub Release notes from Cargo.toml and CHANGELOG.md.
package releasenotes

import (
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"

	"github.com/pollenjp/link-picker/internal/repo"
)

// AssetsSection is the asset description appended to GitHub Release notes.
const AssetsSection = `## Assets

See the [README](https://github.com/pollenjp/link-picker#readme) for installation.
` + "`link-picker-windows-x64.msi`" + ` is the per-user installer (no administrator rights; not signed): it installs link-picker
into ` + "`%LOCALAPPDATA%\\Programs\\link-picker`" + `, registers it as a browser and adds it to the Start menu, with the parts you
choose. ` + "`link-picker-windows-x64.zip`" + ` holds the same files (` + "`link-picker.exe`" + `, the READMEs and the license), for
` + "`link-picker.exe install`" + `. Each asset has a ` + "`.sha256`" + ` file.
`

// ValidateTag checks that tag matches v<version> or v<version>-<pre-release>.
func ValidateTag(version, tag string) error {
	if tag == "v"+version {
		return nil
	}
	prePrefix := "v" + version + "-"
	if strings.HasPrefix(tag, prePrefix) && len(tag) > len(prePrefix) {
		return nil
	}
	return fmt.Errorf(
		"the tag %s is neither v%s nor v%s-<pre-release> (%s is the version in Cargo.toml)",
		tag, version, version, version,
	)
}

// ExtractSection extracts the body of "## <version> ..." up to the next "## " heading,
// trimming leading and trailing blank lines.
func ExtractSection(changelog, version string) (string, error) {
	normalized := strings.ReplaceAll(changelog, "\r\n", "\n")
	rawLines := strings.Split(strings.TrimSuffix(normalized, "\n"), "\n")

	var collected []string
	found := false
	first := -1
	last := -1

	for _, line := range rawLines {
		if strings.HasPrefix(line, "## ") {
			if found {
				break
			}
			fields := strings.Fields(line)
			found = len(fields) >= 2 && fields[1] == version
			continue
		}
		if !found {
			continue
		}
		idx := len(collected)
		collected = append(collected, line)
		if strings.TrimLeft(line, " \t") != "" {
			if first == -1 {
				first = idx
			}
			last = idx
		}
	}

	if first == -1 {
		return "", fmt.Errorf("CHANGELOG.md has no section \"## %s — <date>\", or it is empty", version)
	}
	return strings.Join(collected[first:last+1], "\n"), nil
}

func isOrderedListStart(trimmed string) bool {
	i := 0
	for i < len(trimmed) && trimmed[i] >= '0' && trimmed[i] <= '9' {
		i++
	}
	if i == 0 || i+1 >= len(trimmed) {
		return false
	}
	return (trimmed[i] == '.' || trimmed[i] == ')') && trimmed[i+1] == ' '
}

func isBlockStart(trimmed string) bool {
	if trimmed == "" {
		return false
	}
	if strings.HasPrefix(trimmed, "- ") || strings.HasPrefix(trimmed, "* ") || strings.HasPrefix(trimmed, "+ ") {
		return true
	}
	if isOrderedListStart(trimmed) {
		return true
	}
	switch trimmed[0] {
	case '#', '>', '|', '<':
		return true
	default:
		return false
	}
}

// Unwrap joins wrapped paragraph and list continuation lines for GitHub Releases,
// preserving block starters and fenced code blocks verbatim.
func Unwrap(text string) string {
	normalized := strings.ReplaceAll(text, "\r\n", "\n")
	if normalized == "" {
		return ""
	}
	lines := strings.Split(strings.TrimSuffix(normalized, "\n"), "\n")

	var out []string
	buf := ""
	fence := false
	flush := func() {
		if buf != "" {
			out = append(out, buf)
			buf = ""
		}
	}

	for _, line := range lines {
		trimmed := strings.TrimLeft(line, " \t")
		if strings.HasPrefix(trimmed, "```") {
			flush()
			fence = !fence
			out = append(out, line)
			continue
		}
		if fence {
			out = append(out, line)
			continue
		}
		if trimmed == "" {
			flush()
			out = append(out, "")
			continue
		}
		if isBlockStart(trimmed) {
			flush()
			buf = line
			if strings.HasPrefix(trimmed, "#") {
				flush()
			}
			continue
		}
		if buf != "" {
			buf = buf + " " + trimmed
		} else {
			buf = line
		}
	}
	flush()

	return strings.Join(out, "\n") + "\n"
}

// Generate produces the release notes Markdown for the repository at root.
// When hasTag is true, tag is validated against the version in Cargo.toml.
func Generate(root, tag string, hasTag bool) (string, error) {
	version, err := repo.CargoVersion(filepath.Join(root, "Cargo.toml"))
	if err != nil {
		if errors.Is(err, repo.ErrNoCargoVersion) {
			return "", repo.ErrNoCargoVersion
		}
		return "", err
	}
	if hasTag {
		if err := ValidateTag(version, tag); err != nil {
			return "", err
		}
	}
	rawChangelog, err := os.ReadFile(filepath.Join(root, "CHANGELOG.md"))
	if err != nil {
		return "", fmt.Errorf("read CHANGELOG.md: %w", err)
	}
	section, err := ExtractSection(string(rawChangelog), version)
	if err != nil {
		return "", err
	}
	raw := fmt.Sprintf("## Changes\n\n%s\n\n%s", section, AssetsSection)
	return Unwrap(raw), nil
}

// Run executes the release-notes CLI logic against root and returns the process exit code.
func Run(root string, args []string, stdout, stderr io.Writer) int {
	if len(args) > 1 {
		_, _ = fmt.Fprintf(stderr, "release-notes: unexpected arguments: %v\n", args[1:])
		return 2
	}
	tag := ""
	hasTag := len(args) == 1
	if hasTag {
		tag = args[0]
	}
	notes, err := Generate(root, tag, hasTag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "release-notes: %v\n", err)
		return 1
	}
	_, _ = io.WriteString(stdout, notes)
	return 0
}
