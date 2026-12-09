# Notes: npm workflow check
- npm.yml exists. tools/check_npm_workflow.py is 216 lines (limit 150).
- Plan: cut the checker to 150 lines or less; reuse check_action_pins for pins.
- actionlint is not installed on this machine: report it if so.
- Cut checker to 131 lines, reused check_action_pins; self-test and real file pass. Next: gate.
- 2026-12-09T04:27:11Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-a3f61daed5504e05978f0bda635ad6c4.md, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:28:12Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-a3f61daed5504e05978f0bda635ad6c4.md, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:29:13Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-a3f61daed5504e05978f0bda635ad6c4.md, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:30:13Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-a3f61daed5504e05978f0bda635ad6c4.md, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:31:14Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-a3f61daed5504e05978f0bda635ad6c4.md, tools/check_npm_workflow.py, tools/gate.sh.
