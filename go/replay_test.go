package frame

// The fixture reader, the argument decoders and the replay helper of the tests; the port of
// tests/common/mod.rs. replay runs one function over all its rows of values.tsv (float64)
// or values_f32.tsv (float32). The rules of the routes O, X and P are in the header of each
// fixture file and in the doc of replay. The helper collects every failed check and reports
// them in one Errorf that starts with "failed rows".
//
// A function under test is a Go function value of the arguments of the row. The first
// argument of a function with a vector or matrix result is the entry: at and at2 pick it.
// The decoders intOf, release, truss, frame and pick turn the other arguments into the
// arguments of the function. Examples:
//
//	func(a []T) (T, error) { k, err := LocalStiffness(a[1], a[2], a[3], a[4]); return at2(k, a[0]), err }
//	func(a []T) (T, error) { v, err := FefPoint(a[1], a[2], a[3]); return at(v, a[0]), err }

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-frame-rust/go/internal/fixture"
)

// row is one data row of a fixture file.
type row struct {
	function string
	args     []float64
	errKind  string // "" or NoValue, Unstable, InvalidInput:<name>
	o, scale float64
	k        float64
	x        float64
	hasX     bool
	mono     string
	group    string
}

// fileOf returns the name of the fixture file of the type T.
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func num(field string) float64 {
	v, err := strconv.ParseFloat(field, 64)
	if err != nil {
		panic(fmt.Sprintf("bad number %q: %v", field, err))
	}
	return v
}

// rows reads every data row of the fixture file of the type T.
func rows[T Float]() []row {
	name := fileOf[T]()
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
	if err != nil {
		panic(fmt.Sprintf("%s: %v", name, err))
	}
	if got := strings.Join(table.Columns, "\t"); got != "function\targs\terror\to\tscale\tk\tx\tmono\tgroup" {
		panic(fmt.Sprintf("%s: column line %q", name, got))
	}
	out := make([]row, 0, len(table.Rows))
	for _, f := range table.Rows {
		r := row{function: f[0], mono: f[7], group: f[8], o: math.NaN(), scale: math.NaN(), k: math.NaN()}
		if f[1] != "-" {
			for _, s := range strings.Split(f[1], ",") {
				r.args = append(r.args, num(s))
			}
		}
		if f[2] != "-" {
			r.errKind = f[2]
		} else {
			r.o, r.scale, r.k = num(f[3]), num(f[4]), num(f[5])
		}
		if f[6] != "-" {
			r.x, r.hasX = num(f[6]), true
		}
		out = append(out, r)
	}
	return out
}

// intOf returns a count or an index of the fixture arguments (a small non-negative integer).
func intOf[T Float](v T) int {
	text := strconv.FormatFloat(float64(v), 'f', -1, 64)
	n, err := strconv.Atoi(text)
	if err != nil {
		panic(fmt.Sprintf("not a count: %s: %v", text, err))
	}
	return n
}

// at returns the entry index of a vector result.
func at[T Float](v [6]T, index T) T { return v[intOf(index)] }

// at2 returns the entry index = row*cols + column of a matrix result.
func at2[T Float, M ~[6][6]T | ~[4][4]T](m M, index T) T {
	i := intOf(index)
	switch k := any(m).(type) {
	case [6][6]T:
		return k[i/6][i%6]
	case [4][4]T:
		return k[i/4][i%4]
	}
	panic("unsupported matrix")
}

// releaseCode is the release of a code of the fixture files.
type releaseCode int

// The release codes: 0 neither, 1 start, 2 end, 3 both.
const (
	releaseNeither releaseCode = iota
	releaseStart
	releaseEnd
	releaseBoth
)

// release returns the release of a code of the fixture files.
func release[T Float](code T) releaseCode {
	c := intOf(code)
	if c < int(releaseNeither) || c > int(releaseBoth) {
		panic(fmt.Sprintf("no release code %d", c))
	}
	return releaseCode(c)
}

type bar[T Float] struct {
	start, end int
	e, area    T
}

type member[T Float] struct {
	start, end       int
	e, area, inertia T
	release          releaseCode
}

