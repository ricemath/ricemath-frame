package frame

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func frameModel[T Float](d data[T]) Frame[T] {
	f := Frame[T]{Nodes: d.nodes}
	for _, m := range d.members {
		f.Members = append(f.Members, Member[T]{m.start, m.end, m.e, m.area, m.inertia, Release(m.release)})
	}
	for _, s := range d.supports {
		f.Supports = append(f.Supports, Support[T]{s.node, s.fix, s.spring})
	}
	for _, l := range d.loads {
		f.Loads = append(f.Loads, NodalLoad[T]{l.node, l.force})
	}
	for _, l := range d.memberLoads {
		f.MemberLoads = append(f.MemberLoads, MemberLoad[T]{l.member, l.fef})
	}
	return f
}

func frameBuffers[T Float](f *Frame[T]) (w, u, r []T) {
	n := f.Dofs()
	return make([]T, WorkLen(n)), make([]T, n), make([]T, n)
}

func frameReplay[T Float](t *testing.T) {
	t.Helper()
	for _, mode := range []string{"linear", "axial", "prescribed", "iterate"} {
		t.Run(mode, func(t *testing.T) {
			rep := replay(t, "frame_solve", func(a []T) (T, error) {
				d := frame(a)
				f := frameModel(d)
				w, u, r := frameBuffers(&f)
				var err error
				switch mode {
				case "linear":
					err = FrameSolve(&f, w, u, r)
				case "axial":
					err = FrameSolveWithAxial(&f, make([]T, len(f.Members)), w, u, r)
				case "prescribed":
					err = FrameSolvePrescribed(&f, make([]T, f.Dofs()), w, u, r)
				case "iterate":
					_, err = FrameSolvePDelta(&f, 1, T(1), make([]T, len(f.Members)), w, u, r)
				}
				return pick(d, u, r), err
			})
			if rep.counts() != [3]int{156, 6, 150} {
				t.Fatal(rep)
			}
			t.Logf("%s %s: %+v", fileOf[T](), mode, rep)
		})
	}
	rep := replay(t, "member_end_forces", func(a []T) (T, error) {
		d := frame(a)
		f := frameModel(d)
		w, u, r := frameBuffers(&f)
		if err := FrameSolve(&f, w, u, r); err != nil {
			return 0, err
		}
		q := make([][6]T, len(f.Members))
		err := MemberEndForces(&f, u, q)
		return q[d.index/6][d.index%6], err
	})
	if rep.counts() != [3]int{114, 6, 108} {
		t.Fatal(rep)
	}
	t.Logf("%s MemberEndForces: %+v", fileOf[T](), rep)
}
func TestFrameSolveReplays(t *testing.T) { frameReplay[float64](t); frameReplay[float32](t) }

func testMember(start, end int, release Release) Member[float64] {
	return Member[float64]{start, end, 128, 2, 0.5, release}
}

func testSupport(node int, fix [3]bool) Support[float64] {
	return Support[float64]{Node: node, Fix: fix}
}

func frameRun(t *testing.T, f *Frame[float64]) ([]float64, []float64, [][6]float64) {
	t.Helper()
	w, u, r := frameBuffers(f)
	if err := FrameSolve(f, w, u, r); err != nil {
		t.Fatal(err)
	}
	q := make([][6]float64, len(f.Members))
	if err := MemberEndForces(f, u, q); err != nil {
		t.Fatal(err)
	}
	return u, r, q
}

func frameClose(t *testing.T, a, b, tol float64) {
	t.Helper()
	if math.Abs(a-b) > tol*math.Max(1, math.Abs(b)) {
		t.Fatalf("%g versus %g", a, b)
	}
}

func cantileverFrame() Frame[float64] {
	return Frame[float64]{Nodes: [][2]float64{{0, 0}, {4, 0}}, Members: []Member[float64]{testMember(0, 1, ReleaseNeither)}, Supports: []Support[float64]{testSupport(0, [3]bool{true, true, true})}, Loads: []NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -3, 0}}}}
}

// Given a cantilever, when solved, then displacement and base moment match closed forms.
func TestFrameSolveCantilever(t *testing.T) {
	f := cantileverFrame()
	u, r, _ := frameRun(t, &f)
	frameClose(t, u[4], -3*64/(3*128*0.5), 8*epsilon[float64]())
	frameClose(t, r[2], 12, 8*epsilon[float64]())
}

