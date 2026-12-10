//go:build cgo && ricemath_capi

package framecgo

// pointer supplies a non-null typed pointer even for an empty caller slice.
func pointer[T any](s []T) *T {
	if len(s) == 0 {
		return new(T)
	}
	return &s[0]
}

// scalars selects the concrete scalar slice used by each public C wrapper.
func scalars[T, S any](s []T) *S {
	v, ok := any(s).([]S)
	if !ok {
		panic("unsupported boundary scalar type")
	}
	return pointer(v)
}

// output selects the first scalar of a supported fixed result without reinterpreting memory.
func output[T, R any](out *R) *T {
	switch p := any(out).(type) {
	case *[2]T:
		return &p[0]
	case *[3]T:
		return &p[0]
	case *[6]T:
		return &p[0]
	case *[4][4]T:
		return &p[0][0]
	case *[6][6]T:
		return &p[0][0]
	default:
		panic("unsupported boundary result shape")
	}
}

// modelScalars selects scalar or member-force storage without reinterpreting memory.
func modelScalars[T, S any](out []T) *S {
	switch s := any(out).(type) {
	case []S:
		return pointer(s)
	case [][6]S:
		return &pointer(s)[0]
	default:
		panic("unsupported boundary model output")
	}
}
