// Command make-readme-svgs generates and verifies the animated SVGs in docs/images/.
package main

import (
	"flag"
	"fmt"
	"os"

	"github.com/pollenjp/link-picker/internal/readmesvg"
)

func main() {
	check := flag.Bool("check", false, "compare the SVGs and the READMEs with the generator instead")
	flag.Parse()
	if flag.NArg() > 0 {
		_, _ = fmt.Fprintf(os.Stderr, "unexpected arguments: %v\n", flag.Args())
		os.Exit(2)
	}

	cwd, err := os.Getwd()
	if err != nil {
		_, _ = fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	root, err := readmesvg.FindRepoRoot(cwd)
	if err != nil {
		_, _ = fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}

	os.Exit(readmesvg.Run(root, *check, os.Stdout, os.Stderr))
}