// Given a loaded portal, when solved, then global and local equilibrium and the release hold.
func TestFrameSolvePortalEquilibriumAndRelease(t *testing.T) {
	f := Frame[float64]{Nodes: [][2]float64{{0, 0}, {0, 3}, {4, 3}, {4, 0}}, Members: []Member[float64]{testMember(0, 1, ReleaseNeither), testMember(1, 2, ReleaseEnd), testMember(3, 2, ReleaseNeither)}, Supports: []Support[float64]{testSupport(0, [3]bool{true, true, true}), testSupport(3, [3]bool{true, true, true})}, Loads: []NodalLoad[float64]{{Node: 1, Force: [3]float64{5, -2, 1}}}, MemberLoads: []MemberLoad[float64]{{Member: 1, Fef: [6]float64{0, 6, 4, 0, 6, -4}}}}
	_, r, q := frameRun(t, &f)
	total := [3]float64{5, -14, -38}
	for i, p := range f.Nodes {
		v := r[3*i : 3*i+3]
		total[0] += v[0]
		total[1] += v[1]
		total[2] += v[2] + p[0]*v[1] - p[1]*v[0]
	}
	for _, v := range total {
		frameClose(t, v, 0, 1e-9)
	}
	for i, m := range f.Members {
		v := q[i]
		a, b := f.Nodes[m.Start], f.Nodes[m.End]
		l := math.Hypot(b[0]-a[0], b[1]-a[1])
		shear, moment := 0., 0.
		if i == 1 {
			shear, moment = 12, 24
		}
		frameClose(t, v[0]+v[3], 0, 1e-9)
		frameClose(t, v[1]+v[4], shear, 1e-9)
		frameClose(t, v[2]+v[5]+l*v[4], moment, 1e-9)
	}
	if math.Float64bits(q[1][5]) != 0 {
		t.Fatal(q)
	}
}

// Given a mechanism and bad slices, when called, then errors identify the global pivot or first argument.
func TestFrameSolveMechanismAndSliceErrors(t *testing.T) {
	f := cantileverFrame()
	f.Members[0].Release = ReleaseBoth
	f.Supports = []Support[float64]{testSupport(0, [3]bool{true, true, false}), testSupport(1, [3]bool{true, true, false})}
	f.Loads = nil
	w, u, r := frameBuffers(&f)
	var unstable *UnstableError
	if err := FrameSolve(&f, w, u, r); !errors.As(err, &unstable) || unstable.Dof != 2 {
		t.Fatal(err)
	}
	cases := []struct {
		err  error
		name string
	}{{FrameSolve(&f, nil, nil, nil), "work"}, {FrameSolve(&f, w, nil, nil), "disp"}, {FrameSolve(&f, w, u, nil), "react"}, {MemberEndForces(&f, nil, nil), "disp"}, {MemberEndForces(&f, u, nil), "out"}}
	for _, c := range cases {
		var bad *InvalidInputError
		if !errors.As(c.err, &bad) || bad.Name != c.name {
			t.Fatalf("%s: %v", c.name, c.err)
		}
	}
}

func vectorNumbers(s string) []float64 {
	parts := strings.Split(s, ",")
	v := make([]float64, len(parts))
	for i, p := range parts {
		v[i] = num(p)
	}
	return v
}

