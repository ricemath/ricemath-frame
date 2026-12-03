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
		return 0, out[1].Interface().(error)
	}
	value, entry := out[0], int(a[0])
	if value.Index(0).Kind() == reflect.Array {
		width := value.Index(0).Len()
		return value.Index(entry / width).Index(entry % width).Float(), nil
	}
	return value.Index(entry).Float(), nil
}

func fixedFunctions(f32 bool) map[string][2]any {
	if f32 {
		return map[string][2]any{
			"frame_local_stiffness":    {LocalStiffnessF32, frame.LocalStiffness[float32]},
			"frame_global_stiffness":   {GlobalStiffnessF32, frame.GlobalStiffness[float32]},
			"truss_global_stiffness":   {TrussGlobalStiffnessF32, frame.TrussGlobalStiffness[float32]},
			"released_local_stiffness": {ReleasedLocalStiffnessF32, frame.ReleasedLocalStiffness[float32]},
			"released_fixed_end":       {ReleasedFixedEndF32, frame.ReleasedFixedEnd[float32]},
			"local_load":               {LocalLoadF32, frame.LocalLoad[float32]},
			"projected_load":           {ProjectedLoadF32, frame.ProjectedLoad[float32]},
			"fef_uniform":              {FefUniformF32, frame.FefUniform[float32]},
			"fef_partial_uniform":      {FefPartialUniformF32, frame.FefPartialUniform[float32]},
			"fef_point":                {FefPointF32, frame.FefPoint[float32]},
			"fef_couple":               {FefCoupleF32, frame.FefCouple[float32]},
			"fef_linear":               {FefLinearF32, frame.FefLinear[float32]},
			"fef_axial_uniform":        {FefAxialUniformF32, frame.FefAxialUniform[float32]},
			"fef_axial_point":          {FefAxialPointF32, frame.FefAxialPoint[float32]},
			"fef_thermal":              {FefThermalF32, frame.FefThermal[float32]},
			"section_forces":           {SectionForcesF32, frame.SectionForces[float32]},
			"section_deflection":       {SectionDeflectionF32, frame.SectionDeflection[float32]},
		}
	}
	return map[string][2]any{
		"frame_local_stiffness":    {LocalStiffness, frame.LocalStiffness[float64]},
		"frame_global_stiffness":   {GlobalStiffness, frame.GlobalStiffness[float64]},
		"truss_global_stiffness":   {TrussGlobalStiffness, frame.TrussGlobalStiffness[float64]},
		"released_local_stiffness": {ReleasedLocalStiffness, frame.ReleasedLocalStiffness[float64]},
		"released_fixed_end":       {ReleasedFixedEnd, frame.ReleasedFixedEnd[float64]},
		"local_load":               {LocalLoad, frame.LocalLoad[float64]},
		"projected_load":           {ProjectedLoad, frame.ProjectedLoad[float64]},
		"fef_uniform":              {FefUniform, frame.FefUniform[float64]},
		"fef_partial_uniform":      {FefPartialUniform, frame.FefPartialUniform[float64]},
		"fef_point":                {FefPoint, frame.FefPoint[float64]},
		"fef_couple":               {FefCouple, frame.FefCouple[float64]},
		"fef_linear":               {FefLinear, frame.FefLinear[float64]},
		"fef_axial_uniform":        {FefAxialUniform, frame.FefAxialUniform[float64]},
		"fef_axial_point":          {FefAxialPoint, frame.FefAxialPoint[float64]},
		"fef_thermal":              {FefThermal, frame.FefThermal[float64]},
		"section_forces":           {SectionForces, frame.SectionForces[float64]},
		"section_deflection":       {SectionDeflection, frame.SectionDeflection[float64]},
	}
}

type modelFunctions[T frame.Float] struct {
	truss func(*frame.Truss[T], []T, []T, []T) error
	bars  func(*frame.Truss[T], []T, []T) error
	solve func(*frame.Frame[T], []T, []T, []T) error
	ends  func(*frame.Frame[T], []T, [][6]T) error
}

