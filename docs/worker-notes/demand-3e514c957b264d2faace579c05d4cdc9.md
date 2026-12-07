# Worker notes
- Task: kill/record 3 MISSED mutants in src/float.rs f32_from_f64 (| to ^).
- Plan: check whether each is equivalent (disjoint bits), document in docs/mutants/4-float.md, add boundary tests in tests/mutants_4_float.rs if public API reaches it.
- Wrote tests/mutants_4_float.rs and docs/mutants/4-float.md (all 3 equivalent: disjoint bits). Running tests + cargo mutants.
