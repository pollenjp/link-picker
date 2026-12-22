// Package windowsdist builds the Windows release zip archive and its SHA-256 checksum file.
package windowsdist

import (
	"archive/zip"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"slices"
	"strings"

	"github.com/pollenjp/link-picker/internal/repo"
)

// ArchiveName is the base name of the zip archive and the top-level directory inside it.
const ArchiveName = "link-picker-windows-x64"

// ExeEntryName is the executable filename placed inside the zip archive.
const ExeEntryName = "link-picker.exe"

// DistFiles lists the repository files packaged next to link-picker.exe.
// tests/installer.rs verifies that installer/windows/link-picker.wxs installs the same files.
var DistFiles = []string{"README.md", "README.ja.md", "LICENSE"}

// RunVersionFunc executes the binary with --version and returns its stdout, exit code, and any start error.
type RunVersionFunc func(ctx context.Context, exePath string) (stdout string, exitCode int, err error)

// Options configures a Windows zip distribution build.
type Options struct {
	Root            string
	ExePath         string
	OutDir          string
	StepSummaryPath string
	RunVersion      RunVersionFunc
}

// Result holds the metadata of a built Windows zip distribution.
type Result struct {
	Version    string
	ZipPath    string
	SHA256Path string
	SHA256     string
	Entries    []string
}

func defaultRunVersion(ctx context.Context, exePath string) (string, int, error) {
	//nolint:gosec // G204: exePath is the explicitly specified binary to verify with --version.
	cmd := exec.CommandContext(ctx, exePath, "--version")
	cmd.Stdin = nil
	out, err := cmd.Output()
	if err != nil {
		var exitErr *exec.ExitError
		if errors.As(err, &exitErr) {
			return string(out), exitErr.ExitCode(), nil
		}
		return "", 1, err
	}
	return string(out), 0, nil
}

func addFileToZip(zw *zip.Writer, srcPath, entryName string) error {
	info, err := os.Stat(srcPath)
	if err != nil {
		return fmt.Errorf("stat %s: %w", srcPath, err)
	}
	if info.IsDir() {
		return fmt.Errorf("%s is a directory, want a file", srcPath)
	}

	hdr, err := zip.FileInfoHeader(info)
	if err != nil {
		return fmt.Errorf("zip header for %s: %w", entryName, err)
	}
	hdr.Name = entryName
	hdr.Method = zip.Deflate

	w, err := zw.CreateHeader(hdr)
	if err != nil {
		return fmt.Errorf("create zip entry %s: %w", entryName, err)
	}
	f, err := os.Open(srcPath)
	if err != nil {
		return fmt.Errorf("open %s: %w", srcPath, err)
	}
	defer func() { _ = f.Close() }()

	if _, err := io.Copy(w, f); err != nil {
		return fmt.Errorf("write zip entry %s: %w", entryName, err)
	}
	return nil
}

func writeZip(zipPath string, entries []struct{ src, name string }) (retErr error) {
	f, err := os.Create(zipPath)
	if err != nil {
		return fmt.Errorf("create %s: %w", zipPath, err)
	}
	defer func() {
		if retErr != nil {
			_ = os.Remove(zipPath)
		}
	}()

	zw := zip.NewWriter(f)
	for _, e := range entries {
		if err := addFileToZip(zw, e.src, e.name); err != nil {
			_ = zw.Close()
			_ = f.Close()
			return err
		}
	}
	if err := zw.Close(); err != nil {
		_ = f.Close()
		return fmt.Errorf("finalize %s: %w", zipPath, err)
	}
	if err := f.Close(); err != nil {
		return fmt.Errorf("close %s: %w", zipPath, err)
	}
	return nil
}

func readZipEntries(zipPath string) ([]string, error) {
	zr, err := zip.OpenReader(zipPath)
	if err != nil {
		return nil, fmt.Errorf("open %s: %w", zipPath, err)
	}
	defer func() { _ = zr.Close() }()

	entries := make([]string, 0, len(zr.File))
	for _, f := range zr.File {
		entries = append(entries, f.Name)
	}
	slices.Sort(entries)
	return entries, nil
}

func sha256File(filePath string) (string, error) {
	f, err := os.Open(filePath)
	if err != nil {
		return "", fmt.Errorf("open %s: %w", filePath, err)
	}
	defer func() { _ = f.Close() }()

	h := sha256.New()
	if _, err := io.Copy(h, f); err != nil {
		return "", fmt.Errorf("hash %s: %w", filePath, err)
	}
	return hex.EncodeToString(h.Sum(nil)), nil
}

