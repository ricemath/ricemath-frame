Port the thermal and truss functions to the existing Ada generic library.
Read the plan, provenance, Rust definitions, and Ada test structure first.
Write failing Ada tests, preserve the Rust checks and arithmetic, and replay fixtures.
Keep the change within the row limit and run tools/gate.sh before handing it in.
Read existing frame solver, model checks, fixture reader, and Rust thermal/truss APIs; the truss scope includes imposed strains, so the 400-line cap may require a continuation.
Added thermal fixture replay and dual-precision thermal/recovery property tests first. Preparing the shared axial recovery boundary; solver and full truss replay will need continuation under the line cap.
