//go:build cgo && ricemath_capi

package framecgo

import "testing"

// Given empty or populated slices, boundary pointers stay non-null and alias live elements.
func TestBoundaryPointers(t *testing.T) {
	t.Run("float32", testBoundaryPointers[float32])
	t.Run("float64", testBoundaryPointers[float64])
}

func testBoundaryPointers[T ~float32 | ~float64](t *testing.T) {
	t.Helper()
	for _, s := range [][]T{nil, {}, {1, 2}} {
		p := scalars[T, T](s)
		if p == nil {
			t.Fatal("null boundary pointer")
		}
		*p = 3
		if len(s) != 0 && s[0] != 3 {
			t.Fatal("boundary pointer does not alias the first element")
		}
	}
	for _, s := range [][][6]T{nil, {}, {{1, 2, 3, 4, 5, 6}}} {
		p := modelScalars[[6]T, T](s)
		if p == nil {
			t.Fatal("null member-force pointer")
		}
		*p = 7
		if len(s) != 0 && s[0] != [6]T{7, 2, 3, 4, 5, 6} {
			t.Fatal("member-force pointer does not alias only the first scalar")
		}
	}
}
