// Command release-notes generates GitHub Release notes from Cargo.toml and CHANGELOG.md.
package main

import (
	"flag"
	"fmt"
	"os"

	"github.com/pollenjp/link-picker/internal/releasenotes"
	"github.com/pollenjp/link-picker/internal/repo"
)

func main() {
	flag.Usage = func() {
		_, _ = fmt.Fprintf(flag.CommandLine.Output(), "usage: release-notes [<tag>]\n")
	}
	flag.Parse()

	cwd, err := os.Getwd()
	if err != nil {
		_, _ = fmt.Fprintf(os.Stderr, "release-notes: %v\n", err)
		os.Exit(1)
	}
	root, err := repo.FindRoot(cwd)
	if err != nil {
		_, _ = fmt.Fprintf(os.Stderr, "release-notes: %v\n", err)
		os.Exit(1)
	}

	os.Exit(releasenotes.Run(root, flag.Args(), os.Stdout, os.Stderr))
}
