// Fresh-point transport for the public Go API; it computes no reference values.
package main

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"os"
	"reflect"
	frame "ricemath.com/frame"
	"strconv"
	"strings"
)

var functions = map[string]any{
	"frame_local_stiffness":            frame.LocalStiffness[float64],
	"frame_global_stiffness":           frame.GlobalStiffness[float64],
	"truss_global_stiffness":           frame.TrussGlobalStiffness[float64],
	"released_local_stiffness":         frame.ReleasedLocalStiffness[float64],
	"released_fixed_end":               frame.ReleasedFixedEnd[float64],
	"fef_uniform":                      frame.FefUniform[float64],
	"fef_partial_uniform":              frame.FefPartialUniform[float64],
	"fef_point":                        frame.FefPoint[float64],
	"fef_couple":                       frame.FefCouple[float64],
	"fef_linear":                       frame.FefLinear[float64],
	"fef_axial_uniform":                frame.FefAxialUniform[float64],
	"fef_axial_point":                  frame.FefAxialPoint[float64],
	"fef_thermal":                      frame.FefThermal[float64],
	"local_load":                       frame.LocalLoad[float64],
	"projected_load":                   frame.ProjectedLoad[float64],
	"section_forces":                   frame.SectionForces[float64],
	"section_deflection":               frame.SectionDeflection[float64],
	"section_forces_point":             frame.SectionForcesPoint[float64],
	"section_forces_linear":            frame.SectionForcesLinear[float64],
	"section_forces_couple":            frame.SectionForcesCouple[float64],
	"section_deflection_point":         frame.SectionDeflectionPoint[float64],
	"section_deflection_linear":        frame.SectionDeflectionLinear[float64],
	"section_deflection_couple":        frame.SectionDeflectionCouple[float64],
	"frame_local_geometric_stiffness":  frame.LocalGeometricStiffness[float64],
	"frame_global_geometric_stiffness": frame.GlobalGeometricStiffness[float64],
	"spring_local_stiffness":           frame.SpringLocalStiffness[float64],
	"spring_fixed_end":                 frame.SpringFixedEnd[float64],
	"timoshenko_local_stiffness":       frame.TimoshenkoLocalStiffness[float64],
	"timoshenko_global_stiffness":      frame.TimoshenkoGlobalStiffness[float64],
	"truss_solve":                      frame.TrussSolve[float64],
	"bar_forces":                       frame.BarForces[float64],
	"truss_solve_imposed":              frame.TrussSolveImposed[float64],
	"bar_forces_imposed":               frame.BarForcesImposed[float64],
	"frame_solve":                      frame.Solve[float64],
	"member_end_forces":                frame.MemberEndForces[float64],
	"frame_solve_with_axial":           frame.SolveWithAxial[float64],
	"frame_solve_prescribed":           frame.SolvePrescribed[float64],
	"frame_solve_p_delta":              frame.SolvePDelta[float64],
}

func convert(x any, t reflect.Type) reflect.Value {
	v := reflect.New(t).Elem()
	switch t.Kind() {
	case reflect.Pointer:
		v.Set(reflect.New(t.Elem()))
		v.Elem().Set(convert(x, t.Elem()))
	case reflect.Struct:
		if rows, ok := x.([]any); ok {
			for i, row := range rows {
				v.Field(i).Set(convert(row, t.Field(i).Type))
			}
		} else {
			for key, row := range x.(map[string]any) {
				key = strings.ReplaceAll(strings.Title(strings.ReplaceAll(key, "_", " ")), " ", "")
				v.FieldByName(key).Set(convert(row, v.FieldByName(key).Type()))
			}
		}
	case reflect.Array, reflect.Slice:
		rows := x.([]any)
		if t.Kind() == reflect.Slice && t.Elem().Kind() == reflect.Array && len(rows) > 0 {
			if _, ok := rows[0].(string); ok {
				width := t.Elem().Len()
				grouped := make([]any, len(rows)/width)
				for i := range grouped {
					grouped[i] = rows[i*width : (i+1)*width]
				}
				rows = grouped
			}
		}
		if t.Kind() == reflect.Slice {
			v.Set(reflect.MakeSlice(t, len(rows), len(rows)))
		}
		for i, row := range rows {
			v.Index(i).Set(convert(row, t.Elem()))
		}
	case reflect.Bool:
		u, _ := strconv.ParseUint(x.(string), 10, 64)
		v.SetBool(math.Float64frombits(u) != 0)
	default:
		u, err := strconv.ParseUint(x.(string), 10, 64)
		if err != nil {
			panic(err)
		}
		n := math.Float64frombits(u)
		if t.Kind() == reflect.Float64 {
			v.SetFloat(n)
		} else {
			v.SetInt(int64(n))
		}
	}
	return v
}

func encoded(v reflect.Value) any {
	switch v.Kind() {
	case reflect.Array, reflect.Slice:
		out := make([]any, v.Len())
		for i := range out {
			out[i] = encoded(v.Index(i))
		}
		return out
	case reflect.Float64:
		return strconv.FormatUint(math.Float64bits(v.Float()), 10)
	default:
		return nil
	}
}

func main() {
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Buffer(make([]byte, 4096), 1024*1024)
	for scanner.Scan() {
		var call struct {
			Name string
			Args []any
		}
		if err := json.Unmarshal(scanner.Bytes(), &call); err != nil {
			panic(err)
		}
		fn := reflect.ValueOf(functions[call.Name])
		args := make([]reflect.Value, len(call.Args))
		for i, x := range call.Args {
			args[i] = convert(x, fn.Type().In(i))
		}
		result := fn.Call(args)
		last := result[len(result)-1]
		reply := map[string]any{}
		if !last.IsNil() {
			err := last.Interface().(error)
			name := "UnknownError"
			switch {
			case errors.Is(err, frame.ErrInvalidInput):
				name = "InvalidInputError"
			case errors.Is(err, frame.ErrUnstable):
				name = "UnstableError"
			case errors.Is(err, frame.ErrNoValue):
				name = "NoValueError"
			}
			reply["error"] = name
		} else {
			if len(result) > 1 && result[0].Kind() != reflect.Int {
				reply["result"] = encoded(result[0])
			}
			changed := make([]any, len(args))
			for i, v := range args {
				changed[i] = encoded(v)
			}
			reply["args"] = changed
		}
		data, err := json.Marshal(reply)
		if err != nil {
			panic(err)
		}
		fmt.Println(string(data))
	}
	if err := scanner.Err(); err != nil {
		panic(err)
	}
}
