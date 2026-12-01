# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the input rules of each function, route O (mpmath at 60 digits: closed forms, and the stiffness equations solved by mpmath LU) and route S (an independent calculation at 100 digits: flexibility-based element matrices and `atan2`, closed released forms, `mpmath.quad`, textbook point-load forms, reversed node numbers and reactions from the element end forces). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs, and the plain forms that the fixtures must reject. It sets the tolerance factor `k` of each call. It is not code under test. |
| `gen_fixtures.py` | The grids (test numbers, not data of a standard). Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. Route X is numpy and scipy in float64. It stops when routes O and S differ, when the mirror does not give a finite value where the oracle does, or when the oracle and the mirror disagree on a mechanism (f32 structures whose mirror pivot fails are left out and listed in the header). |

Run from the repository root (about 5 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
