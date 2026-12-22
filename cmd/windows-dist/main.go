// Command windows-dist packages the Windows release zip archive and its SHA-256 checksum file.
package main

import (
	"context"
	"flag"
	"fmt"
	"os"

	"github.com/pollenjp/link-picker/internal/repo"
	"github.com/pollenjp/link-picker/internal/windowsdist"
)

func main() {
	exePath := flag.String("exe", "", "path to link-picker.exe (required)")
	outDir := flag.String("out", "", "output directory for the zip and .sha256 files (required)")
	flag.Parse()
	if flag.NArg() > 0 {
		_, _ = fmt.Fprintf(os.Stderr, "windows-dist: unexpected arguments: %v\n", flag.Args())
		os.Exit(2)
	}
	if *exePath == "" || *outDir == "" {
		_, _ = fmt.Fprintln(os.Stderr, "usage: windows-dist --exe <path-to-exe> --out <dir>")
		os.Exit(2)
	}

	cwd, err := os.Getwd()
	if err != nil {
		_, _ = fmt.Fprintf(os.Stderr, "windows-dist: %v\n", err)
		os.Exit(1)
	}
	root, err := repo.FindRoot(cwd)
	if err != nil {
		_, _ = fmt.Fprintf(os.Stderr, "windows-dist: %v\n", err)
		os.Exit(1)
	}

	opts := windowsdist.Options{
		Root:            root,
		ExePath:         *exePath,
		OutDir:          *outDir,
		StepSummaryPath: os.Getenv("GITHUB_STEP_SUMMARY"),
	}
	os.Exit(windowsdist.Run(context.Background(), opts, os.Stdout, os.Stderr))
}
