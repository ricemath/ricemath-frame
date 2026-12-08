# Worker notes: FRAME-README-FOR-RUST-USERS

Plan: rewrite README.md for crates.io users (intro, Install, Example, guides, tables, Other languages, Citations).
Remove the factory-progress block and publish-state lines. Keep every technical fact.
Add tests/readme_for_users.rs that checks headings, order and forbidden strings.
Keep the README example copy in tests/doc_examples.rs in step. Run the focused tests, then tools/gate.sh.

- Read README.md, AGENTS.md, tests/doc_examples.rs next.
