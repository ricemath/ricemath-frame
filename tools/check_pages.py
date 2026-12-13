"""Check the plain-language pages of the repository. Use --self-test to test the checker."""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-frame/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
_UC = " (under construction)"
_ITEMS = (
    "Rust|README.md,Go|go/README.md,Python|python/README.md,"
    "JavaScript and TypeScript|wasm/js/README.md,C|docs/c-api.md,R" + _UC + "|#r,Perl|docs/perl.md,"
    "Java"
    + _UC
    + "|#java,Ada"
    + _UC
    + "|#ada,Kotlin"
    + _UC
    + "|#kotlin,Fortran"
    + _UC
    + "|#fortran,"
    "MATLAB and Octave|docs/matlab.md,C# and .NET" + _UC + "|#csharp,Excel|docs/excel.md,"
    "PHP" + _UC + "|#php,Swift" + _UC + "|#swift,Visual Basic" + _UC + "|#vb"
)


def _link(item: str) -> str:
    name, target = item.split("|")
    url = UC + target[1:] if target.startswith("#") else BASE + target
    return f"[{name}]({url})"


LANGUAGES = "**Languages:** " + " | ".join(_link(i) for i in _ITEMS.split(","))
MARKER = "<!-- user-page -->"
LICENCE = (
    "[MIT licence](" + BASE + "LICENSE-MIT) or the [Apache Licence 2.0](" + BASE + "LICENSE-APACHE)"
)
HOME = "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library."
FOOTER = [
    "---",
    HOME,
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the " + LICENCE + ", at your option.",
    MARKER,
]
BANNED = (
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap"
).split("|")
PLAIN = "**In plain words:**"
TECH = "## Technical notes"
SPECIAL = ("functions.md", "under-construction.md")
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(root: Path) -> list[str]:
    """Return the public function names that the crate root re-exports."""
    text = (root / "src/lib.rs").read_text()
    names: list[str] = []
    for body in re.findall(r"^pub use [\w:]+::\{?([^;]*?)\}?;", text, re.MULTILINE):
        names += [n.strip() for n in body.split(",") if re.fullmatch(r"[a-z][a-z0-9_]*", n.strip())]
    return names


def header_name(line: str) -> str:
    """Return the normalized first word of a header line."""
    words = line.lstrip("# ").replace("`", "").split("(")[0].split()
    return norm(words[0]) if words else ""


def read_sections(text: str) -> dict[str, str]:
    """Map each ### header to its In plain words line ("" if there is none)."""
    out: dict[str, str] = {}
    cur = None
    for line in text.splitlines():
        if line.startswith("### "):
            cur = header_name(line)
            out[cur] = ""
        elif line.startswith("#"):
            cur = None
        elif cur and line.startswith(PLAIN) and len(line) > len(PLAIN) + 1:
            out[cur] = line
    return out


def check_functions_page(root: Path, funcs: list[str]) -> list[str]:
    """Each function has a ### header and an In plain words paragraph."""
    path = root / "docs/pages/functions.md"
    if not path.exists():
        return ["docs/pages/functions.md: missing"]
    sections = read_sections(path.read_text())
    faults = []
    for f in funcs:
        if norm(f) not in sections:
            faults.append(f"docs/pages/functions.md: no ### header for {f}")
        elif not sections[norm(f)]:
            faults.append(f"docs/pages/functions.md: no In plain words paragraph for {f}")
    return faults


def check_page(rel: str, text: str, funcs: list[str], plain: dict[str, str]) -> list[str]:
    """Check one page that has the user-page line."""
    lines = text.splitlines()
    if MARKER not in lines:
        return []
    head = text.split(TECH, maxsplit=1)[0]
    faults = []
    if LANGUAGES not in lines:
        faults.append(f"{rel}: Languages line missing or changed")
    faults += [f"{rel}: footer text missing: {x[:40]}" for x in FOOTER if x not in lines]
    special = Path(rel).name in SPECIAL
    if not special and "## Release notes" not in lines:
        faults.append(f"{rel}: ## Release notes missing")
    faults += [f"{rel}: banned text: {b}" for b in BANNED if b in head]
    if special:
        return faults
    left_out: set[str] = set()
    for line in lines:
        if line.startswith("Not in this language:"):
            left_out |= {norm(n.strip(" `.")) for n in line.split(":", 1)[1].split(",")}
    headers = {header_name(line) for line in lines if line.startswith("#")}
    for f in funcs:
        n = norm(f)
        has = n in headers or "new" + n in headers
        if not has and n not in left_out:
            faults.append(
                f"{rel}: function {f} is not documented and not named in Not in this language"
            )
        elif has and plain.get(n) and plain[n] not in lines:
            faults.append(f"{rel}: In plain words paragraph of {f} differs from functions.md")
    return faults


def check(root: Path) -> list[str]:
    """Return the list of faults of the tree at root."""
    funcs = root_functions(root)
    faults = check_functions_page(root, funcs)
    fpath = root / "docs/pages/functions.md"
    plain = read_sections(fpath.read_text()) if fpath.exists() else {}
    found = list((root / "docs").glob("*.md")) + list((root / "docs/pages").glob("*.md"))
    rels = PAGES + sorted(str(p.relative_to(root)) for p in found)
    for rel in dict.fromkeys(rels):
        if (root / rel).exists():
            faults += check_page(rel, (root / rel).read_text(), funcs, plain)
    return faults


def self_test() -> int:
    """Run the checker on small trees: one good tree and one tree for each fault."""
    fn = "# t\n\n## G\n\n### rafter_length\n\n" + PLAIN + " Tells you a length.\n\n"
    fn2 = fn + "### other_fn\n\n" + PLAIN + " Other.\n"
    page = "\n".join(
        [
            "# P",
            LANGUAGES,
            "### RafterLength",
            PLAIN + " Tells you a length.",
            "## Release notes",
            *FOOTER,
            "",
        ]
    )
    cases = {
        "good": (fn, page, True),
        "go prefix and not-in-language": (
            fn2,
            page.replace("RafterLength", "NewRafterLength") + "Not in this language: other_fn\n",
            True,
        ),
        "banned text after technical notes": (fn, page + TECH + "\nmutants\n", True),
        "missing section": (fn.replace("### rafter_length", "### x"), page, False),
        "changed words": (fn, page.replace("a length", "a size"), False),
        "missing footer": (fn, page.replace(FOOTER[1], ""), False),
        "banned text": (fn, page.replace("# P", "# P mutants"), False),
        "missing languages line": (fn, page.replace(LANGUAGES, ""), False),
        "missing release notes": (fn, page.replace("## Release notes", ""), False),
        "function left out": (fn, page.replace("### RafterLength", "### Other"), False),
        "function left out of the second page": (fn2, page, False),
    }
    bad = 0
    for name, (functions, readme, ok) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            exports = (
                "rafter_length, other_fn, Frame"
                if "other_fn" in functions
                else "rafter_length, Frame"
            )
            (root / "src/lib.rs").write_text("pub use a::{" + exports + "};\n")
            (root / "docs/pages/functions.md").write_text(functions)
            (root / "README.md").write_text(readme)
            faults = check(root)
            if (not faults) != ok:
                print(f"self-test FAILED: {name}: {faults}")
                bad += 1
    print("self-test failed" if bad else "self-test ok")
    return 1 if bad else 0


def main() -> int:
    """Check the repository, or run the self-test."""
    if "--self-test" in sys.argv:
        return self_test()
    faults = check(Path(__file__).resolve().parent.parent)
    for fault in faults:
        print("check_pages:", fault)
    print("check_pages: " + ("FAILED" if faults else "ok"))
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
