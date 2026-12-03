Reduce the existing Go frame solver row to the enforced 400-line budget.
Read the repository plan and source rules before editing.
Preserve the solver behavior and fixture coverage; verify focused tests and the project gate.
Existing row is 696 lines; reducing helper duplication and table-driving tests to meet 400, retaining all fixture replays.
First refactor retains fixture replays; formatting still leaves 567 lines, so further structural reduction is required. Running focused race tests before the next reduction.
- 2026-12-03T05:16:06Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-4bb7d82c4ba24e4f9a72be527c5725ea.md, go/frame_fns.go, go/frame_fns_test.go.
Focused race tests passed: 270 frame rows per type and 26 P-Delta rows per type. Continuing reduction; property ports may be omitted as authorized by the packet.
- 2026-12-03T05:18:36Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/worker-notes/demand-4bb7d82c4ba24e4f9a72be527c5725ea.md, go/frame_fns.go, go/frame_fns_test.go.
Shared internal error unwinding keeps the original reduced-system operations and public error types. Replay-only coverage is now 445 lines; reducing the remaining overhead before the gate.
- 2026-12-03T05:21:07Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-4bb7d82c4ba24e4f9a72be527c5725ea.md, go/frame_fns.go, go/frame_fns_test.go.
Gate reached Go analysis, then hit a read-only staticcheck cache; rerunning with temporary cache paths. Reused replayCase and fixture.Floats; row now 431 lines.
- 2026-12-03T05:24:37Z launcher: no commit for 60 s; 721 s elapsed. Files changed so far: docs/worker-notes/demand-4bb7d82c4ba24e4f9a72be527c5725ea.md, go/frame_fns.go, go/frame_fns_test.go.
- 2026-12-03T05:26:07Z launcher: no commit for 60 s; 811 s elapsed. Files changed so far: docs/worker-notes/demand-4bb7d82c4ba24e4f9a72be527c5725ea.md, go/frame_fns.go, go/frame_fns_test.go.
Final: 385 Go lines; all Go race tests and vet pass. Gate stops only on four required API names rejected by revive; owner decision recorded. Omitted Rust ports: cantilever, portal_equilibrium_and_release, mechanism_and_slice_errors, p_delta::properties.
