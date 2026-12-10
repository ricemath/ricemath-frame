package frame

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the folder above go/: the first folder upward that holds go.mod, then its parent.
func repoRoot() (string, error) {
	dir, err := os.Getwd()
	if err != nil {
		return "", err
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir), nil
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return "", fs.ErrNotExist
		}
		dir = parent
	}
}

// repoMissing fails the test when RICEMATH_REPO_TESTS is 1, else it skips the test.
func repoMissing(t *testing.T, rel string, err error) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: %v", rel, err)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads the file rel (a path from the repository root).
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	root, err := repoRoot()
	if err != nil {
		repoMissing(t, rel, err)
	}
	data, err := os.ReadFile(filepath.Clean(filepath.Join(root, filepath.FromSlash(rel))))
	if err != nil {
		if errors.Is(err, fs.ErrNotExist) {
			repoMissing(t, rel, err)
		}
		t.Fatal(err)
	}
	return data
}

// repoDir opens the folder rel (a path from the repository root).
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	root, err := repoRoot()
	if err != nil {
		repoMissing(t, rel, err)
	}
	path := filepath.Join(root, filepath.FromSlash(rel))
	info, err := os.Stat(path)
	if err != nil || !info.IsDir() {
		if err == nil {
			err = fs.ErrNotExist
		}
		repoMissing(t, rel, err)
	}
	return os.DirFS(path)
}

// repoCopy copies the repository file rel into a temporary folder and returns the new path.
func repoCopy(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), filepath.Base(rel))
	if err := os.WriteFile(path, repoFile(t, rel), 0o600); err != nil {
		t.Fatal(err)
	}
	return path
}
