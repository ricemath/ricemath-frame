# pyrmathframe wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels with maturin.

| Operating system | CPU | Wheel platform tag | Python tag |
| --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `manylinux_2_28_x86_64` | `cp311-abi3` |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `manylinux_2_28_aarch64` | `cp311-abi3` |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` |

The `*` in a macOS tag is a version number.
The workflow and `pyproject.toml` set no minimum macOS version.
The manylinux wheels need glibc 2.28 or later. The musllinux wheels need musl 1.2 or later.

The workflow installs each wheel, except the musllinux wheels, and runs the replay tests.
The musllinux wheels are built for the musl target, and a step of the workflow fails when one of their shared objects needs `libc.so.6` or `ld-linux`.

## What is inside a wheel

- The compiled pyo3 module `pyrmathframe._native_pyo3`.
- The C library of the Rust core, in `pyrmathframe/_lib/`.
- The Python code of the package, which includes the `ctypes` layer.
- The type stub `__init__.pyi` and the marker file `py.typed`.

## Runtime dependencies

The package has no runtime dependency on another Python package.

## Source distribution

The workflow builds wheels only. It builds no source distribution.
To build from source, use a copy of the repository. See [Install pyrmathframe](python-install.md).

## How the wheels are made

The workflow starts on a tag `v*`, or when a person starts it by hand.
The workflow keeps the wheels as workflow artifacts. It has no step that uploads them to PyPI.
