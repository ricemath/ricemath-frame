// Package frame ports the Rust crate ricemath-frame in this repository for linear
// elastic analysis of plane frames and trusses. It provides pure mechanics using
// one consistent set of units. Global X points right, Y up; rotations and moments
// are positive counterclockwise.
package frame

// Version is the version of the ported Rust crate.
const Version = "0.1.1"

// Float is a supported floating-point type, including user-defined types.
type Float interface {
	~float32 | ~float64
}
