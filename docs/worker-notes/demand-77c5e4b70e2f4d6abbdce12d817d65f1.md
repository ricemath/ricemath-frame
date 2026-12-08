# Worker notes: FRAME-README-FOR-RUST-USERS

Plan: rewrite README.md for crates.io users (intro, Install, Example, guides, tables, Other languages, Citations).
Remove the factory-progress block and publish-state lines. Keep every technical fact.
Add tests/readme_for_users.rs that checks headings, order and forbidden strings.
Keep the README example copy in tests/doc_examples.rs in step. Run the focused tests, then tools/gate.sh.

- Read README.md, AGENTS.md, tests/doc_examples.rs next.
- README rewritten; the 8 language docs all say done/not published, so each status is "complete, not yet published".
- tests/doc_examples.rs: the heading list test and the guide-index split named old headings; updated them (needed to keep the gate green).
- Added tests/readme_for_users.rs (5 tests). Focused tests pass. The first gate run failed on rustfmt; ran cargo fmt.
- Last: tools/gate.sh exit 0, last line GATE GREEN.
- 2026-12-08T13:41:51Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-77c5e4b70e2f4d6abbdce12d817d65f1.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T13:42:51Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-77c5e4b70e2f4d6abbdce12d817d65f1.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T13:43:52Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-77c5e4b70e2f4d6abbdce12d817d65f1.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T13:44:52Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-77c5e4b70e2f4d6abbdce12d817d65f1.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T13:45:52Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-77c5e4b70e2f4d6abbdce12d817d65f1.md, tests/doc_examples.rs, tests/readme_for_users.rs.