// modelValue decodes only the linear model functions declared by the C header.
func modelValue[T frame.Float](fn string, a []float64, f modelFunctions[T]) (float64, error) {
	isTruss := fn == "truss_solve" || fn == "bar_forces"
	pos, dofs := 7, 3
	if isTruss {
		pos, dofs = 6, 2
	}
	next := func() T { v := T(a[pos]); pos++; return v }
	index := func() int { return int(next()) }
	nodes := make([][2]T, int(a[2]))
	for i := range nodes {
		nodes[i] = [2]T{next(), next()}
	}
	tr, fr := frame.Truss[T]{Nodes: nodes}, frame.Frame[T]{Nodes: nodes}
	for i := 0; i < int(a[3]); i++ {
		start, end, e, area := index(), index(), next(), next()
		if isTruss {
			tr.Bars = append(tr.Bars, frame.Bar[T]{Start: start, End: end, E: e, Area: area})
		} else {
			fr.Members = append(fr.Members, frame.Member[T]{Start: start, End: end, E: e, Area: area, Inertia: next(), Release: frame.Release(index())})
		}
	}
	for i := 0; i < int(a[4]); i++ {
		v := frame.Support[T]{Node: index()}
		for j := 0; j < dofs; j++ {
			v.Fix[j] = index() != 0
		}
		for j := 0; j < dofs; j++ {
			v.Spring[j] = next()
		}
		tr.Supports = append(tr.Supports, v)
		fr.Supports = append(fr.Supports, v)
	}
	for i := 0; i < int(a[5]); i++ {
		v := frame.NodalLoad[T]{Node: index()}
		for j := 0; j < dofs; j++ {
			v.Force[j] = next()
		}
		tr.Loads = append(tr.Loads, v)
		fr.Loads = append(fr.Loads, v)
	}
	if !isTruss {
		for i := 0; i < int(a[6]); i++ {
			v := frame.MemberLoad[T]{Member: index()}
			for j := range v.Fef {
				v.Fef[j] = next()
			}
			fr.MemberLoads = append(fr.MemberLoads, v)
		}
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

func modelPair(f32 bool, fn string, a []float64) (float64, error, float64, error) {
	if f32 {
		x, e := modelValue(fn, a, modelFunctions[float32]{TrussSolveF32, BarForcesF32, SolveF32, MemberEndForcesF32})
		y, d := modelValue(fn, a, modelFunctions[float32]{frame.TrussSolve[float32], frame.BarForces[float32], frame.Solve[float32], frame.MemberEndForces[float32]})
		return x, e, y, d
	}
	x, e := modelValue(fn, a, modelFunctions[float64]{TrussSolve, BarForces, Solve, MemberEndForces})
	y, d := modelValue(fn, a, modelFunctions[float64]{frame.TrussSolve[float64], frame.BarForces[float64], frame.Solve[float64], frame.MemberEndForces[float64]})
	return x, e, y, d
}

func TestAgreement(t *testing.T) {
	for _, file := range []string{"values.tsv", "values_f32.tsv"} {
		t.Run(file, func(t *testing.T) {
			table, err := fixture.Read("../../tests/fixtures/" + file)
			if err != nil {
				t.Fatal(err)
			}
			f32 := strings.Contains(file, "f32")
			functions := fixedFunctions(f32)
			eps, tiny := math.Ldexp(1, -52), math.Ldexp(1, -1022)
			if f32 {
				eps, tiny = math.Ldexp(1, -23), math.Ldexp(1, -126)
			}
			equal, total := 0, 0
			seen := map[string]int{}
			for row, r := range table.Rows {
				fn := r[0]
				pair, ok := functions[fn]
				model := fn == "truss_solve" || fn == "bar_forces" || fn == "frame_solve" || fn == "member_end_forces"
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
					x, xe = invoke(pair[0], fn, a)
					y, ye = invoke(pair[1], fn, a)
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
			for j := 0; j < 32; j++ {
				e := float64(i + 1)
				if i%2 == 0 {
					e = -e
				}
				x, xe := LocalStiffness(e, 2, 3, 4)
				y, ye := frame.LocalStiffness(e, 2, 3, 4)
				if x != y || kind(xe) != kind(ye) {
					t.Errorf("call %d: value or error crossed calls", i)
				}
			}
		}(i)
	}
	wg.Wait()
}

func TestAncillaryAPI(t *testing.T) {
	if WorkLen(6) != frame.WorkLen(6) {
		t.Fatal("workspace count")
	}
	for _, f := range []func([]float64, []float64) error{LdltSolve, frame.LdltSolve[float64]} {
		a, b := []float64{4, 0, 2, 3}, []float64{6, 5}
		if err := f(a, b); err != nil || b[0] != 1 || b[1] != 1 {
			t.Fatalf("LDLT: %v %v", b, err)
		}
	}
	for _, f := range []func([]float32, []float32) error{LdltSolveF32, frame.LdltSolve[float32]} {
		a, b := []float32{4, 0, 2, 3}, []float32{6, 5}
		if err := f(a, b); err != nil || b[0] != 1 || b[1] != 1 {
			t.Fatalf("LDLT f32: %v %v", b, err)
		}
	}
	invalid := frame.Frame[float64]{Members: []frame.Member[float64]{{Start: 0, End: 1}}}
	if kind(FrameCheck(&invalid)) != kind(invalid.Check()) {
		t.Fatal("model error name")
	}
	if err := TrussCheck(&frame.Truss[float64]{}); err != nil {
		t.Fatal(err)
	}
	if err := TrussCheckF32(&frame.Truss[float32]{}); err != nil {
		t.Fatal(err)
	}
	if err := FrameCheckF32(&frame.Frame[float32]{}); err != nil {
		t.Fatal(err)
	}
	if _, err := LocalStiffness(-1, 1, 1, 1); kind(err) != "InvalidInput:e" {
		t.Fatal(err)
	}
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
	// Decode once; reflection is excluded from the measured call.
	b.ResetTimer()
	if name == "frame_local_stiffness" {
		f := fn.(func(float64, float64, float64, float64) ([6][6]float64, error))
		for i := 0; i < b.N; i++ {
			if _, err := f(args[1], args[2], args[3], args[4]); err != nil {
				b.Fatal(err)
			}
		}
	} else {
		f := fn.(func(float64, float64, float64, float64, float64) ([6]float64, error))
		for i := 0; i < b.N; i++ {
			if _, err := f(args[1], args[2], args[3], args[4], args[5]); err != nil {
				b.Fatal(err)
			}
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