type support[T Float] struct {
	node   int
	fix    [3]bool
	spring [3]T
}

type nodalLoad[T Float] struct {
	node  int
	force [3]T
}

type memberLoad[T Float] struct {
	member int
	fef    [6]T
}

// data is a decoded structure row: the kind (0 displacement, 1 reaction, 2 element result),
// the entry, and the model data.
type data[T Float] struct {
	kind, index int
	nodes       [][2]T
	bars        []bar[T]
	members     []member[T]
	supports    []support[T]
	loads       []nodalLoad[T]
	memberLoads []memberLoad[T]
}

// groups splits a into groups of count*width values after the head skip.
func groups[T Float](a []T, skip int, counts, widths []int) [][]T {
	pos := skip
	out := make([][]T, 0, len(counts))
	for i, c := range counts {
		out = append(out, a[pos:pos+c*widths[i]])
		pos += c * widths[i]
	}
	return out
}

func counts[T Float](a []T) []int {
	out := make([]int, len(a))
	for i, v := range a {
		out[i] = intOf(v)
	}
	return out
}

func flag[T Float](v T) bool { return intOf(v) != 0 }

// truss decodes a truss row: kind, index, n_nodes, n_bars, n_supports, n_loads, nodes
// (x, y), bars (start, end, e, area), supports (node, fix x, fix y, spring x, spring y),
// loads (node, fx, fy).
func truss[T Float](a []T) data[T] {
	g := groups(a, 6, counts(a[2:6]), []int{2, 4, 5, 3})
	d := data[T]{kind: intOf(a[0]), index: intOf(a[1])}
	for i := 0; i+2 <= len(g[0]); i += 2 {
		d.nodes = append(d.nodes, [2]T{g[0][i], g[0][i+1]})
	}
	for i := 0; i+4 <= len(g[1]); i += 4 {
		b := g[1][i : i+4]
		d.bars = append(d.bars, bar[T]{intOf(b[0]), intOf(b[1]), b[2], b[3]})
	}
	for i := 0; i+5 <= len(g[2]); i += 5 {
		s := g[2][i : i+5]
		d.supports = append(d.supports, support[T]{intOf(s[0]), [3]bool{flag(s[1]), flag(s[2]), false}, [3]T{s[3], s[4], 0}})
	}
	for i := 0; i+3 <= len(g[3]); i += 3 {
		l := g[3][i : i+3]
		d.loads = append(d.loads, nodalLoad[T]{intOf(l[0]), [3]T{l[1], l[2], 0}})
	}
	return d
}

// frame decodes a frame row: kind, index, n_nodes, n_members, n_supports, n_loads,
// n_member_loads, nodes (x, y), members (start, end, e, area, inertia, release code),
// supports (node, fix x, fix y, fix r, spring x, spring y, spring r), loads (node, fx, fy,
// mz), member loads (member, fef 0..6).
func frame[T Float](a []T) data[T] {
	g := groups(a, 7, counts(a[2:7]), []int{2, 6, 7, 4, 7})
	d := data[T]{kind: intOf(a[0]), index: intOf(a[1])}
	for i := 0; i+2 <= len(g[0]); i += 2 {
		d.nodes = append(d.nodes, [2]T{g[0][i], g[0][i+1]})
	}
	for i := 0; i+6 <= len(g[1]); i += 6 {
		m := g[1][i : i+6]
		d.members = append(d.members, member[T]{intOf(m[0]), intOf(m[1]), m[2], m[3], m[4], release(m[5])})
	}
	for i := 0; i+7 <= len(g[2]); i += 7 {
		s := g[2][i : i+7]
		d.supports = append(d.supports, support[T]{intOf(s[0]), [3]bool{flag(s[1]), flag(s[2]), flag(s[3])}, [3]T{s[4], s[5], s[6]}})
	}
	for i := 0; i+4 <= len(g[3]); i += 4 {
		l := g[3][i : i+4]
		d.loads = append(d.loads, nodalLoad[T]{intOf(l[0]), [3]T{l[1], l[2], l[3]}})
	}
	for i := 0; i+7 <= len(g[4]); i += 7 {
		m := g[4][i : i+7]
		d.memberLoads = append(d.memberLoads, memberLoad[T]{intOf(m[0]), [6]T{m[1], m[2], m[3], m[4], m[5], m[6]}})
	}
	return d
}

