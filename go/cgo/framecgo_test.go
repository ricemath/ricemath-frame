//go:build cgo

package framecgo

import "testing"

func TestInvalidInput(t *testing.T) {
	if _, err := LocalStiffness(-1, 1, 1, 1); err == nil {
		t.Fatal("invalid E accepted")
	}
}