func pDeltaReplay[T Float](t *testing.T) {
	t.Helper()
	name := "p_delta.tsv"
	if is32[T]() {
		name = "p_delta_f32.tsv"
	}
	contents, err := os.ReadFile("../tests/data/" + name)
	if err != nil {
		t.Fatal(err)
	}
	success, failed := 0, 0
	for _, line := range strings.Split(strings.TrimSpace(string(contents)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		cols := strings.Split(line, "\t")
		nums := vectorNumbers(cols[1])
		a := make([]T, len(nums))
		for i, v := range nums {
			a[i] = T(v)
		}
		f := frameModel(frame(a))
		axial := append([]T(nil), a[len(a)-len(f.Members):]...)
		w, u, r := frameBuffers(&f)
		if cols[0] == "frame_solve_p_delta" {
			tol := T(1e-12)
			if is32[T]() {
				tol = T(1e-5)
			}
			_, err = FrameSolvePDelta(&f, 200, tol, axial, w, u, r)
		} else {
			err = FrameSolveWithAxial(&f, axial, w, u, r)
		}
		if cols[2] != "-" {
			if !errorMatches(cols[2], err) {
				t.Fatal(err)
			}
			failed++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		checkPDeltaBounds(t, name, cols, u, r)
		pDeltaProperties(t, &f, axial, w, u, r)
		success++
	}
	if success != 24 || failed != 2 {
		t.Fatalf("counts %d %d", success, failed)
	}
	t.Logf("%s: %d success, %d errors", name, success, failed)
}

func pDeltaProperties[T Float](t *testing.T, f *Frame[T], axial, w, u, r []T) {
	t.Helper()
	solved := append([]T(nil), u...)
	if err := FrameSolve(f, w, u, r); err != nil {
		t.Fatal(err)
	}
	linear := append(append([]T(nil), u...), r...)
	clear(axial)
	if err := FrameSolveWithAxial(f, axial, w, u, r); err != nil {
		t.Fatal(err)
	}
	for i, v := range append(append([]T(nil), u...), r...) {
		if bits(v) != bits(linear[i]) {
			t.Fatal("zero axial differs")
		}
	}
	if _, err := FrameSolvePDelta(f, 1, epsilon[T](), axial, w, u, r); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	for _, c := range []struct {
		count int
		tol   T
		name  string
	}{{0, 1, "max_iter"}, {1, 0, "tol"}} {
		_, err := FrameSolvePDelta(f, c.count, c.tol, axial, w, u, r)
		if inputName(err) != c.name {
			t.Fatal(err)
		}
	}
	unloaded := *f
	unloaded.Loads = nil
	unloaded.MemberLoads = nil
	if count, err := FrameSolvePDelta(&unloaded, 1, epsilon[T](), axial, w, u, r); err != nil || count != 1 {
		t.Fatalf("%d %v", count, err)
	}
	for i := range axial {
		axial[i] = 1
	}
	if err := FrameSolveWithAxial(f, axial, w, u, r); err != nil {
		t.Fatal(err)
	}
	if u[f.Dofs()-3] >= linear[f.Dofs()-3] {
		t.Fatal("tension did not stiffen")
	}
	if len(f.Members) == 8 {
		h, p := float64(f.Loads[0].Force[0]), -float64(f.Loads[0].Force[1])
		v := 8 * math.Sqrt(p/1000)
		exact := h * 512 / 3000 * 3 * (math.Tan(v) - v) / (v * v * v)
		if math.Abs(float64(solved[24])/exact-1) >= 0.01 {
			t.Fatal("cantilever bound")
		}
	}
}

func TestFrameSolvePDeltaOracleBoundsAndErrors(t *testing.T) {
	pDeltaReplay[float64](t)
	pDeltaReplay[float32](t)
}

// Given settlements, when solved, then a rigid translation has no forces and a free prescription fails.
func TestFrameSolvePrescribed(t *testing.T) {
	f := cantileverFrame()
	f.Loads = nil
	w, u, r := frameBuffers(&f)
	p := []float64{0.25, -0.5, 0, 0, 0, 0}
	if err := FrameSolvePrescribed(&f, p, w, u, r); err != nil {
		t.Fatal(err)
	}
	for i := range u {
		frameClose(t, u[i], p[i%3], 1e-12)
		frameClose(t, r[i], 0, 1e-12)
	}
	p[3] = 1
	if err := FrameSolvePrescribed(&f, p, w, u, r); inputName(err) != "prescribed" {
		t.Fatal(err)
	}
}

func checkPDeltaBounds[T Float](t *testing.T, name string, cols []string, u, r []T) {
	t.Helper()
	oracle, scale, x := vectorNumbers(cols[3]), vectorNumbers(cols[4]), vectorNumbers(cols[6])
	k := num(cols[5])
	actual := append(append([]T(nil), u...), r...)
	if len(oracle) != len(actual) {
		t.Fatal("vector length")
	}
	for i, v := range actual {
		if math.Abs(float64(v)-oracle[i]) > k*float64(epsilon[T]())*scale[i] || math.Abs(x[i]-oracle[i]) > 1e-9*scale[i] {
			t.Fatalf("%s %s entry %d: %g", name, cols[0], i, v)
		}
	}
}
