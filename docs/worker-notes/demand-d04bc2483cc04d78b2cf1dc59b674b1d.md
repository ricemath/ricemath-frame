Continue the existing MATLAB gateway implementation and resolve the retained gate lint failure.
Read PLAN.md, AGENTS.md and provenance before inspecting the generator and lint checker.
Keep the packet unchanged, preserve acceptance criteria, and limit fixes to authorized task files.
Run focused lint and generator checks, then the declared full gate; record results here.
Reproduced 33 Ruff diagnostics and generated-table drift; added annotations/docstrings and restored scalar adapter generation to match the existing generated C.
Generator Ruff and lint baseline checks pass; full gate encountered recursive temporary-copy failure because temporary files were created inside the checkout. Retry with TMPDIR=/tmp.
