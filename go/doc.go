// Package frame calculates the mechanics of plane frames and trusses. It is a
// port of the Rust crate ricemath-frame in the same repository.
//
// The package solves linear elastic models. It gives displacements, reactions
// and member forces, element stiffness matrices, fixed-end forces for member
// loads, and section forces and deflections along a member. It makes no design
// checks. Use one consistent set of units. Global X points right and Y up.
// Rotations and moments are positive counterclockwise.
//
// The package is pure Go and uses the standard library only. It needs no cgo
// and no other module.
//
// # Types
//
// [Float] is the type set of float32, float64 and types with either underlying
// type. Models are described by [Truss], [Frame], [Bar], [Member], [Support],
// [NodalLoad], [MemberLoad] and [LinearLoad]. [Release] sets the end moment
// releases of a member. Matrices and small vectors are fixed arrays. Solvers
// write into slices that the caller provides. [WorkLen] gives the size of the
// workspace.
//
// # Errors
//
// Functions return an error. Use [errors.Is] with [ErrInvalidInput],
// [ErrUnstable] or [ErrNoValue] to find the category. Use [errors.As] with
// [InvalidInputError], [UnstableError] or [NoValueError] to read the fields.
//
// # Examples
//
// See the examples of this package for complete programs, and docs/go.md in the
// repository for the full list of functions.
package frame
