// Package framecgo calls the Rust mechanics library through its C API.
// The pure Go package frame is the default; this optional package requires cgo
// and target/release/libricemath_frame_capi.a built with the std feature.
// It covers element stiffness, releases, loads, sections, LDLT, workspace counts,
// model checks, linear solves and force recovery, in float64 and float32 (F32).
// Models use frame.Truss and frame.Frame; checks are TrussCheck and FrameCheck.
// The C header has no callbacks. Functions available only in pure Go are
// CheckSlices, LocalGeometricStiffness, GlobalGeometricStiffness,
// TimoshenkoLocalStiffness, TimoshenkoGlobalStiffness, SpringLocalStiffness,
// SpringFixedEnd, SolveWithAxial, SolvePDelta, SolvePrescribed,
// TrussSolveImposed, BarForcesImposed, SectionForcesPoint, SectionForcesLinear,
// SectionForcesCouple, SectionDeflectionPoint, SectionDeflectionCouple and
// SectionDeflectionLinear.
package framecgo
