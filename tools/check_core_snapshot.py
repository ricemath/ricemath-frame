"""Check the vendored copy of the shared number crate against its SNAPSHOT list.

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match a regular file; a missing, extra, changed
or linked file fails and the file is named.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")
SCRATCH = Path("target/core-snapshot-selftest")


def read_list(folder: Path) -> dict[str, str]:
    """Read the `path -> sha256` pairs of the SNAPSHOT file."""
    listed = {}
    for line in (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def check_listed(folder: Path, listed: dict[str, str]) -> list[str]:
    """Problems of the listed files: missing, linked or changed."""
    problems = []
    for rel, digest in sorted(listed.items()):
        path = folder / rel
        if path.is_symlink():
            problems.append(f"{rel}: is a link")
        elif not path.is_file():
            problems.append(f"{rel}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    return problems


def check_extra(folder: Path, listed: dict[str, str]) -> list[str]:
    """Problems of the files that SNAPSHOT does not list."""
    problems = []
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if rel == "SNAPSHOT" or rel in listed or (full.is_dir() and not full.is_symlink()):
            continue
        problems.append(f"{rel}: is a link" if full.is_symlink() else f"{rel}: extra")
    return problems


def check(folder: Path) -> list[str]:
    """All problems of a folder (empty when it matches SNAPSHOT)."""
    try:
        listed = read_list(folder)
    except OSError as err:
        return [f"SNAPSHOT: {err}"]
    return check_listed(folder, listed) + check_extra(folder, listed)


def run(folder: Path) -> int:
    """Print the problems; the exit code is 1 when there is one."""
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    if not problems:
        print(f"core snapshot ok: {folder}")
    return 1 if problems else 0


def self_test() -> int:
    """Each kind of change, made in a copy below target/, must be found and named."""
    shutil.rmtree(SCRATCH, ignore_errors=True)
    want = {
        "change": "src/measured.rs",
        "missing": "src/rules.rs",
        "extra": "src/new.rs",
        "link": "src/rules.rs",
    }
    for case in want:
        shutil.copytree(DEFAULT, SCRATCH / case)
    with (SCRATCH / "change/src/measured.rs").open("ab") as fh:
        fh.write(b" ")
    (SCRATCH / "missing/src/rules.rs").unlink()
    (SCRATCH / "extra/src/new.rs").write_bytes(b"x")
    (SCRATCH / "link/src/rules.rs").unlink()
    (SCRATCH / "link/src/rules.rs").symlink_to("lib.rs")
    ok = not check(DEFAULT)
    for case, name in want.items():
        found = check(SCRATCH / case)
        if not any(p.startswith(name + ":") for p in found):
            print(f"self-test: case {case} not found: {found}", file=sys.stderr)
            ok = False
    shutil.rmtree(SCRATCH, ignore_errors=True)
    print("self-test ok" if ok else "self-test FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(run(Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT))
