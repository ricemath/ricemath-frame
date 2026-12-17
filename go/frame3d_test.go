package frame

// Port of tests/frame3d.rs. No value is typed from a table: each reference is statics or a
// closed form of linear beam, bar and shaft theory, evaluated here (the same references as
// the Rust tests, so the Go results agree with Rust under the same tolerances).

import (
	"errors"
	"math"
	"testing"
)

const (
	t3E  = 210e6
	t3G  = 80e6
	t3A  = 0.01
	t3Iy = 2e-5
	t3Iz = 8e-5
	t3J  = 1e-5
)

var (
	t3Up  = [3]float64{0, 1, 0}
	t3Bar = [][3]float64{{0, 0, 0}, {3, 0, 0}}
)

func close3(t *testing.T, got, want []float64, tol float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("length %d, want %d", len(got), len(want))
	}
	scale := 0.0
	for _, w := range want {
		scale = math.Max(scale, math.Abs(w))
	}
	for i := range got {
		if math.Abs(got[i]-want[i]) > tol*scale {
			t.Errorf("entry %d: got %g, want %g", i, got[i], want[i])
		}
	}
}

func flat3(r [3][3]float64) []float64 {
	var out []float64
	for _, row := range r {
		out = append(out, row[:]...)
	}
	return out
}

func member3(start, end int) Member3[float64] {
	return Member3[float64]{Start: start, End: end, E: t3E, G: t3G, Area: t3A, Iy: t3Iy, Iz: t3Iz, J: t3J, Up: t3Up}
}

func fixed3(node int) Support3[float64] {
	return Support3[float64]{Node: node, Fixed: [6]bool{true, true, true, true, true, true}}
}

func run3(f *Frame3[float64]) (disp, react []float64, err error) {
	n := 6 * len(f.Nodes)
	work := make([]float64, WorkLen(n))
	disp, react = make([]float64, n), make([]float64, n)
	err = Solve3(f, work, disp, react)
	return disp, react, err
}

func wantKind(t *testing.T, err, kind error) {
	t.Helper()
	if !errors.Is(err, kind) {
		t.Errorf("error %v, want kind %v", err, kind)
	}
}

func TestLocalStiffness3MatchesClosedForms(t *testing.T) {
	l := 3.0
	k, err := LocalStiffness3(t3E, t3G, t3A, t3Iy, t3Iz, t3J, l)
	if err != nil {
		t.Fatal(err)
	}
	eiY, eiZ := t3E*t3Iy, t3E*t3Iz
	for _, c := range []struct {
		i, j int
		want float64
	}{
		{0, 6, -t3E * t3A / l},
		{3, 9, -t3G * t3J / l},
		{1, 1, 12 * eiZ / (l * l * l)},
		{1, 5, 6 * eiZ / (l * l)},
		{5, 11, 2 * eiZ / l},
		{2, 2, 12 * eiY / (l * l * l)},
		{2, 4, -6 * eiY / (l * l)},
		{4, 4, 4 * eiY / l},
	} {
		close3(t, []float64{k[c.i][c.j], k[c.j][c.i]}, []float64{c.want, c.want}, 1e-12)
	}
}

func TestRotation3AndGlobalStiffness3FollowLocalAxes(t *testing.T) {
	vertical, err := Rotation3(t3Bar[0], [3]float64{0, 0, 5}, [3]float64{1, 0, 0})
	if err != nil {
		t.Fatal(err)
	}
	close3(t, flat3(vertical), []float64{0, 0, 1, 1, 0, 0, 0, 1, 0}, 1e-12)
	start, end, up := [3]float64{1, 2, 3}, [3]float64{3, 5, 9}, [3]float64{3, -6, 2}
	skew := [3][3]float64{{2, 3, 6}, {3, -6, 2}, {6, 2, -3}}
	for i := range skew {
		for j := range skew[i] {
			skew[i][j] /= 7
		}
	}
	got, err := Rotation3(start, end, up)
	if err != nil {
		t.Fatal(err)
	}
	close3(t, flat3(got), flat3(skew), 1e-12)
	k, err := GlobalStiffness3(t3E, t3G, t3A, t3Iy, t3Iz, t3J, start, end, up)
	if err != nil {
		t.Fatal(err)
	}
	along := [3]float64{t3E * t3A / 7, 12 * t3E * t3Iz / 343, 12 * t3E * t3Iy / 343}
	for a, axis := range skew {
		for row := 0; row < 3; row++ {
			force := 0.0
			for c := 0; c < 3; c++ {
				force += k[6+row][6+c] * axis[c]
			}
			if math.Abs(force-along[a]*axis[row]) > 1e-12*along[0] {
				t.Errorf("axis %d row %d: force %g, want %g", a, row, force, along[a]*axis[row])
			}
		}
	}
}

