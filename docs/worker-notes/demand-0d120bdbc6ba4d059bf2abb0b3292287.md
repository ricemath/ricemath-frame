Implement the Ada crate, value errors, public model types, and strict build configuration.
Write the AUnit checks before the library implementation, following the Rust API.
Add all optional Ada gate steps and the Ada repository rule without changing the plan.
Run focused checks and the full gate; record unavailable Ada tools explicitly.
AUnit tests were written first; gprbuild fails because the library project does not exist yet. GNAT, AUnit, format and proof tools are available; gnatcheck is absent.
