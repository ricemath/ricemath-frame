I will inspect the gate and lint checker under the task's allowed paths.
I will split plain check commands joined with `&&` and fix only reported lint faults.
I will verify fault detection and a green gate, then record outcomes.
The lint checker passed before edits; only tools/gate.sh had the faulty plain `&&` chain.
I split the lint check and self-test into separate commands; no other plain check chain needed splitting.
The temporary noqa fault made the gate exit nonzero at lint standard v1, then I removed it.
The full gate now ends with GATE GREEN; checker and self-test both exit 0.
