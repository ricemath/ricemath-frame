# Gate scope for reviews

- A review that sets SKYBUILD_REVIEW_BASE runs only the gate steps of the languages that changed (tools/gate_scope.py); a failing step makes the whole gate run. The merge gate is unchanged.
