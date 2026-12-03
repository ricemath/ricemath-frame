package frame

import (
	"errors"
	"math"
	"testing"
)

func TestLdltSolve(t *testing.T) {
	t.Run("f64", func(t *testing.T) { testLdltSolve[float64](t) })
	t.Run("f32", func(t *testing.T) { testLdltSolve[float32](t) })
}

func testLdltSolve[T Float](t *testing.T) {
	t.Helper()
	// Given SPD A and b=A*[1,-2,3], solving recovers that vector.
	a := []T{4, 2, 0, 2, 5, 1, 0, 1, 3}
	b := []T{0, -5, 7}
	if err := LdltSolve(a, b); err != nil {
		t.Fatal(err)
	}
	for i, want := range []T{1, -2, 3} {
		if abs(b[i]-want) > 64*epsilon[T]() {
			t.Fatalf("solution %v", b)
		}
	}
	// Given garbage above the diagonal and trailing storage, only lower A is read.
	a = []T{2, T(math.NaN()), 1, 2, 123}
	b = []T{3, 3}
	if err := LdltSolve(a, b); err != nil {
		t.Fatal(err)
	}
	if abs(b[0]-1) > 8*epsilon[T]() || abs(b[1]-1) > 8*epsilon[T]() || a[4] != 123 {
		t.Fatalf("a=%v b=%v", a, b)
	}
	for _, tc := range []struct {
		name string
		a, b []T
		dof  int
	}{
		{"singular", []T{1, 1, 1, 1}, []T{1, 1}, 1},
		{"negative", []T{-1}, []T{1}, 0},
		{"nan", []T{T(math.NaN())}, []T{1}, 0},
		{"zero", []T{0}, []T{1}, 0},
		{"infinite", []T{T(math.Inf(1))}, []T{1}, 0},
		{"pivot threshold", []T{1, 0, 1, 1 + 512*epsilon[T]()}, []T{1, 1}, 1},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var got *UnstableError
			if err := LdltSolve(tc.a, tc.b); !errors.As(err, &got) || got.Dof != tc.dof {
				t.Fatalf("error %v, want dof %d", err, tc.dof)
			}
		})
	}
	if err := LdltSolve([]T{}, []T{}); err != nil {
		t.Fatal(err)
	}
	var got *InvalidInputError
	if err := LdltSolve([]T{1, 1, 1}, []T{1, 1}); !errors.As(err, &got) || got.Name != "a" || got.Reason != "must hold at least n * n values" {
		t.Fatalf("error %v", err)
	}
}
