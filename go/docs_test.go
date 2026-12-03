package frame

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func markedExamples(source string) (code []string, output []string, err error) {
	lines := strings.Split(source, "\n")
	for i := 0; i < len(lines); i++ {
		if strings.TrimSpace(lines[i]) != "// docs:start" {
			continue
		}
		var body []string
		for i++; i < len(lines) && strings.TrimSpace(lines[i]) != "// docs:end"; i++ {
			body = append(body, strings.TrimPrefix(lines[i], "\t"))
		}
		if i == len(lines) {
			return nil, nil, fmt.Errorf("missing docs:end")
		}
		code = append(code, strings.Join(body, "\n"))
		for i++; i < len(lines) && strings.TrimSpace(lines[i]) != "// Output:"; i++ {
			if strings.TrimSpace(lines[i]) == "}" {
				return nil, nil, fmt.Errorf("missing Output after docs:end")
			}
		}
		for i++; i < len(lines) && strings.HasPrefix(strings.TrimSpace(lines[i]), "//"); i++ {
			output = append(output, strings.TrimPrefix(strings.TrimSpace(lines[i]), "// "))
		}
	}
	if len(code) != 2 {
		return nil, nil, fmt.Errorf("got %d marked examples, want 2", len(code))
	}
	return code, output, nil
}

func compareGoExample(doc, source string) error {
	code, output, err := markedExamples(source)
	if err != nil {
		return err
	}
	for _, block := range code {
		if !strings.Contains(doc, "```go\n"+block+"\n```") {
			return fmt.Errorf("missing Go block:\n%s", block)
		}
	}
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	_, rest, ok := strings.Cut(doc, marker)
	if !ok {
		return fmt.Errorf("missing expected output marker and text block")
	}
	actual, _, ok := strings.Cut(rest, "\n```")
	if !ok {
		return fmt.Errorf("unclosed expected output block")
	}
	got := strings.Split(actual, "\n")
	if len(got) != len(output) {
		return fmt.Errorf("output has %d lines, want %d", len(got), len(output))
	}
	start := strings.Count(strings.Split(doc, marker)[0], "\n") + 3
	for i, want := range output {
		if got[i] != want {
			return fmt.Errorf("docs/go.md:%d: output line %d: got %q, want %q", start+i, i+1, got[i], want)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDocument(t)
	data, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	source := string(data)
	if err := compareGoExample(doc, source); err != nil {
		t.Fatal(err)
	}
	// Given a changed output line, comparison must identify that line.
	_, output, err := markedExamples(source)
	if err != nil {
		t.Fatal(err)
	}
	changed := strings.Replace(doc, "\n"+output[0]+"\n", "\nchanged output\n", 1)
	if err := compareGoExample(changed, source); err == nil || !strings.Contains(err.Error(), "output line 1:") {
		t.Fatalf("changed output diagnostic: %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDocument(t)
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results and bits", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+section+"\n") {
			t.Errorf("missing section %s", section)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("document contains TODO")
	}
	for rust, port := range goPorts {
		name := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(doc, "`"+rust+"`") || !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("missing function mapping %s -> %s", rust, name)
		}
	}
	// Include exported types, which are outside the function map.
	for _, file := range []string{"model.go", "errors.go", "frame.go", "diagram.go"} {
		parsed, err := parser.ParseFile(token.NewFileSet(), file, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		ast.Inspect(parsed, func(node ast.Node) bool {
			if typ, ok := node.(*ast.TypeSpec); ok && typ.Name.IsExported() && !strings.Contains(doc, "`"+typ.Name.Name+"`") {
				t.Errorf("missing type %s", typ.Name.Name)
			}
			return true
		})
	}
}
