package frame

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the root file.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			data, err := os.ReadFile(filepath.Clean(name))
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(root, data) {
				t.Errorf("%s differs from the root file", name)
			}
		})
	}
}
