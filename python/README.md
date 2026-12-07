# pyrmframe

`pyrmframe` binds the ricemath-frame C library with `ctypes`. It computes linear elastic plane
mechanics: displacements, reactions and member forces of frames and trusses, with no design checks.
Every number comes from the C library inside the wheel, so each result has the bits of the Rust result
in the same precision.

```sh
pip install pyrmframe
```

```python
import pyrmframe

print(pyrmframe.fef_uniform(6.0, 2.0))
```

The package loads the library from `RICEMATH_FRAME_LIB` when it is set, else from `pyrmframe/_lib/`.
Source, documentation and licences: https://github.com/ricemath/ricemath-frame-rust
