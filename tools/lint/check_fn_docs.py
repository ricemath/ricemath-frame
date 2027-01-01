"""Require standard rustdoc sections on public functions under src/**/*.rs.

An optional repository root supports isolated acceptance checks; the default is
this checkout. Comments and literals are masked before looking for function items.
"""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b")
TOKEN = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(\#*)".*?"\1|"(?:\\.|[^"\\])*"|'
    r"'(?:\\.|[^'\\\n])'",
    re.DOTALL,
)


def mask(text: str) -> str:
    """Replace comments and literals with spaces, preserving offsets and lines."""
    chunks = []
    position = 0
    while match := TOKEN.search(text, position):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(text):
                if text.startswith("/*", end):
                    depth += 1
                    end += 2
                elif text.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        chunks.append(text[position : match.start()])
        hidden = re.sub(r"[^\n]", " ", text[match.start() : end])
        if match.group().startswith("///") and not match.group().startswith("////"):
            hidden = "///" + hidden[3:]
        chunks.append(hidden)
        position = end
    chunks.append(text[position:])
    return "".join(chunks)


def documentation(text: str, code: str, start: int) -> list[str]:
    """Collect the preceding /// block across whitespace and outer attributes."""
    lines = []
    depth = 0
    for original, masked in reversed(
        list(zip(text[:start].splitlines(), code[:start].splitlines(), strict=True))
    ):
        stripped = original.lstrip()
        if not depth and masked.lstrip().startswith("///"):
            lines.append(stripped[3:].strip())
            continue
        depth += masked.count("]") - masked.count("[")
        if depth or not masked.strip() or masked.lstrip().startswith("#["):
            continue
        break
    return list(reversed(lines))


def headings(lines: list[str]) -> set[str]:
    """Collect exact top-level headings outside fenced examples."""
    found = set()
    fence = ""
    for line in lines:
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence:
            found.add(line)
    return found


def check(root: Path) -> list[str]:
    """Report each public function with missing sections in deterministic order."""
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms derive their documentation from the plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        text = path.read_text(encoding="utf-8")
        code = mask(text)
        for match in FUNCTION.finditer(code):
            signature = re.split(r"[;{]", code[match.end() :], maxsplit=1)[0]
            required = ["# Usage", "# Examples", "# See also"]
            if re.search(r"\)\s*->\s*(?:\w+\s*::\s*)*Result\b", signature):
                required.append("# Errors")
            present = headings(documentation(text, code, match.start()))
            missing = [section for section in required if section not in present]
            if missing:
                line = text.count("\n", 0, match.start()) + 1
                name = path.relative_to(root).as_posix()
                faults.append(f"{name}:{line}: {match[1]}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check the repository and return a failing status for any missing section."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", type=Path, default=ROOT)
    root = parser.parse_args().root
    if not (root / "src").is_dir():
        parser.error(f"source directory does not exist: {root / 'src'}")
    faults = check(root)
    for fault in faults:
        print(fault)
    if not faults:
        print("check_fn_docs: public function sections OK")
    return int(bool(faults))


if __name__ == "__main__":
    raise SystemExit(main())
