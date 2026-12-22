// Package repo provides helpers for locating the repository root and reading Cargo.toml metadata.
package repo

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

// ErrNoCargoVersion is returned when Cargo.toml has no non-empty version in its [package] table.
//
//nolint:staticcheck // ST1005: Cargo.toml is a literal filename.
var ErrNoCargoVersion = errors.New("Cargo.toml has no version in its [package] table")

// FindRoot walks up from start until it finds go.mod.
func FindRoot(start string) (string, error) {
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

// CargoVersion reads the version field from the [package] table of the given Cargo.toml file.
func CargoVersion(tomlPath string) (string, error) {
	raw, err := os.ReadFile(tomlPath)
	if err != nil {
		return "", fmt.Errorf("read %s: %w", tomlPath, err)
	}
	return ParseCargoVersion(string(raw))
}

// ParseCargoVersion extracts the [package] version from Cargo.toml contents.
func ParseCargoVersion(content string) (string, error) {
	normalized := strings.ReplaceAll(content, "\r\n", "\n")
	table := ""
	for _, line := range strings.Split(normalized, "\n") {
		if strings.HasPrefix(line, "[") {
			table = strings.TrimSpace(line)
			continue
		}
		if table != "[package]" {
			continue
		}
		rest, ok := strings.CutPrefix(line, "version")
		if !ok {
			continue
		}
		rest = strings.TrimLeft(rest, " \t")
		rest, ok = strings.CutPrefix(rest, "=")
		if !ok {
			continue
		}
		rest = strings.TrimLeft(rest, " \t")
		rest, ok = strings.CutPrefix(rest, "\"")
		if !ok {
			continue
		}
		version, _, ok := strings.Cut(rest, "\"")
		if !ok {
			continue
		}
		if version == "" {
			return "", ErrNoCargoVersion
		}
		return version, nil
	}
	return "", ErrNoCargoVersion
}