func TestZeroLengthMemberAndParallelUpAreRefused3(t *testing.T) {
	p := [3]float64{1, 1, 1}
	_, err := LocalStiffness3(t3E, t3G, t3A, t3Iy, t3Iz, t3J, 0.0)
	wantKind(t, err, ErrInvalidInput)
	_, err = GlobalStiffness3(t3E, t3G, t3A, t3Iy, t3Iz, t3J, p, p, t3Up)
	wantKind(t, err, ErrInvalidInput)
	_, err = Rotation3(t3Bar[0], [3]float64{0, 2, 0}, t3Up)
	wantKind(t, err, ErrInvalidInput)
	f := &Frame3[float64]{Nodes: [][3]float64{p, p}, Members: []Member3[float64]{member3(0, 1)}, Supports: []Support3[float64]{fixed3(0)}}
	_, _, err = run3(f)
	wantKind(t, err, ErrInvalidInput)
}

func TestCantileverDisplacementsReactionsAndEndForces3(t *testing.T) {
	l, fx, fy, fz, mx := 3.0, 7.0, -11.0, 5.0, 2.0
	f := &Frame3[float64]{
		Nodes: t3Bar, Members: []Member3[float64]{member3(0, 1)}, Supports: []Support3[float64]{fixed3(0)},
		Loads: []NodalLoad3[float64]{{Node: 1, Load: [6]float64{fx, fy, fz, mx, 0, 0}}},
	}
	disp, react, err := run3(f)
	if err != nil {
		t.Fatal(err)
	}
	v, w := fy*l*l*l/(3*t3E*t3Iz), fz*l*l*l/(3*t3E*t3Iy)
	ry, rz := -fz*l*l/(2*t3E*t3Iy), fy*l*l/(2*t3E*t3Iz)
	close3(t, disp[6:], []float64{fx * l / (t3E * t3A), v, w, mx * l / (t3G * t3J), ry, rz}, 1e-9)
	base := []float64{-fx, -fy, -fz, -mx, fz * l, -fy * l}
	close3(t, react[:6], base, 1e-9)
	out := make([][12]float64, 1)
	if err = MemberEndForces3(f, disp, out); err != nil {
		t.Fatal(err)
	}
	close3(t, out[0][:6], base, 1e-9)
	close3(t, out[0][6:], []float64{fx, fy, fz, mx, 0, 0}, 1e-9)
}

func TestRightAngleBentCouplesBendingAndTorsion3(t *testing.T) {
	a, b, p := 2.0, 1.5, 10.0
	f := &Frame3[float64]{
		Nodes:    [][3]float64{{0, 0, 0}, {a, 0, 0}, {a, 0, b}},
		Members:  []Member3[float64]{member3(0, 1), member3(1, 2)},
		Supports: []Support3[float64]{fixed3(0)},
		Loads:    []NodalLoad3[float64]{{Node: 2, Load: [6]float64{0, -p, 0, 0, 0, 0}}},
	}
	disp, _, err := run3(f)
	if err != nil {
		t.Fatal(err)
	}
	want := -p * ((a*a*a+b*b*b)/(3*t3E*t3Iz) + a*b*b/(t3G*t3J))
	close3(t, disp[13:14], []float64{want}, 1e-9)
}

func TestSpringSupportSharesTheLoad3(t *testing.T) {
	k, p := 2000.0, -12.0
	f := &Frame3[float64]{
		Nodes: t3Bar, Members: []Member3[float64]{member3(0, 1)},
		Supports: []Support3[float64]{fixed3(0), {Node: 1, Spring: [6]float64{0, k, 0, 0, 0, 0}}},
		Loads:    []NodalLoad3[float64]{{Node: 1, Load: [6]float64{0, p, 0, 0, 0, 0}}},
	}
	disp, react, err := run3(f)
	if err != nil {
		t.Fatal(err)
	}
	u := p / (k + 3*t3E*t3Iz/27)
	close3(t, []float64{disp[7], react[7]}, []float64{u, -k * u}, 1e-9)
}

func TestReleasedEndGivesProppedCantileverUnderUniformLoad3(t *testing.T) {
	l, w := 3.0, 6.0
	hinged := member3(0, 1)
	hinged.Release[11] = true
	v, m := w*l/2, w*l*l/12
	f := &Frame3[float64]{
		Nodes: t3Bar, Members: []Member3[float64]{hinged},
		Supports:    []Support3[float64]{fixed3(0), fixed3(1)},
		MemberLoads: []MemberLoad3[float64]{{Member: 0, Fef: [12]float64{0, v, 0, 0, 0, m, 0, v, 0, 0, 0, -m}}},
	}
	disp, react, err := run3(f)
	if err != nil {
		t.Fatal(err)
	}
	want := make([]float64, 12)
	want[1], want[5], want[7] = 5*w*l/8, w*l*l/8, 3*w*l/8
	close3(t, react, want, 1e-9)
	out := make([][12]float64, 1)
	if err = MemberEndForces3(f, disp, out); err != nil {
		t.Fatal(err)
	}
	close3(t, out[0][:], want, 1e-9)
}