// pick returns the value of a solve row: disp[index] (kind 0) or react[index] (kind 1).
func pick[T Float](d data[T], disp, react []T) T {
	switch d.kind {
	case 0:
		return disp[d.index]
	case 1:
		return react[d.index]
	}
	panic(fmt.Sprintf("not a solve row: kind %d", d.kind))
}

// checkDecoders checks the decoders on a fixed probe.
func checkDecoders[T Float](t tester) {
	f := func(v ...float64) []T {
		out := make([]T, len(v))
		for i, x := range v {
			out[i] = fromF64[T](x)
		}
		return out
	}
	tr := truss(f(1, 2, 2, 1, 1, 1, 0, 0, 4, 0, 0, 1, 2, 0.5, 0, 1, 0, 0, 3, 1, 5, -2))
	if tr.kind != 1 || tr.index != 2 || len(tr.nodes) != 2 || len(tr.bars) != 1 ||
		!tr.supports[0].fix[0] || tr.supports[0].fix[1] || tr.loads[0].node != 1 {
		t.Errorf("failed rows: truss decoder probe")
	}
	disp := f(1, 2, 3)
	if pick(tr, disp, disp) != 3 {
		t.Errorf("failed rows: pick probe")
	}
	fr := frame(f(0, 1, 2, 1, 1, 0, 1, 0, 0, 4, 0, 0, 1, 2, 0.5, 0.25, 3, 0,
		1, 1, 1, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6))
	if fr.members[0].release != releaseBoth || fr.memberLoads[0].fef[5] != 6 || pick(fr, disp, disp) != 2 {
		t.Errorf("failed rows: frame decoder probe")
	}
	if at2([6][6]T{{}, {}, {}, {}, {}, {0, 0, 0, 0, 0, 7}}, T(35)) != 7 ||
		at2([4][4]T{{0, 1}, {0, 0, 5}}, T(6)) != 5 || at([6]T{0, 1}, T(1)) != 1 {
		t.Errorf("failed rows: at probe")
	}
}

// tester is the part of testing.T that replay uses.
type tester interface {
	Helper()
	Errorf(format string, args ...any)
	Fatalf(format string, args ...any)
}

// report is what a replay did. A test compares the counts with the numbers of the fixture.
type report struct {
	rows      int     // the rows of the function
	errorRows int     // the rows that must give an error
	xRows     int     // the rows with a route X value
	worst     float64 // the largest route O error in units of eps*scale+tiny of its row
}

func (r report) counts() [3]int { return [3]int{r.rows, r.errorRows, r.xRows} }

// within reports err <= bound, false for NaN.
func within(err, bound float64) bool { return err <= bound }

func errorMatches(want string, got error) bool {
	var in *InvalidInputError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(got, &in) && in.Name == name
	}
	if want == "Unstable" {
		return errors.Is(got, ErrUnstable)
	}
	return errors.Is(got, ErrNoValue)
}

// replay runs every row of function through f(args), in the type T.
//
//   - Column error: NoValue must give ErrNoValue, Unstable ErrUnstable; InvalidInput:<name>
//     must give an InvalidInputError with that name.
//   - Route O, other rows: |y - o| <= k * (eps * scale + tiny), tiny the smallest normal
//     value of T.
//   - Route X: |y - x| <= bound + |x - o| where the row has an x.
//   - Route P, column mono (up or down): over the rows of one group in the order of the
//     file, no step against the direction larger than 2 * bound (the larger bound of the
//     two rows).
func replay[T Float](t tester, function string, f func([]T) (T, error)) report {
	t.Helper()
	checkDecoders[T](t)
	file := fileOf[T]()
	eps, tiny := float64(epsilon[T]()), float64(minPositive[T]())
	var rep report
	var failures []string
	last := stepMap{}
	table := rows[T]()
	for i := range table {
		r := &table[i]
		if r.function != function {
			continue
		}
		rep.rows++
		where := fmt.Sprintf("%s %s%v", file, function, r.args)
		a := make([]T, len(r.args))
		for i, v := range r.args {
			a[i] = fromF64[T](v)
		}
		got, err := f(a)
		if r.errKind != "" {
			rep.errorRows++
			if !errorMatches(r.errKind, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v, %v", where, r.errKind, got, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected %e, got the error %v", where, r.o, err))
			continue
		}
		failures = append(failures, checkRow(&rep, last, where, r, float64(got), eps, tiny)...)
	}
	if rep.rows == 0 {
		t.Fatalf("%s: no rows of %s", file, function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d in %s %s:\n%s", len(failures), file, function, strings.Join(failures, "\n"))
	}
	return rep
}

