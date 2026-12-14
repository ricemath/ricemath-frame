Inspect the existing Ada implementation and its gate steps.
Consolidate the Ada file layout to satisfy the six-file budget while keeping the public API and AUnit coverage.
Run the focused Ada checks and the repository gate, then record the outcome.
The existing layout has 12 counted Ada file units. Consolidation will retain the test fixture pair and generate only the small AUnit driver and test project under target/ada.
Baseline Ada checks passed, including AUnit and SPARK. The consolidated build caught a strict line-length error; format the merged units and rerun focused checks next.
Consolidated compilation, formatting, all 15 SPARK checks and all three AUnit tests pass. Run the relocated Node gate regressions and the full repository gate next.
