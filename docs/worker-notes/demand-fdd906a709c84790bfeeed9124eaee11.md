Review inherited thermal/truss implementation and reduce added lines to the enforced 400-line budget.
Preserve exported APIs, fixture replays, error parity, and useful property coverage.
Run focused Go race tests, then tools/gate.sh; leave git writes to the launcher.
Reused frameModel, fixture.Read, numbers parsing, and errorMatches; reduced duplicate replay infrastructure and optional properties. Next: measure formatted line count and run focused tests.
