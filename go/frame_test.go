package frame

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-frame-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-frame-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", data)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err, sentinel error
		target        any
		text          string
	}{
		{&InvalidInputError{Name: "l", Reason: "r"}, ErrInvalidInput, new(*InvalidInputError), "invalid input l: r"},
		{&UnstableError{Dof: 4}, ErrUnstable, new(*UnstableError), "unstable: the stiffness matrix is singular at dof 4"},
		{&NoValueError{Reason: "r"}, ErrNoValue, new(*NoValueError), "no value: r"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatalf("Error() = %q", tc.err.Error())
			}
			for _, err := range []error{tc.err, fmt.Errorf("wrapped: %w", tc.err)} {
				for _, target := range []error{ErrInvalidInput, ErrUnstable, ErrNoValue, errors.New("other"), nil} {
					if errors.Is(err, target) != errors.Is(target, tc.sentinel) {
						t.Fatalf("Is(%v, %v)", err, target)
					}
				}
				if !errors.As(err, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
					t.Fatal("As lost type or fields")
				}
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"values.tsv", 2449}, {"values_f32.tsv", 2353}} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", tc.name))
			if err != nil {
				t.Fatal(err)
			}
			columns := strings.Split("function\targs\terror\to\tscale\tk\tx\tmono\tgroup", "\t")
			if !reflect.DeepEqual(table.Columns, columns) || len(table.Rows) != tc.rows {
				t.Fatalf("header or row count: %v, %d", table.Columns, len(table.Rows))
			}
			for i, name := range columns {
				if table.Col(name) != i {
					t.Fatalf("Col(%s)", name)
				}
			}
			if table.Col("missing") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text string
		bad  bool
	}{
		{"# comment\na\tb\n# another\nx\t\n", false},
		{"a\tb\nx\n", true},
		{"a\tb\nx\ty\tz\n", true},
		{"# no header\n", true},
	} {
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err != nil) != tc.bad {
			t.Fatalf("Read(%q): %v", tc.text, err)
		}
		if !tc.bad && table.Rows[0][1] != "" {
			t.Fatal("empty field lost")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("missing file: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field   string
		want    float64
		ok, bad bool
	}{
		{"-", 0, false, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"1.25", 1.25, true, false},
		{"bad", 0, false, true},
		{"", 0, false, true},
	} {
		got, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.bad || ok != tc.ok || (!tc.bad && got != tc.want && !(math.IsNaN(got) && math.IsNaN(tc.want))) {
			t.Fatalf("Float(%q): %v, %v, %v", tc.field, got, ok, err)
		}
	}
	for _, tc := range []struct {
		field, sep string
		want       []float64
		bad        bool
	}{
		{"-", ",", nil, false},
		{"1,2", ",", []float64{1, 2}, false},
		{"1;2", ";", []float64{1, 2}, false},
		{"1,bad", ",", nil, true},
		{"1,-", ",", nil, true},
	} {
		got, err := fixture.Floats(tc.field, tc.sep)
		if (err != nil) != tc.bad || (!tc.bad && !reflect.DeepEqual(got, tc.want)) {
			t.Fatalf("Floats(%q): %v, %v", tc.field, got, err)
		}
	}
}

func TestFrameRecover(t *testing.T) {
	// Given deferred recovery, when a frame operation panics or returns,
	// then only a frameFailure reaches the error setter.
	for _, tc := range []struct {
		name  string
		value any
	}{{"success", nil}, {"frame failure", frameFailure{ErrNoValue}}, {"unexpected panic", "unexpected"}} {
		t.Run(tc.name, func(t *testing.T) {
			var got error
			calls := 0
			var repanic any
			func() {
				defer func() { repanic = recover() }()
				func() {
					defer frameRecover(func(err error) { got = err; calls++ })
					if tc.value != nil {
						panic(tc.value)
					}
				}()
			}()
			if _, failed := tc.value.(frameFailure); failed {
				if calls != 1 || !errors.Is(got, ErrNoValue) || repanic != nil {
					t.Fatalf("failure: calls=%d error=%v panic=%v", calls, got, repanic)
				}
			} else if calls != 0 || got != nil || repanic != tc.value {
				t.Fatalf("completion: calls=%d error=%v panic=%v", calls, got, repanic)
			}
		})
	}
}
