# C library

See [the C API page](../docs/c-api.md) for build instructions and the complete API.

## Number types

Plain functions use `double`; `_f32` uses `float` throughout. For example,
`rm_frame_fef_uniform_f32(-10.0f, 4.0f, out, NULL)` returns status 0 and
`[0, 20, 13.333333, 0, 20, -13.333333]` in six floats.

`_ratio` takes `rm_ratio { int64_t num; int64_t den; }`. For example, amplification
of `{1,3}` with load `{1,1}` and critical load `{3,1}` returns status 0 and exact
`{1,2}`. An exact result outside this pair's range is an error. Other ratio forms
round once to double; a zero denominator is an error.

`rm_frame_fef_uniform_i64(-10, 4, out, NULL)` returns status 0 and six doubles:
`[0, 20, 13.333333333333334, 0, 20, -13.333333333333334]`.
Use `_i64` because C silently converts an `int64_t` to double even above 2^53.
An `int32_t` fits the integer input without loss. Rounded forms reject 2^53 + 1,
including a ratio representing that integer. Exact amplification preserves it.

See [the generated table](../docs/c-number-forms.tsv) for functions with no form and
the reason for each. Variable-length arrays and models need conversion workspace
or a model ABI that their present bindings do not provide. Functions absent from the
plain C binding and forms marked `-` in the shared index receive no new form.
