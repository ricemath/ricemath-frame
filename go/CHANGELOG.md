# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.2.0]

- Match the Rust crate version for the `frame3d::Section3` API change; the Go API is unchanged.

## [0.1.1]

First Go release.

- Frame and truss stiffness: `LocalStiffness`, `GlobalStiffness`, `TrussGlobalStiffness`, `LocalGeometricStiffness`, `GlobalGeometricStiffness`.
- Fixed-end loads: `FefUniform`, `FefPartialUniform`, `FefPoint`, `FefCouple`, `FefThermal`, `FefLinear`, `FefAxialUniform`, `FefAxialPoint`.
- Solvers: `Solve`, `SolveWithAxial`, `SolvePDelta`, `SolvePrescribed`, `TrussSolve`, `TrussSolveImposed`, `LdltSolve`.
- Member and bar forces: `MemberEndForces`, `BarForces`, `BarForcesImposed`.
- Releases and springs: `ReleasedLocalStiffness`, `ReleasedFixedEnd`, `SpringLocalStiffness`, `SpringFixedEnd`, `TimoshenkoLocalStiffness`, `TimoshenkoGlobalStiffness`.
- Section diagrams: `SectionForces`, `SectionDeflection`, `SectionForcesPoint`, `SectionForcesLinear`, `SectionForcesCouple`, `SectionDeflectionPoint`, `SectionDeflectionCouple`, `SectionDeflectionLinear`.
- Helpers: `LocalLoad`, `ProjectedLoad`, `CheckSlices`, `WorkLen`.
