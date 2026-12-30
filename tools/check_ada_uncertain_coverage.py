"""Fail when a C function with an uncertainty form has no Ada overload.

Reads capi/include/ricemath_frame_uncertain.h and ada/src/ricemath_frame-uncertain.ads.
A function that cannot have an Ada form goes in EXEMPT with its reason.
Standard library only. `--self-test` removes each Ada form in turn and checks that the check fails.
"""

import re
import sys
from pathlib import Path

HEADER = Path("capi/include/ricemath_frame_uncertain.h")
SPEC = Path("ada/src/ricemath_frame-uncertain.ads")
BODY = Path("ada/src/ricemath_frame-uncertain.adb")
EXEMPT: dict[str, str] = {}


def c_functions(text: str) -> set[str]:
    """Names of the functions that have a _propagate form in the header."""
    names = re.findall(r"\brm_frame_([a-z0-9_]+?)(?:_f32)?_propagate\(", text)
    return set(names)


def missing(header: str, spec: str, body: str) -> list[str]:
    """Names of the header functions that the Ada package does not bind and declare."""
    declared = {m.lower() for m in re.findall(r"^\s*function\s+(\w+)", spec, re.MULTILINE)}
    bound = set(re.findall(r'External_Name\s*=>\s*"rm_frame_([a-z0-9_]+)_propagate"', body))
    out = []
    for name in sorted(c_functions(header)):
        if name in EXEMPT:
            continue
        if name in bound and name in declared:
            continue
        out.append(name)
    return out


def main() -> int:
    """Run the check, or the self-test with --self-test."""
    header, spec, body = (p.read_text() for p in (HEADER, SPEC, BODY))
    if len(c_functions(header)) < 16:
        print("fewer than 16 functions found in the header")
        return 1
    if "--self-test" in sys.argv:
        for name in sorted(c_functions(header)):
            cut = body.replace(f"rm_frame_{name}_propagate", "removed")
            if name not in missing(header, spec, cut):
                print(f"self-test: removing {name} was not found")
                return 1
        print("ada uncertain coverage self-test: ok")
        return 0
    gone = missing(header, spec, body)
    if gone:
        print("no Ada uncertain form for: " + ", ".join(gone))
        return 1
    print(f"ada uncertain coverage: {len(c_functions(header))} functions ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
