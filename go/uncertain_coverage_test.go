package frame

import (
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"
)

// goNameOf maps the name of a function in the C header (without the prefix rm_frame_, the
// suffix _f32 and the suffix _u or _propagate) to the name of the plain Go function. Each Go
// function must have the exported forms <Name>U and <Name>Propagate.
var goNameOf = map[string]string{
	"fef_uniform":                     "FefUniform",
	"fef_partial_uniform":             "FefPartialUniform",
	"fef_point":                       "FefPoint",
	"fef_couple":                      "FefCouple",
	"fef_linear":                      "FefLinear",
	"fef_axial_uniform":               "FefAxialUniform",
	"fef_axial_point":                 "FefAxialPoint",
	"fef_thermal":                     "FefThermal",
	"frame_local_stiffness":           "LocalStiffness",
	"frame_local_geometric_stiffness": "LocalGeometricStiffness",
	"frame3d_local_stiffness":         "LocalStiffness3",
	"frame3d_amplify_p_delta_af":      "AmplifyPDeltaAF3",
	"inclined_rotation":               "InclinedRotation",
	"released_local_stiffness":        "ReleasedLocalStiffness",
	"spring_local_stiffness":          "SpringLocalStiffness",
	"timoshenko_local_stiffness":      "TimoshenkoLocalStiffness",
}

// cannotHaveForm lists the functions of the header that cannot have a Go form, each with its
// reason. The entries below wait for a separate Go row.
var cannotHaveForm = map[string]string{
	"frame3d_global_stiffness":         "a separate Go row adds it; the task that added the C form has no Go scope",
	"frame_global_geometric_stiffness": "a separate Go row adds it; the task that added the C form has no Go scope",
	"frame_global_stiffness":           "a separate Go row adds it; the task that added the C form has no Go scope",
	"local_load":                       "a separate Go row adds it; the task that added the C form has no Go scope",
	"projected_load":                   "a separate Go row adds it; the task that added the C form has no Go scope",
	"released_fixed_end":               "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_deflection":               "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_deflection_couple":        "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_deflection_linear":        "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_deflection_point":         "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_forces":                   "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_forces_couple":            "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_forces_linear":            "a separate Go row adds it; the task that added the C form has no Go scope",
	"section_forces_point":             "a separate Go row adds it; the task that added the C form has no Go scope",
	"spring_fixed_end":                 "a separate Go row adds it; the task that added the C form has no Go scope",
	"timoshenko_global_stiffness":      "a separate Go row adds it; the task that added the C form has no Go scope",
	"truss_global_stiffness":           "a separate Go row adds it; the task that added the C form has no Go scope",
}

// Given the C header, when its uncertainty functions are listed, then each one has the U and
// Propagate forms in go/ or is in the reasoned list.
func TestUncertainCoverageOfCHeader(t *testing.T) {
	text, err := os.ReadFile("../capi/include/ricemath_frame_uncertain.h")
	if err != nil {
		t.Skip("repository capi/include not present (module used alone)")
	}
	re := regexp.MustCompile(`rm_frame_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\(`)
	set := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(text), -1) {
		set[m[1]] = true
	}
	if len(set) < 16 {
		t.Fatalf("the header lists only %d functions", len(set))
	}
	src := goSources(t)
	names := make([]string, 0, len(set))
	for n := range set {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		if reason, ok := cannotHaveForm[n]; ok {
			if strings.TrimSpace(reason) == "" || strings.Contains(strings.ToLower(reason), "not written yet") {
				t.Errorf("%s: the reason is not a reason", n)
			}
			continue
		}
		g, ok := goNameOf[n]
		if !ok {
			t.Errorf("%s: no Go function is named for it in goNameOf", n)
			continue
		}
		for _, suffix := range []string{"U", "Propagate"} {
			if !regexp.MustCompile(`(?m)^func ` + g + suffix + `\(`).MatchString(src) {
				t.Errorf("%s: go/ has no func %s%s", n, g, suffix)
			}
		}
	}
}

func goSources(t *testing.T) string {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	var b strings.Builder
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		data, err := os.ReadFile(filepath.Clean(f))
		if err != nil {
			t.Fatal(err)
		}
		b.Write(data)
	}
	return b.String()
}
