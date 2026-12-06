//go:build cgo

package framecgo

import "testing"

// Given empty or populated slices, boundary pointers stay non-null and alias live elements.
func TestBoundaryPointers(t *testing.T) {
	for _, s := range [][]float64{nil, {}, {1, 2}} {
		p := pointer(s)
		if p == nil {
			t.Fatal("null boundary pointer")
		}
		*p = 3
		if len(s) != 0 && s[0] != 3 {
			t.Fatal("boundary pointer does not alias the first element")
		}
	}
}
