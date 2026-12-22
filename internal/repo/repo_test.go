package repo_test

import (
	"errors"
	"os"
	"path/filepath"
	"testing"

	"github.com/pollenjp/link-picker/internal/repo"
)

func TestFindRoot(t *testing.T) {
	cwd, err := os.Getwd()
	if err != nil {
		t.Fatalf("getwd: %v", err)
	}
	root, err := repo.FindRoot(cwd)
	if err != nil {
		t.Fatalf("FindRoot(%q): %v", cwd, err)
	}
	if _, err := os.Stat(filepath.Join(root, "go.mod")); err != nil {
		t.Fatalf("expected go.mod in %q: %v", root, err)
	}
	if _, err := repo.FindRoot(t.TempDir()); err == nil {
		t.Fatal("expected error when go.mod is absent")
	}
}

func TestParseCargoVersion(t *testing.T) {
	tests := []struct {
		name    string
		content string
		want    string
		wantErr error
	}{
		{
			name: "reads package version and ignores dependencies",
			content: "[package]\nname = \"x\"\nversion = \"0.1.2\"\n\n" +
				"[dependencies.foo]\nversion = \"9.9.9\"\n",
			want: "0.1.2",
		},
		{
			name:    "handles CRLF and extra spaces",
			content: "[package]\r\nversion   =   \"1.2.3-rc.1\" # comment\r\n",
			want:    "1.2.3-rc.1",
		},
		{
			name:    "ignores version outside package table",
			content: "[dependencies]\nversion = \"1.0.0\"\n",
			wantErr: repo.ErrNoCargoVersion,
		},
		{
			name:    "empty version fails",
			content: "[package]\nname = \"x\"\nversion = \"\"\n",
			wantErr: repo.ErrNoCargoVersion,
		},
		{
			name:    "missing version fails",
			content: "[package]\nname = \"x\"\n",
			wantErr: repo.ErrNoCargoVersion,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got, err := repo.ParseCargoVersion(tt.content)
			if tt.wantErr != nil {
				if !errors.Is(err, tt.wantErr) {
					t.Fatalf("err = %v, want %v", err, tt.wantErr)
				}
				return
			}
			if err != nil {
				t.Fatalf("unexpected err: %v", err)
			}
			if got != tt.want {
				t.Fatalf("got %q, want %q", got, tt.want)
			}
		})
	}
}

func TestCargoVersionMissingFile(t *testing.T) {
	if _, err := repo.CargoVersion(filepath.Join(t.TempDir(), "Cargo.toml")); err == nil {
		t.Fatal("expected error for missing file")
	}
}
