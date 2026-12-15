package frame

// Version is the version of the ported Rust crate.
const Version = "0.1.2"

// Float is a supported floating-point type, including user-defined types.
type Float interface {
	~float32 | ~float64
}
