//go:build cgo

package framecgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	frame "github.com/ricemath/ricemath-frame-rust/go"
	"github.com/ricemath/ricemath-frame-rust/go/internal/fixture"
)

func number(s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v
}

func kind(err error) string {
	if err == nil {
		return "-"
	}
	var input *frame.InvalidInputError
	var unstable *frame.UnstableError
	var noValue *frame.NoValueError
	switch {
	case errors.As(err, &input):
		return "InvalidInput:" + input.Name
	case errors.As(err, &unstable):
		return "Unstable"
	case errors.As(err, &noValue):
		return "NoValue"
	default:
		return err.Error()
	}
}

// invoke decodes the fixed-array fixture argument layout using the public signature.
func invoke(fn any, name string, a []float64) (float64, error) {
	f := reflect.ValueOf(fn)
	if name == "released_fixed_end" {
		a = append(append(append([]float64{}, a[:2]...), a[3:]...), a[2])
	}
	args, pos := make([]reflect.Value, f.Type().NumIn()), 1
	for i := range args {
		v := reflect.New(f.Type().In(i)).Elem()
		switch {
		case v.Kind() == reflect.Array:
			for j := 0; j < v.Len(); j++ {
				v.Index(j).SetFloat(a[pos])
				pos++
			}
		case v.Kind() == reflect.Int:
			v.SetInt(int64(a[pos]))
			pos++
		default:
			v.SetFloat(a[pos])
			pos++
		}
		args[i] = v
	}
	out := f.Call(args)
	if !out[1].IsNil() {
		err, ok := out[1].Interface().(error)
		if !ok {
			panic("fixture function returned a non-error value")
		}
		return 0, err
	}
	value, entry := out[0], int(a[0])
	if value.Index(0).Kind() == reflect.Array {
		width := value.Index(0).Len()
		return value.Index(entry / width).Index(entry % width).Float(), nil
	}
	return value.Index(entry).Float(), nil
}

var fixedFunctions = map[string][4]any{
	"frame_local_stiffness":    {LocalStiffness, frame.LocalStiffness[float64], LocalStiffnessF32, frame.LocalStiffness[float32]},
	"frame_global_stiffness":   {GlobalStiffness, frame.GlobalStiffness[float64], GlobalStiffnessF32, frame.GlobalStiffness[float32]},
	"truss_global_stiffness":   {TrussGlobalStiffness, frame.TrussGlobalStiffness[float64], TrussGlobalStiffnessF32, frame.TrussGlobalStiffness[float32]},
	"released_local_stiffness": {ReleasedLocalStiffness, frame.ReleasedLocalStiffness[float64], ReleasedLocalStiffnessF32, frame.ReleasedLocalStiffness[float32]},
	"released_fixed_end":       {ReleasedFixedEnd, frame.ReleasedFixedEnd[float64], ReleasedFixedEndF32, frame.ReleasedFixedEnd[float32]},
	"local_load":               {LocalLoad, frame.LocalLoad[float64], LocalLoadF32, frame.LocalLoad[float32]},
	"projected_load":           {ProjectedLoad, frame.ProjectedLoad[float64], ProjectedLoadF32, frame.ProjectedLoad[float32]},
	"fef_uniform":              {FefUniform, frame.FefUniform[float64], FefUniformF32, frame.FefUniform[float32]},
	"fef_partial_uniform":      {FefPartialUniform, frame.FefPartialUniform[float64], FefPartialUniformF32, frame.FefPartialUniform[float32]},
	"fef_point":                {FefPoint, frame.FefPoint[float64], FefPointF32, frame.FefPoint[float32]},
	"fef_couple":               {FefCouple, frame.FefCouple[float64], FefCoupleF32, frame.FefCouple[float32]},
	"fef_linear":               {FefLinear, frame.FefLinear[float64], FefLinearF32, frame.FefLinear[float32]},
	"fef_axial_uniform":        {FefAxialUniform, frame.FefAxialUniform[float64], FefAxialUniformF32, frame.FefAxialUniform[float32]},
	"fef_axial_point":          {FefAxialPoint, frame.FefAxialPoint[float64], FefAxialPointF32, frame.FefAxialPoint[float32]},
	"fef_thermal":              {FefThermal, frame.FefThermal[float64], FefThermalF32, frame.FefThermal[float32]},
	"section_forces":           {SectionForces, frame.SectionForces[float64], SectionForcesF32, frame.SectionForces[float32]},
	"section_deflection":       {SectionDeflection, frame.SectionDeflection[float64], SectionDeflectionF32, frame.SectionDeflection[float32]},
}

