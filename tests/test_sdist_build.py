"""Regression checks for source package licensing and workflow invocation."""

import asyncio
import os
import shutil
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LICENSES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


async def run_sdist(script: Path, output: Path, env: dict[str, str]) -> tuple[int, str]:
    """Run the source package wrapper and capture its exit status and diagnostics."""
    process = await asyncio.create_subprocess_exec(
        "/bin/bash",
        str(script),
        str(output),
        cwd=ROOT,
        env=env,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    _, stderr = await process.communicate()
    return process.returncode or 0, stderr.decode()


def test_build_sdist_keeps_each_root_license_once_and_restores_copies(tmp_path: Path) -> None:
    """Build archive with Python copies present, then check root files and restoration."""
    python_dir = ROOT / "python"
    existed = {name: (python_dir / name).exists() for name in LICENSES}
    for name in LICENSES:
        (python_dir / name).write_bytes((ROOT / name).read_bytes())
    originals = {name: (python_dir / name).read_bytes() for name in LICENSES}
    output = tmp_path / "sdist"
    env = os.environ.copy()
    env["MATURIN"] = shutil.which("maturin") or "maturin"
    script = ROOT / "tools/python/build_sdist.sh"
    returncode, stderr = asyncio.run(run_sdist(script, output, env))
    try:
        assert returncode == 0, stderr
        assert {name: (python_dir / name).read_bytes() for name in LICENSES} == originals
        archives = list(output.glob("*.tar.gz"))
        assert len(archives) == 1
        with tarfile.open(archives[0]) as archive:
            members = archive.getnames()
            root = members[0].split("/", 1)[0]
            for name in LICENSES:
                matches = [member for member in members if member == f"{root}/{name}"]
                assert len(matches) == 1
    finally:
        for name in LICENSES:
            if not existed[name]:
                (python_dir / name).unlink(missing_ok=True)


def test_workflow_source_package_uses_wrapper() -> None:
    """Check source package job uses shared wrapper."""
    workflow = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    sdist_job = workflow.split("\n  sdist:\n", 1)[1].split("\n  publish:", 1)[0]
    assert "tools/python/build_sdist.sh" in sdist_job
    assert "maturin sdist" not in sdist_job


def test_no_workflow_runs_maturin_sdist_directly() -> None:
    """Reject direct maturin source package commands in workflows."""
    for path in (ROOT / ".github/workflows").glob("*.yml"):
        assert "maturin sdist" not in path.read_text(encoding="utf-8"), path
