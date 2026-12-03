Reduce the existing Go frame solver row to the enforced 400-line budget.
Read the repository plan and source rules before editing.
Preserve the solver behavior and fixture coverage; verify focused tests and the project gate.
Existing row is 696 lines; reducing helper duplication and table-driving tests to meet 400, retaining all fixture replays.
First refactor retains fixture replays; formatting still leaves 567 lines, so further structural reduction is required. Running focused race tests before the next reduction.