type modelFunctions[T frame.Float] struct {
	truss func(*frame.Truss[T], []T, []T, []T) error
	bars  func(*frame.Truss[T], []T, []T) error
	solve func(*frame.Frame[T], []T, []T, []T) error
	ends  func(*frame.Frame[T], []T, [][6]T) error
}

// records follows the fixture's field order; truss arrays have two components.
func records[T any](a *[]float64, count, width int) []T {
	out := make([]T, count)
	var fill func(reflect.Value)
	fill = func(v reflect.Value) {
		switch {
		case v.Kind() == reflect.Struct:
			for i := 0; i < v.NumField(); i++ {
				fill(v.Field(i))
			}
		case v.Kind() == reflect.Array:
			for i := 0; i < min(v.Len(), width); i++ {
				fill(v.Index(i))
			}
		case v.Kind() == reflect.Bool:
			v.SetBool((*a)[0] != 0)
			*a = (*a)[1:]
		case v.Kind() == reflect.Int:
			v.SetInt(int64((*a)[0]))
			*a = (*a)[1:]
		default:
			v.SetFloat((*a)[0])
			*a = (*a)[1:]
		}
	}
	for i := range out {
		fill(reflect.ValueOf(&out[i]).Elem())
	}
	return out
}

func modelValue[T frame.Float](fn string, a []float64, f modelFunctions[T]) (float64, error) {
	pos, dofs := 7, 3
	if fn == "truss_solve" || fn == "bar_forces" {
		pos, dofs = 6, 2
	}
	rest := a[pos:]
	nodes := records[[2]T](&rest, int(a[2]), 2)
	tr, fr := frame.Truss[T]{Nodes: nodes}, frame.Frame[T]{Nodes: nodes}
	if dofs == 2 {
		tr.Bars = records[frame.Bar[T]](&rest, int(a[3]), 2)
	} else {
		fr.Members = records[frame.Member[T]](&rest, int(a[3]), 3)
	}
	tr.Supports = records[frame.Support[T]](&rest, int(a[4]), dofs)
	fr.Supports = tr.Supports
	tr.Loads = records[frame.NodalLoad[T]](&rest, int(a[5]), dofs)
	fr.Loads = tr.Loads
	if dofs == 3 {
		fr.MemberLoads = records[frame.MemberLoad[T]](&rest, int(a[6]), 6)
	}
	return modelResult(fn, a, f, &tr, &fr, dofs)
}

func modelResult[T frame.Float](fn string, a []float64, f modelFunctions[T], tr *frame.Truss[T], fr *frame.Frame[T], dofs int) (float64, error) {
	isTruss := dofs == 2
	n := dofs * len(tr.Nodes)
	work, disp, react := make([]T, frame.WorkLen(n)), make([]T, n), make([]T, n)
	var err error
	if isTruss {
		err = f.truss(tr, work, disp, react)
	} else {
		err = f.solve(fr, work, disp, react)
	}
	if err != nil {
		return 0, err
	}
	entry := int(a[1])
	switch fn {
	case "bar_forces":
		out := make([]T, len(tr.Bars))
		err = f.bars(tr, disp, out)
		return float64(out[entry]), err
	case "member_end_forces":
		out := make([][6]T, len(fr.Members))
		err = f.ends(fr, disp, out)
		return float64(out[entry/6][entry%6]), err
	}
	if int(a[0]) == 1 {
		return float64(react[entry]), nil
	}
	return float64(disp[entry]), nil
}

func modelPair(f32 bool, fn string, a []float64) (cValue float64, cErr error, goValue float64, goErr error) {
	if f32 {
		x, e := modelValue(fn, a, modelFunctions[float32]{TrussSolveF32, BarForcesF32, SolveF32, MemberEndForcesF32})
		y, d := modelValue(fn, a, modelFunctions[float32]{frame.TrussSolve[float32], frame.BarForces[float32], frame.Solve[float32], frame.MemberEndForces[float32]})
		return x, e, y, d
	}
	x, e := modelValue(fn, a, modelFunctions[float64]{TrussSolve, BarForces, Solve, MemberEndForces})
	y, d := modelValue(fn, a, modelFunctions[float64]{frame.TrussSolve[float64], frame.BarForces[float64], frame.Solve[float64], frame.MemberEndForces[float64]})
	return x, e, y, d
}

