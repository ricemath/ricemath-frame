# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (route O at 60 digits, route S at 100 digits), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (tolerance factors); matrix products and `numpy.linalg.solve` for route X |
| scipy | 1.18.1 | BSD-3-Clause | documentation | `scipy.integrate.quad` for route X of the load integrals and the section forces |
| Microsoft Office Add-ins and Excel custom functions documentation (public, Microsoft Learn) | - | public documentation; no text or sample code copied | interoperability facts only | manifest fields, custom-function metadata, runtime behaviour; Owner-approved 2026-12-04; reviewed from existing knowledge without network access |
| Python standard library | 3.14.4 | PSF | documentation | the generator and the gate checks |
| McGuire, Gallagher and Ziemian, Matrix Structural Analysis (any edition) | - | copyright | not read | named by the plan row; the general method as recalled (`read: none`) |
| PyNite | - | MIT | not read | named by the plan row; not read, not run, not ported |
| anaStruct, pycba | - | LGPL-3.0, AGPL-3.0 | never | excluded by the plan audit of 2026-11-21 |
| AISC 360, ACI 318, Eurocodes, ASCE 7, ISO | - | copyright | never | design codes: not in this crate (owner decision D13) |
<!-- parts -->

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4, the oracle environment of the owner).
The generator calls these packages for values. Their source code was not read.

The Rust code is written new from the mathematics: the Euler-Bernoulli element matrices, the rotation
to global axes, static condensation, the Hermite shape functions and Gauss-Legendre quadrature, the LDL^T
factorisation. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any frame or truss analysis
library, or any GPL, LGPL or AGPL library, while writing this repository, and did not read any design
standard. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Citations

Each method of the crate and the source that names it. The column Read says if an author read the source: `direct`, `via` or `none`. In this repository every row is `none`: no source text was read, and no locator (equation, page, section, table) was read, so each locator is `missing`.

| Method | Source | Locator | Read |
|---|---|---|---|
| Direct stiffness method, beam and truss element matrices, rotation to global axes | McGuire, Gallagher and Ziemian, *Matrix Structural Analysis* | missing | none |
| Hermite work-equivalent loads and interpolation | McGuire, Gallagher and Ziemian, *Matrix Structural Analysis* | missing | none |
| Rotation and projected-load geometry | McGuire, Gallagher and Ziemian, *Matrix Structural Analysis* | missing | none |
| Restrained thermal strain and curvature | McGuire, Gallagher and Ziemian, *Matrix Structural Analysis* | missing | none |
| Static condensation of hinges, LDLᵀ factorization | general method, written new from the mathematics | missing | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
