# Assistant function descriptions

`functions.json` describes the plain, exported functions of `pyrmathframe`.
The package resource `pyrmathframe/assistant.json` is a byte-for-byte copy.
Forms are listed only when the Python package exports that name. The Python
uncertainty wrappers use the same function name, so they are not separate forms.

Units follow the library's consistent-unit convention: `F` is the chosen force
unit, `L` the chosen length unit, `rad` radians, and `temperature` a consistent
temperature difference unit. `1` means a pure number. Mixed-unit records and
matrices identify their component units in their meanings. Matrix examples for
the general equation solvers use pure numbers; their mathematical definitions
also permit dimensionally consistent systems of other quantities.

The descriptions use `docs/pages/functions.md`, the method sections linked in
`docs/bibliography/functions.toml`, and the corresponding specifications.
`source: derivation` refers to those repository method derivations; it does not
claim that an external source was read. `source: definition` identifies a
definition in the same register. The README notice is retained in every entry.

Examples use illustrative model inputs, not reference fixtures. The checker
executes them to generate results. Solver examples record the named lists that
the binding fills, and the P-Delta example also records its iteration count.
The original arguments stay unchanged during verification. The Python binding
uses flat output lists for member end forces.

Run with the compiled C library, from the repository root:

```sh
export PYTHONPATH=python
export RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so"
python3 tools/check_assistant.py pyrmathframe --write
python3 tools/check_assistant.py pyrmathframe --self-test
python3 tools/check_assistant.py pyrmathframe
```

`questions.tsv` keeps natural-language regression questions. Improve descriptions
and aliases when a question misses its intended function in the first three
results. The gate runs the checker and its fault-injection self-test.
