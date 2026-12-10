package frame

import (
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
}

func markedExamples(source string) (code, output []string, err error) {
	for _, marked := range strings.Split(source, "// docs:start")[1:] {
		body, rest, ok := strings.Cut(marked, "// docs:end")
		if !ok {
			return nil, nil, fmt.Errorf("missing docs:end")
		}
		code = append(code, strings.TrimSpace(strings.ReplaceAll(body, "\n\t", "\n")))
		_, rest, ok = strings.Cut(rest, "// Output:\n")
		if !ok {
			return nil, nil, fmt.Errorf("missing Output after docs:end")
		}
		for _, line := range strings.Split(rest, "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "//") {
				break
			}
			output = append(output, strings.TrimPrefix(line, "// "))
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
	if compareErr := compareGoExample(doc, source); compareErr != nil {
		t.Fatal(compareErr)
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
}

var readmeSections = []string{"Install", "Example", "Functions", "Errors", "Accuracy", "Versions", "Documentation", "Licence"}

func readGoFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	doc := readGoFile(t, "README.md")
	if !strings.HasPrefix(doc, "# frame\n\n[![Go Reference](https://pkg.go.dev/badge/ricemath.com/frame.svg)](https://pkg.go.dev/ricemath.com/frame)\n") {
		t.Error("README.md must start with the title and the Go Reference badge")
	}
	pos := 0
	for _, section := range readmeSections {
		index := strings.Index(doc[pos:], "\n## "+section+"\n")
		if index < 0 {
			t.Fatalf("section %q is missing or out of order", section)
		}
		pos += index + 1
	}
}

// compareReadmeExample checks the Go block and the text block of the README against example_test.go.
func compareReadmeExample(doc, source string) error {
	code, _, err := markedExamples(source)
	if err != nil {
		return err
	}
	_, afterOutput, ok := strings.Cut(strings.SplitN(source, "// docs:end", 2)[1], "// Output:\n")
	if !ok {
		return fmt.Errorf("missing Output after the first docs:end")
	}
	var want []string
	for _, line := range strings.Split(afterOutput, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "//") {
			break
		}
		want = append(want, strings.TrimPrefix(line, "// "))
	}
	_, rest, ok := strings.Cut(doc, "\n```go\n")
	if !ok {
		return fmt.Errorf("README.md has no go block")
	}
	block, rest, ok := strings.Cut(rest, "\n```\n")
	if !ok {
		return fmt.Errorf("README.md go block is not closed")
	}
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok || !strings.HasSuffix(block, "\n}") || !strings.HasPrefix(block, "package main\n") {
		return fmt.Errorf("README.md go block must be package main with func main")
	}
	body = strings.TrimSuffix(body, "\n}")
	body = strings.TrimSpace(strings.ReplaceAll(body, "\n\t", "\n"))
	if body != code[0] {
		return fmt.Errorf("README.md go block differs from the first example:\n%s", body)
	}
	_, rest, ok = strings.Cut(rest, "```text\n")
	if !ok {
		return fmt.Errorf("README.md has no text block after the go block")
	}
	actual, _, ok := strings.Cut(rest, "\n```")
	if !ok {
		return fmt.Errorf("README.md text block is not closed")
	}
	start := strings.Count(doc[:strings.Index(doc, "```text\n")], "\n") + 2
	got := strings.Split(actual, "\n")
	if len(got) != len(want) {
		return fmt.Errorf("README.md:%d: output has %d lines, want %d", start, len(got), len(want))
	}
	for i := range want {
		if got[i] != want[i] {
			return fmt.Errorf("README.md:%d: output line %d: got %q, want %q", start+i, i+1, got[i], want[i])
		}
	}
	return nil
}

func TestReadmeHoldsTheExample(t *testing.T) {
	doc := readGoFile(t, "README.md")
	source := readGoFile(t, "example_test.go")
	if err := compareReadmeExample(doc, source); err != nil {
		t.Fatal(err)
	}
	// Given a changed output line, the comparison names the line.
	changed := strings.Replace(doc, "local stiffness row 0: [", "changed output: [", 1)
	err := compareReadmeExample(changed, source)
	if err == nil || !strings.Contains(err.Error(), "README.md:") || !strings.Contains(err.Error(), "output line 1:") {
		t.Fatalf("changed output diagnostic: %v", err)
	}
}

func TestDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md", "CHANGELOG.md"} {
		for _, match := range link.FindAllStringSubmatch(readGoFile(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q must be relative inside go/ or start with https://", name, target)
				continue
			}
			target, _, _ = strings.Cut(target, "#")
			if _, err := os.Stat(filepath.FromSlash(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	doc := readGoFile(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if match == nil {
		t.Fatal("CHANGELOG.md has no version entry")
	}
	if match[1] != Version {
		t.Errorf("top version %q, want %q", match[1], Version)
	}
	if !strings.Contains(doc, "`go/v<version>`") {
		t.Error("CHANGELOG.md must name the tag form go/v<version>")
	}
}

func TestNoReplaceLine(t *testing.T) {
	replace := regexp.MustCompile(`replace\s+ricemath\.com/frame`)
	oldPath := "github.com/ricemath/" + "ricemath-frame-rust/go"
	err := filepath.WalkDir(".", func(path string, entry os.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		if entry.IsDir() {
			if path == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		data, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		if replace.Match(data) || strings.Contains(string(data), oldPath) {
			t.Errorf("%s names a replace line or the old module path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
