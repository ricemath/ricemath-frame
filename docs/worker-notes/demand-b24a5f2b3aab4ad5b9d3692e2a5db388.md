Repair the author post-check line budget for the MATLAB documentation/package row.
Read the repository plan and provenance, then inspect the existing implementation.
Preserve behavior while reducing MATLAB/package code to at most 400 lines.
Run focused checks and the declared gate; record results here.
Focused Octave documentation and package tests passed; shortened documentation prose while retaining the complete API and checked example.
Reduced deliverable total from 415 to 391 lines; gate reached Go lint but default staticcheck cache is read-only. Rerun with a temporary XDG cache.
Temporary cache resolved Go lint; MATLAB lint and documentation/package tests passed in the gate, with remaining gate checks running.