func TestUnsupportedAndReleasedMechanismsAreUnstable3(t *testing.T) {
	loads := []NodalLoad3[float64]{{Node: 1, Load: [6]float64{0, -1, 0, 0, 0, 0}}}
	_, _, err := run3(&Frame3[float64]{Nodes: t3Bar, Members: []Member3[float64]{member3(0, 1)}, Loads: loads})
	wantKind(t, err, ErrUnstable)
	hinged := member3(0, 1)
	hinged.Release[5] = true
	_, _, err = run3(&Frame3[float64]{Nodes: t3Bar, Members: []Member3[float64]{hinged}, Supports: []Support3[float64]{fixed3(0)}, Loads: loads})
	wantKind(t, err, ErrUnstable)
}

// parts3Run solves a cantilever along X, L = 3, in four equal parts, with one tip load.
func parts3Run(t *testing.T, load [6]float64, secondOrder bool) []float64 {
	t.Helper()
	f := &Frame3[float64]{
		Nodes:    [][3]float64{{0, 0, 0}, {0.75, 0, 0}, {1.5, 0, 0}, {2.25, 0, 0}, {3, 0, 0}},
		Members:  []Member3[float64]{member3(0, 1), member3(1, 2), member3(2, 3), member3(3, 4)},
		Supports: []Support3[float64]{fixed3(0)},
		Loads:    []NodalLoad3[float64]{{Node: 4, Load: load}},
	}
	if !secondOrder {
		disp, _, err := run3(f)
		if err != nil {
			t.Fatal(err)
		}
		return disp
	}
	work, axial := make([]float64, WorkLen(30)), make([]float64, 4)
	disp, react := make([]float64, 30), make([]float64, 30)
	if _, err := SolvePDelta3(f, 30, 1e-12, axial, work, disp, react); err != nil {
		t.Fatal(err)
	}
	return disp
}

func TestPDeltaCompressionAmplifiesAndTensionStiffens3(t *testing.T) {
	p, h := 0.3*math.Pi*math.Pi*t3E*t3Iy/36, 4.0
	squeezed := parts3Run(t, [6]float64{-p, h, h, 0, 0, 0}, true)
	for _, c := range []struct {
		dof int
		i   float64
	}{{25, t3Iz}, {26, t3Iy}} {
		k := math.Sqrt(p / (t3E * c.i))
		want := h * (math.Tan(3*k) - 3*k) / (p * k)
		close3(t, []float64{squeezed[c.dof]}, []float64{want}, 1e-4)
	}
	k := math.Sqrt(p / (t3E * t3Iz))
	want := h * (3*k - math.Tanh(3*k)) / (p * k)
	tension := parts3Run(t, [6]float64{p, h, 0, 0, 0, 0}, true)
	close3(t, []float64{tension[25]}, []float64{want}, 1e-4)
}

func TestPDeltaAF3MatchesItsFormulaAndTheBeamColumn(t *testing.T) {
	l := 3.0
	pCr := math.Pi * math.Pi * t3E * t3Iz / (4 * l * l)
	p, h := 0.3*pCr, 4.0
	first := h * l * l * l / (3 * t3E * t3Iz)
	got, err := AmplifyPDeltaAF3(first, p, pCr)
	if err != nil {
		t.Fatal(err)
	}
	close3(t, []float64{got}, []float64{first / (1 - p/pCr)}, 1e-12)
	k := math.Sqrt(p / (t3E * t3Iz))
	close3(t, []float64{got}, []float64{h * (math.Tan(k*l) - k*l) / (p * k)}, 0.02)
	for _, bad := range []float64{pCr, -1, math.NaN()} {
		_, err = AmplifyPDeltaAF3(first, bad, pCr)
		wantKind(t, err, ErrInvalidInput)
	}
}

func TestCombinationEqualsSolutionOfCombinedLoads3(t *testing.T) {
	dead, wind := [6]float64{0, -10, 0, 0, 0, 0}, [6]float64{0, 0, 4, 1, 0, 0}
	factors := []float64{1.5, -0.5}
	out := make([]float64, 30)
	cases := [][]float64{parts3Run(t, dead, false), parts3Run(t, wind, false)}
	if err := Combine3(cases, factors, out); err != nil {
		t.Fatal(err)
	}
	var both [6]float64
	for i := range both {
		both[i] = factors[0]*dead[i] + factors[1]*wind[i]
	}
	close3(t, out, parts3Run(t, both, false), 1e-9)
	wantKind(t, Combine3([][]float64{out, out[:1]}, factors, make([]float64, 30)), ErrInvalidInput)
	wantKind(t, Combine3([][]float64{dead[:]}, factors, make([]float64, 6)), ErrInvalidInput)
}

func TestFloat32Frame3dRuns(t *testing.T) {
	k, err := LocalStiffness3[float32](200, 80, 1, 1, 1, 1, 2)
	if err != nil || k[0][0] != 100 {
		t.Errorf("k00 %v err %v, want 100", k[0][0], err)
	}
}
