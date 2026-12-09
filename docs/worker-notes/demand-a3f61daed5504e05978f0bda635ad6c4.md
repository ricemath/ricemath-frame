# Notes: npm workflow check
- npm.yml exists. tools/check_npm_workflow.py is 216 lines (limit 150).
- Plan: cut the checker to 150 lines or less; reuse check_action_pins for pins.
- actionlint is not installed on this machine: report it if so.
- Cut checker to 131 lines, reused check_action_pins; self-test and real file pass. Next: gate.
