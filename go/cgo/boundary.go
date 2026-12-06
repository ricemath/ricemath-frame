//go:build cgo

package framecgo

import "unsafe"

// pointer supplies a non-null boundary pointer even for an empty caller slice.
func pointer[T any](s []T) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&s[0])
}

// elemSize returns the byte size of T.
func elemSize[T any]() uintptr {
	return unsafe.Sizeof(*new(T))
}

// address returns p as a boundary pointer.
func address[T any](p *T) unsafe.Pointer {
	return unsafe.Pointer(p)
}
