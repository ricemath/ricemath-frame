Implement the C API documentation and executable example within the seven named task files.
Read the repository plan, provenance and C API contracts before making changes.
Add error-detail smoke checks and compare static/shared example output in the gate.
Verify a deliberate expected-output mismatch fails, restore it, then run the full gate.
The launcher owns commits; record validation and timing here for its commit summary.
The initial example compile failed as expected because the source was absent; added the example, gate comparison and error-detail checks. README has no named small-truss section: reused the existing smoke-test truss and kept its current licence heading.