func isModel(fn string) bool {
	switch fn {
	case "truss_solve", "bar_forces", "frame_solve", "member_end_forces":
		return true
	}
	return false
}

func TestAgreement(t *testing.T) {
	for _, file := range []string{"values.tsv", "values_f32.tsv"} {
		t.Run(file, func(t *testing.T) {
			table, err := fixture.Read("../../tests/fixtures/" + file)
			if err != nil {
				t.Fatal(err)
			}
			f32 := strings.Contains(file, "f32")
			functions := fixedFunctions
			offset := 0
			if f32 {
				offset = 2
			}
			eps, tiny := math.Ldexp(1, -52), math.Ldexp(1, -1022)
			if f32 {
				eps, tiny = math.Ldexp(1, -23), math.Ldexp(1, -126)
			}
			equal, total := 0, 0
			seen := map[string]int{}
			for row, r := range table.Rows {
				fn := r[0]
				pair, ok := functions[fn]
				model := isModel(fn)
				if !ok && !model {
					continue
				}
				seen[fn]++
				a, err := fixture.Floats(r[1], ",")
				if err != nil {
					t.Fatal(err)
				}
				var x, y float64
				var xe, ye error
				if model {
					x, xe, y, ye = modelPair(f32, fn, a)
				} else {
					x, xe = invoke(pair[offset], fn, a)
					y, ye = invoke(pair[offset+1], fn, a)
				}
				if kind(xe) != r[2] || kind(ye) != r[2] {
					t.Fatalf("row %d %s: errors C=%v Go=%v want %s", row, fn, xe, ye, r[2])
				}
				if xe != nil {
					continue
				}
				oracle, bound := number(r[3]), number(r[5])*(eps*number(r[4])+tiny)
				if !(math.Abs(x-oracle) <= bound && math.Abs(y-oracle) <= bound && math.Abs(x-y) <= 2*bound) {
					t.Fatalf("row %d %s: C=%g Go=%g oracle=%g bound=%g", row, fn, x, y, oracle, bound)
				}
				total++
				if math.Float64bits(x) == math.Float64bits(y) {
					equal++
				}
			}
			if len(seen) != len(functions)+4 {
				t.Fatalf("missing coverage: %v", seen)
			}
			t.Logf("equal bits: %d/%d value rows", equal, total)
		})
	}
}

func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			for _, err := range []error{TrussCheck(&frame.Truss[float64]{}), TrussCheckF32(&frame.Truss[float32]{}), FrameCheck(&frame.Frame[float64]{}), FrameCheckF32(&frame.Frame[float32]{}), LdltSolve([]float64{1}, []float64{1}), LdltSolveF32([]float32{1}, []float32{1})} {
				if err != nil {
					t.Error(err)
				}
			}
			if WorkLen(i) != frame.WorkLen(i) {
				t.Error("workspace count")
			}
			for j := 0; j < 32; j++ {
				a := [4]float64{float64(i + 1), 2, 3, 4}
				if i%2 == 0 {
					a[i/2] = -1
				}
				x, xe := LocalStiffness(a[0], a[1], a[2], a[3])
				y, ye := frame.LocalStiffness(a[0], a[1], a[2], a[3])
				if x != y || kind(xe) != kind(ye) {
					t.Errorf("call %d: value or error crossed calls", i)
				}
			}
		}(i)
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, fn any) {
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	var args []float64
	for _, r := range table.Rows {
		if r[0] == name && r[2] == "-" {
			args, err = fixture.Floats(r[1], ",")
			break
		}
	}
	if err != nil || len(args) == 0 {
		b.Fatal("benchmark row missing", err)
	}
	var run func() error
	switch f := fn.(type) {
	case func(float64, float64, float64, float64) ([6][6]float64, error):
		run = func() error { _, err := f(args[1], args[2], args[3], args[4]); return err }
	case func(float64, float64, float64, float64, float64) ([6]float64, error):
		run = func() error { _, err := f(args[1], args[2], args[3], args[4], args[5]); return err }
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := run(); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkFrameLocalStiffnessGo(b *testing.B) {
	benchmark(b, "frame_local_stiffness", frame.LocalStiffness[float64])
}

func BenchmarkFrameLocalStiffnessCgo(b *testing.B) {
	benchmark(b, "frame_local_stiffness", LocalStiffness)
}
func BenchmarkFefLinearGo(b *testing.B)  { benchmark(b, "fef_linear", frame.FefLinear[float64]) }
func BenchmarkFefLinearCgo(b *testing.B) { benchmark(b, "fef_linear", FefLinear) }
