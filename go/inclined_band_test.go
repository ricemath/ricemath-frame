package frame

// The port of tests/inclined_band.rs: closed forms and input errors.

import (
	"errors"
	"math"
	"testing"
)

func TestInclinedBand(t *testing.T) {
	t.Run("f64", func(t *testing.T) { testInclined[float64](t); testBand[float64](t) })
	t.Run("f32", func(t *testing.T) { testInclined[float32](t); testBand[float32](t) })
}

func near[T Float](t *testing.T, got, want T) {
	t.Helper()
	if abs(got-want) > 256*epsilon[T]()*max(1, abs(want)) {
		t.Fatalf("got %v, want %v", got, want)
	}
}

func unstableAt(t *testing.T, err error, dof int) {
	t.Helper()
	var got *UnstableError
	if !errors.As(err, &got) || got.Dof != dof {
		t.Fatalf("error %v, want unstable at %d", err, dof)
	}
}

// Given a roller on springs, the node moves along the surface: p c = d (kx c^2 + ky s^2).
func testInclined[T Float](t *testing.T) {
	t.Helper()
	c, s := T(0.6), T(0.8)
	kx, ky, p := T(10), T(20), T(7)
	k := []T{kx, 0, 0, 0, ky, 0, 0, 0, 5}
	f := []T{p, 0, 0}
	modelError(t, InclinedRestrain(k, f, 0, c, s), "")
	modelError(t, LdltSolve(k, f), "")
	modelError(t, InclinedRestore(f, 0, c, s), "")
	d := p * c / (kx*c*c + ky*s*s)
	near(t, f[0], d*c)
	near(t, f[1], d*s)

	rot, err := InclinedRotation(c, s)
	modelError(t, err, "")
	if rot != [3][3]T{{c, s, 0}, {-s, c, 0}, {0, 0, 1}} {
		t.Fatalf("rotation %v", rot)
	}
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, bad := range [][2]T{{1, 1}, {nan, 0}, {0, inf}} {
		_, err = InclinedRotation(bad[0], bad[1])
		modelError(t, err, "cos")
		modelError(t, InclinedRestrain(k, f, 0, bad[0], bad[1]), "cos")
		modelError(t, InclinedRestore(f, 0, bad[0], bad[1]), "cos")
	}
	modelError(t, InclinedRestrain(k[:8], f, 0, 1, 0), "k")
	for _, node := range []int{-1, 1, math.MaxInt} {
		modelError(t, InclinedRestrain(k, f, node, 1, 0), "node")
		modelError(t, InclinedRestore(f, node, 1, 0), "node")
	}
}

// Given [-1, 2, -1] x = 1, x_i = i (n+1-i) / 2; bad input is named.
func testBand[T Float](t *testing.T) {
	t.Helper()
	const n = 6
	band, b := make([]T, 2*n), make([]T, n)
	for i := range n {
		band[2*i], b[i] = 2, 1
		if i > 0 {
			band[2*i+1] = -1
		}
	}
	modelError(t, BandLdltSolve(band, 1, b), "")
	for i := 1; i <= n; i++ {
		near(t, b[i-1], T(i*(n+1-i))/2)
	}

	dense := []T{6, -2, 0.5, -2, 6, -2, 0.5, -2, 6}
	bw, err := HalfBandwidth(dense, 3)
	if err != nil || bw != 2 {
		t.Fatalf("half bandwidth %d, %v", bw, err)
	}
	out := make([]T, 9)
	rhs := []T{4.5, 2, 4.5} // dense times [1, 1, 1]
	modelError(t, BandFromDense(dense, 3, bw, out), "")
	modelError(t, BandLdltSolve(out, bw, rhs), "")
	for _, x := range rhs {
		near(t, x, 1)
	}
	modelError(t, BandLdltSolve([]T{}, 0, []T{}), "")

	unstableAt(t, BandLdltSolve([]T{1, 0, 1, 1}, 1, []T{1, 1}), 1)
	unstableAt(t, BandLdltSolve([]T{T(math.NaN())}, 0, []T{1}), 0)
	short := []T{1, 1, 1}
	modelError(t, BandLdltSolve(short, 1, []T{1, 1}), "band")
	modelError(t, BandLdltSolve(short, -1, []T{1}), "band")
	modelError(t, BandLdltSolve(short, math.MaxInt, []T{1}), "band")
	_, err = HalfBandwidth(short, 2)
	modelError(t, err, "a")
	_, err = HalfBandwidth(short, -1)
	modelError(t, err, "a")
	modelError(t, BandFromDense(short, 2, 1, out), "a")
	modelError(t, BandFromDense(dense, 2, 1, out[:3]), "band")
}
