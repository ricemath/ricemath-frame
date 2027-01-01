package frame

import (
	"regexp"
	"strings"
	"testing"
)

// Given the twenty C functions already ported to Go, when coverage is checked,
// then their documented aliases name declarations and none remains in the gap list.
func TestFrameLanguageCoverageAliases(t *testing.T) {
	table := string(repoFile(t, "docs/language-coverage.md"))
	gaps := "\n" + string(repoFile(t, "tools/language_gaps/go.txt"))
	source := goSources(t)
	bases := map[string]string{
		"frame3d_amplify_p_delta_af":       "AmplifyPDeltaAF3",
		"frame3d_global_stiffness":         "GlobalStiffness3",
		"frame3d_local_stiffness":          "LocalStiffness3",
		"frame_global_geometric_stiffness": "GlobalGeometricStiffness",
		"frame_local_geometric_stiffness":  "LocalGeometricStiffness",
	}
	aliases := map[string]string{
		"frame3d_combine":        "Combine3",
		"frame3d_rotation":       "Rotation3",
		"frame_solve_p_delta":    "SolvePDelta",
		"frame_solve_prescribed": "SolvePrescribed",
		"frame_solve_with_axial": "SolveWithAxial",
	}
	for c, g := range bases {
		aliases[c], aliases[c+"_u"], aliases[c+"_propagate"] = g, g+"U", g+"Propagate"
	}
	for c, g := range aliases {
		t.Run(c, func(t *testing.T) {
			row := "| go | " + c + " | the name is " + g + " |"
			if !strings.Contains("\n"+table, "\n"+row+"\n") {
				t.Errorf("coverage table needs %s", row)
			}
			declaration := regexp.MustCompile(`(?m)^func ` + regexp.QuoteMeta(g) + `(?:\[|\()`)
			if !declaration.MatchString(source) {
				t.Errorf("no Go declaration for %s", g)
			}
			if strings.Contains(gaps, "\n"+c+"\n") {
				t.Errorf("%s remains in the Go gap list", c)
			}
		})
	}
}
