I will resolve the retained Java reference comparison failure in the existing lint cleanup.
I will inspect the repository rules and C reference conversions, preserving operation order and API signatures.
I will reproduce the failure with the focused Java check, then run the declared project gate.
The focused Java run stopped because the native library was not built; two double strain arrays have float-suffixed literals matching the reported precision mismatch. Building the native library to reproduce the assertion before editing.
