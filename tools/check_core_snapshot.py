#!/usr/bin/env python3
"""Check the vendored copy of the shared number crate against its SNAPSHOT list.

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match a regular file; a missing, extra, changed
or linked file fails and the file is named.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of problems (empty when the folder matches SNAPSHOT)."""
    problems = []
    listed = {}
    try:
        with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as fh:
            for line in fh:
                parts = line.rstrip("\n").split(" ", 2)
                if len(parts) == 3 and parts[0] == "file":
                    listed[parts[2]] = parts[1]
    except OSError as err:
        return [f"SNAPSHOT: {err}"]
    for rel, digest in sorted(listed.items()):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            problems.append(f"{rel}: is a link")
        elif not os.path.isfile(path):
            problems.append(f"{rel}: missing")
        else:
            with open(path, "rb") as fh:
                if hashlib.sha256(fh.read()).hexdigest() != digest:
                    problems.append(f"{rel}: changed")
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                if rel not in listed:
                    problems.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT" and rel not in listed:
                problems.append(f"{rel}: extra")
    return problems


def run(folder):
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if not problems:
        print(f"core snapshot ok: {folder}")
    return 1 if problems else 0


def self_test():
    base = os.path.join("target", "core-snapshot-selftest")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    cases = {}
    for case in ("change", "missing", "extra", "link"):
        copy = os.path.join(base, case)
        shutil.copytree(DEFAULT, copy)
        cases[case] = copy
    with open(os.path.join(cases["change"], "src", "measured.rs"), "ab") as fh:
        fh.write(b" ")
    os.remove(os.path.join(cases["missing"], "src", "rules.rs"))
    with open(os.path.join(cases["extra"], "src", "new.rs"), "wb") as fh:
        fh.write(b"x")
    os.remove(os.path.join(cases["link"], "src", "rules.rs"))
    os.symlink("lib.rs", os.path.join(cases["link"], "src", "rules.rs"))
    want = {"change": "src/measured.rs", "missing": "src/rules.rs",
            "extra": "src/new.rs", "link": "src/rules.rs"}
    ok = not check(DEFAULT)
    for case, copy in cases.items():
        found = check(copy)
        if not any(p.startswith(want[case] + ":") for p in found):
            print(f"self-test: case {case} not found: {found}", file=sys.stderr)
            ok = False
    shutil.rmtree(base, ignore_errors=True)
    print("self-test ok" if ok else "self-test FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(run(sys.argv[1] if len(sys.argv) > 1 else DEFAULT))
