"""Fail when a function that the scope page marks "in scope" has no _u or _propagate form in the C header.

Reads docs/uncertainty-scope.md and capi/include/ricemath_frame_uncertain.h only.
A function of src/frame3d.rs has the C prefix frame3d_. Standard library only.
Usage: check_uncertain_scope_forms.py [scope_page [header]]
"""

import re
import sys
from pathlib import Path

SCOPE = Path("docs/uncertainty-scope.md")
HEADER = Path("capi/include/ricemath_frame_uncertain.h")
ROW = re.compile(r"^\| `src/([a-z0-9_]+)\.rs` \| `(\w+)` \| (in scope|not in scope) \|", re.MULTILINE)


def in_scope(text: str) -> list[str]:
    """C name stems of the in-scope functions of the scope page."""
    out = []
    for module, name, scope in ROW.findall(text):
        if scope == "in scope":
            out.append(f"frame3d_{name}" if module == "frame3d" else name)
    return out


def missing(scope_text: str, header: str) -> list[str]:
    """In-scope names that have no _u or _propagate form in the header."""
    out = []
    for name in in_scope(scope_text):
        if not re.search(rf"\brm_frame_{re.escape(name)}(?:_f32)?_(?:u|propagate)\(", header):
            out.append(name)
    return out


def main(argv: list[str]) -> int:
    """Run the check."""
    scope = Path(argv[1]) if len(argv) > 1 else SCOPE
    header = Path(argv[2]) if len(argv) > 2 else HEADER
    scope_text, header_text = scope.read_text(), header.read_text()
    names = in_scope(scope_text)
    if len(names) < 17:
        print("fewer than 17 in-scope functions found on the scope page")
        return 1
    gone = missing(scope_text, header_text)
    if gone:
        print("no _u or _propagate form in the C header for: " + ", ".join(gone))
        return 1
    print(f"uncertain scope forms: {len(names)} in-scope functions ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