// step is the last value and bound of a route P group.
type step struct{ y, bound float64 }

// stepMap holds the last step of each route P group.
type stepMap map[string]step

// checkRow checks the routes O, X and P of one value row and returns the failures.
func checkRow(rep *report, last stepMap, where string, r *row, y, eps, tiny float64) []string {
	var out []string
	unit := eps*r.scale + tiny
	bound := r.k * unit
	if d := math.Abs(y-r.o) / unit; d > rep.worst {
		rep.worst = d
	}
	if !within(math.Abs(y-r.o), bound) {
		out = append(out, fmt.Sprintf("%s: route O: got %e, oracle %e, error %e, bound %e",
			where, y, r.o, math.Abs(y-r.o), bound))
	}
	if r.hasX {
		rep.xRows++
		if !within(math.Abs(y-r.x), bound+math.Abs(r.x-r.o)) {
			out = append(out, fmt.Sprintf("%s: route X: got %e, float64 %e", where, y, r.x))
		}
	}
	if r.mono != "-" {
		if p, ok := last[r.group]; ok {
			d := y - p.y
			if r.mono != "up" {
				d = p.y - y
			}
			if !within(-d, 2*math.Max(bound, p.bound)) {
				out = append(out, fmt.Sprintf("%s: route P: not %s: %e then %e", where, r.mono, p.y, y))
			}
		}
		last[r.group] = step{y, bound}
	}
	return out
}

// fakeTester records the messages of replay without failing the test.
type fakeTester struct{ errors, fatals []string }

func (*fakeTester) Helper() {}

func (f *fakeTester) Errorf(format string, args ...any) {
	f.errors = append(f.errors, fmt.Sprintf(format, args...))
}

func (f *fakeTester) Fatalf(format string, args ...any) {
	f.fatals = append(f.fatals, fmt.Sprintf(format, args...))
}

func TestReplayRejectsWrongResults(t *testing.T) {
	wrong := func(a []float64) (float64, error) {
		k, err := LocalStiffness(a[1], a[2], a[3], a[4])
		return at2(k, a[0]) * (1 + 1e-6), err
	}
	var f fakeTester
	replay(&f, "frame_local_stiffness", wrong)
	if len(f.errors) != 1 || !strings.HasPrefix(f.errors[0], "failed rows") {
		t.Fatalf("wrong results not rejected: %v", f.errors)
	}
	replay(&f, "no_such_function", wrong)
	if len(f.fatals) != 1 || !strings.Contains(f.fatals[0], "no rows") {
		t.Fatalf("missing function not rejected: %v", f.fatals)
	}
}

func TestReplayHelpers(t *testing.T) {
	if fileOf[float64]() != "values.tsv" || fileOf[float32]() != "values_f32.tsv" {
		t.Fatal("fileOf")
	}
	if len(rows[float64]()) == 0 || len(rows[float32]()) == 0 {
		t.Fatal("rows")
	}
	if epsilon[float32]() != float32(math.Ldexp(1, -23)) || epsilon[float64]() != math.Ldexp(1, -52) {
		t.Fatal("epsilon")
	}
	if !errorMatches("InvalidInput:e", invalid("e", "r")) || errorMatches("InvalidInput:a", invalid("e", "r")) ||
		!errorMatches("NoValue", &NoValueError{}) || !errorMatches("Unstable", &UnstableError{}) {
		t.Fatal("errorMatches")
	}
}