// Build verifies the executable version against Cargo.toml and creates the release zip and .sha256 file.
func Build(ctx context.Context, opts Options) (*Result, error) {
	if opts.ExePath == "" {
		return nil, errors.New("exe path is required")
	}
	if opts.OutDir == "" {
		return nil, errors.New("out directory is required")
	}

	tomlPath := filepath.Join(opts.Root, "Cargo.toml")
	version, err := repo.CargoVersion(tomlPath)
	if err != nil {
		if errors.Is(err, repo.ErrNoCargoVersion) {
			return nil, fmt.Errorf("no version in the [package] table of %s", tomlPath)
		}
		return nil, err
	}

	absExe, err := filepath.Abs(opts.ExePath)
	if err != nil {
		return nil, fmt.Errorf("resolve exe path %s: %w", opts.ExePath, err)
	}
	exeInfo, err := os.Stat(absExe)
	if err != nil {
		return nil, fmt.Errorf("stat exe %s: %w", absExe, err)
	}
	if exeInfo.IsDir() {
		return nil, fmt.Errorf("exe path %s is a directory", absExe)
	}

	runVersion := opts.RunVersion
	if runVersion == nil {
		runVersion = defaultRunVersion
	}
	rawOut, exitCode, err := runVersion(ctx, absExe)
	if err != nil {
		return nil, fmt.Errorf("%s --version: %w", ExeEntryName, err)
	}
	got := strings.TrimSpace(rawOut)
	wantVersion := "link-picker " + version
	if exitCode != 0 || got != wantVersion {
		return nil, fmt.Errorf(
			"%s --version: exit %d, %q (want %q, the version in Cargo.toml)",
			ExeEntryName, exitCode, got, wantVersion,
		)
	}

	sources := make([]struct{ src, name string }, 0, 1+len(DistFiles))
	sources = append(sources, struct{ src, name string }{
		src:  absExe,
		name: path.Join(ArchiveName, ExeEntryName),
	})
	wantEntries := make([]string, 0, 1+len(DistFiles))
	wantEntries = append(wantEntries, path.Join(ArchiveName, ExeEntryName))
	for _, f := range DistFiles {
		src := filepath.Join(opts.Root, f)
		info, statErr := os.Stat(src)
		if statErr != nil {
			return nil, fmt.Errorf("stat %s: %w", src, statErr)
		}
		if info.IsDir() {
			return nil, fmt.Errorf("%s is a directory, want a file", src)
		}
		entryName := path.Join(ArchiveName, f)
		sources = append(sources, struct{ src, name string }{src: src, name: entryName})
		wantEntries = append(wantEntries, entryName)
	}
	slices.Sort(wantEntries)

	if err := os.MkdirAll(opts.OutDir, 0o750); err != nil {
		return nil, fmt.Errorf("mkdir %s: %w", opts.OutDir, err)
	}
	absOut, err := filepath.Abs(opts.OutDir)
	if err != nil {
		return nil, fmt.Errorf("resolve out dir %s: %w", opts.OutDir, err)
	}

	zipPath := filepath.Join(absOut, ArchiveName+".zip")
	if err := writeZip(zipPath, sources); err != nil {
		return nil, err
	}

	haveEntries, err := readZipEntries(zipPath)
	if err != nil {
		return nil, err
	}
	if !slices.Equal(wantEntries, haveEntries) {
		return nil, fmt.Errorf("unexpected entries in %s.zip: %s", ArchiveName, strings.Join(haveEntries, ", "))
	}

	hash, err := sha256File(zipPath)
	if err != nil {
		return nil, err
	}
	shaPath := zipPath + ".sha256"
	shaLine := fmt.Sprintf("%s  %s.zip\n", hash, ArchiveName)
	if err := os.WriteFile(shaPath, []byte(shaLine), 0o644); err != nil {
		return nil, fmt.Errorf("write %s: %w", shaPath, err)
	}

	return &Result{
		Version:    version,
		ZipPath:    zipPath,
		SHA256Path: shaPath,
		SHA256:     hash,
		Entries:    haveEntries,
	}, nil
}

// FormatSummary formats the human-readable build summary printed to stdout and GITHUB_STEP_SUMMARY.
func FormatSummary(res *Result) string {
	lines := make([]string, 0, 4+len(res.Entries))
	lines = append(lines,
		fmt.Sprintf("%s.zip (%s) SHA-256: %s", ArchiveName, res.Version, res.SHA256),
		"",
		"Entries:",
		"",
	)
	for _, entry := range res.Entries {
		lines = append(lines, fmt.Sprintf("- `%s`", entry))
	}
	return strings.Join(lines, "\n") + "\n"
}

func appendStepSummary(summaryPath, text string) error {
	f, err := os.OpenFile(summaryPath, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o600)
	if err != nil {
		return fmt.Errorf("open GITHUB_STEP_SUMMARY %s: %w", summaryPath, err)
	}
	_, writeErr := io.WriteString(f, text+"\n")
	closeErr := f.Close()
	if writeErr != nil {
		return fmt.Errorf("write GITHUB_STEP_SUMMARY %s: %w", summaryPath, writeErr)
	}
	if closeErr != nil {
		return fmt.Errorf("close GITHUB_STEP_SUMMARY %s: %w", summaryPath, closeErr)
	}
	return nil
}

// Run executes the windows-dist CLI logic and returns the process exit code.
func Run(ctx context.Context, opts Options, stdout, stderr io.Writer) int {
	res, err := Build(ctx, opts)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "windows-dist: %v\n", err)
		return 1
	}
	summary := FormatSummary(res)
	_, _ = io.WriteString(stdout, summary)
	if opts.StepSummaryPath != "" {
		if err := appendStepSummary(opts.StepSummaryPath, summary); err != nil {
			_, _ = fmt.Fprintf(stderr, "windows-dist: %v\n", err)
			return 1
		}
	}
	return 0
}
