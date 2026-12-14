Implement the C archive workflow and documentation within the authorized file set.
Read repository rules and existing workflows before choosing packaging details.
Start with Rust workflow checks, then add native smoke checks and checksum verification.
Run focused tests and the declared gate offline; do not publish or change git metadata.
Read the gate and existing workflows; use current macOS runners because the gate explicitly rejects retired macos-14. Added the failing Rust contract tests first.
