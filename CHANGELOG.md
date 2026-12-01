# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt` and `hypot`), `Error` with the input checks,
  the model types `Bar`, `Member`, `Release`, `Support`, `NodalLoad`, `MemberLoad`, `Truss`, `Frame`
  with `check`, `check_slices`, `work_len`, and the dense LDL^T solver `linalg::ldlt_solve`.
- `element`: `frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness`, with unit tests
  and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 18 functions; fixtures for all 21 functions from an mpmath oracle
  with an independent second route; fixture and spec checks in the gate.
- Pure mechanics: no design check and no content of any standard.
