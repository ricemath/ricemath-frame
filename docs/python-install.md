# Install pyrmathframe

## Install with pip

```sh
pip install pyrmathframe
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels are `cp311-abi3` wheels. One wheel for a platform works with Python 3.11 and later.
The package has no runtime dependency on another Python package.
The [wheel notes](python-wheels.md) give the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathframe
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathframe
```

## Check the install

This code calculates the fixed-end forces of a uniform load of −10 on a member of length 4.

```python
import pyrmathframe

print(pyrmathframe.fef_uniform(-10.0, 4.0))
```

Output:

```text
(0.0, 20.0, 13.333333333333334, 0.0, 20.0, -13.333333333333334)
```

## Build from source

Build from source when no wheel matches your platform.
You need a copy of the [repository](https://github.com/ricemath/ricemath-frame).
You need the `stable` Rust toolchain, which `rust-toolchain.toml` names.
You also need maturin 1.9 or later, but earlier than 2.

Run these commands from the root of the repository:

```sh
cargo build --locked --release -p ricemath-frame-capi
mkdir -p python/pyrmathframe/_lib
cp target/release/libricemath_frame_capi.so python/pyrmathframe/_lib/
cd python
maturin build --release --locked --out ../target/wheels
```

On macOS, copy `libricemath_frame_capi.dylib`. On Windows, copy `ricemath_frame_capi.dll`.

Then install the wheel from the `python` folder. Use the file name that maturin wrote.

```sh
python -m pip install ../target/wheels/pyrmathframe-*.whl
```

PowerShell does not expand `*`. On Windows, type the full file name.

## Use a C library that you built

Set the environment variable `RICEMATH_FRAME_LIB` to the full path of the C library file.

```sh
export RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so"
```

The package selects the library file as follows:

1. If `RICEMATH_FRAME_LIB` is set, the package uses only that path.
2. If not, it uses the file in `pyrmathframe/_lib/` of the installed package.
3. If that file does not exist, it uses `target/release/` of a repository copy.

When the selected file does not exist, `import pyrmathframe` raises `LibraryNotFoundError`.
This class derives from `OSError`. The message has this form:

```text
library not found: RICEMATH_FRAME_LIB=None, installed '<file>', default '<file>'
```

## Uninstall

```sh
pip uninstall pyrmathframe
```
