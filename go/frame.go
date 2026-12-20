package frame

// Version is the version of the ported Rust crate.
const Version = "0.2.0"

// Float is a supported floating-point type, including user-defined types.
type Float interface {
	~float32 | ~float64
}
