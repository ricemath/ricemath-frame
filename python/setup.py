"""Build the C library with cargo and put it inside a platform wheel of pyrmframe."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
LIBRARIES = {"darwin": "libricemath_frame_capi.dylib", "win32": "ricemath_frame_capi.dll"}
LIBRARY = LIBRARIES.get(sys.platform, "libricemath_frame_capi.so")


class BuildWithLibrary(build_py):
    """Run the release build of the C library and copy it into `pyrmframe/_lib/`."""

    def run(self) -> None:
        """Build the Python files, then add the C library to the build copy."""
        super().run()
        manifest = str(ROOT / "Cargo.toml")
        package = ["-p", "ricemath-frame-capi", "--manifest-path", manifest]
        self.spawn(["cargo", "build", "--release", "--locked", *package])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        folder = Path(self.build_lib) / "pyrmframe" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / LIBRARY, folder / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; any Python 3 and no ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
